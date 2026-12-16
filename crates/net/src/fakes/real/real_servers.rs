//! Against real servers on this computer (Dovecot, GreenMail in Docker; never a real account),
//! run by hand: what the in-memory servers can't prove about a real one's answers.
//!
//! ```text
//! SAMMAIL_REAL_IMAP="127.0.0.1:1143 user password" \
//! SAMMAIL_REAL_SMTP="127.0.0.1:3025 user password 127.0.0.1:3143" \
//!   cargo test -p sammail-net real_ -- --ignored --nocapture
//! ```
//!
//! The IMAP server's Inbox holds `Message 1`…`Message 3000` (every hundredth's body says
//! "needle"), and one message with a 30 MB attachment, newest.

use std::time::{Duration, Instant};

use sammail_model::job::Secret;
use sammail_model::{AccountConfig, Event, Job, Op, Security, ServerConfig, SyncStatus};

use crate::worker::{MemoryCredentials, Pool};

/// `host:port user password [more…]` from the environment, or `None` (the test is skipped).
fn server(var: &str) -> Option<(ServerConfig, String, String, Vec<String>)> {
    let v = std::env::var(var).ok()?;
    let mut parts = v.split_whitespace().map(str::to_string);
    let (addr, user, pass) = (parts.next()?, parts.next()?, parts.next()?);
    Some((at(&addr), user, pass, parts.collect()))
}

/// A server on this computer at `host:port`, without TLS; a test given anything else fails
/// saying so.
pub(super) fn at(addr: &str) -> ServerConfig {
    let Some((host, port)) = addr.rsplit_once(':').and_then(|(h, p)| Some((h, p.parse().ok()?))) else {
        panic!("not a host:port: {addr}");
    };
    ServerConfig { host: host.into(), port, security: Security::None }
}

/// An account reading its mail as `user` over `imap`, sending nowhere.
pub(super) fn imap_account(id: &str, user: &str, imap: &ServerConfig) -> AccountConfig {
    AccountConfig {
        id: id.into(),
        email: user.into(),
        username: user.into(),
        imap: imap.clone(),
        smtp: ServerConfig { host: "127.0.0.1".into(), port: 1, security: Security::None },
        ..Default::default()
    }
}

/// The newest message with `subject` in the Inbox `c` is signed in to, waited for as a real
/// server delivers a moment after it accepts (Postfix to Dovecot; GreenMail at once), 30 s at
/// most: its UID and its source.
pub(super) fn delivered(c: &mut crate::imap::Client<crate::stream::Stream>, subject: &str) -> (u32, Vec<u8>) {
    let mut found = None;
    crate::waiting::eventually_within(Duration::from_secs(30), &format!("{subject} to be delivered"), || {
        c.select("INBOX", true).unwrap();
        found = c.uid_search(&format!("SUBJECT \"{subject}\"")).unwrap().last().copied();
        found.is_some()
    });
    let uid = found.unwrap();
    (uid, c.uid_fetch(&uid.to_string(), "BODY.PEEK[]", "").unwrap().into_iter().find_map(|f| f.body).unwrap())
}

/// Events until `f` says yes (`secs` at most, as a real server takes): all of them, that one last.
pub(super) fn until(pool: &Pool, secs: u64, what: &str, f: impl FnMut(&Event) -> bool) -> Vec<Event> {
    crate::waiting::until_within(pool, Duration::from_secs(secs), what, f)
}

/// A real IMAP server through the worker: a window of 25, Show more over QRESYNC, a search of
/// the whole Inbox a range at a time (its finds as they come), a search stopped, a 30 MB message
/// read whole past the per-command caps, and mail put in by another client noticed at once.
#[test]
#[ignore = "needs a real IMAP server in SAMMAIL_REAL_IMAP"]
fn real_imap_server() {
    let Some((imap, user, pass, _)) = server("SAMMAIL_REAL_IMAP") else {
        eprintln!("SAMMAIL_REAL_IMAP isn't set: skipped");
        return;
    };
    let store = crate::fake::store("real-imap");
    let mut pool = Pool::new(store.clone(), std::sync::Arc::new(MemoryCredentials::default()));
    pool.submit(Job::SetSync { messages: 25, offline: 0 });
    let account = imap_account("r1", &user, &imap);
    let began = Instant::now();
    pool.submit(Job::Start { account, password: Some(Secret(pass.clone())) });
    until(&pool, 120, "online", |e| matches!(e, Event::Status { status: SyncStatus::Online { .. }, .. }));
    let kept = || store.load_folder("r1", "INBOX").map(|f| f.messages.len()).unwrap_or(0);
    eprintln!("online in {:?}, {} kept", began.elapsed(), kept());
    assert_eq!(kept(), 25);

    // Show more: 25 more, through the QRESYNC sync (Dovecot has it).
    pool.submit(Job::MoreMail { account: "r1".into(), folder: "INBOX".into(), more: 25 });
    crate::waiting::events_until_within(&pool, Duration::from_secs(60), "Show more to bring 50", |_| kept() >= 50);

    // Search the server: newest first, its finds as they come.
    let began = Instant::now();
    pool.submit(Job::SearchServer { account: "r1".into(), folders: vec!["INBOX".into()], query: "needle".into(), search: 1 });
    let seen = until(&pool, 120, "the search's end", |e| matches!(e, Event::ServerSearched { done: true, .. }));
    let batches: Vec<usize> =
        seen.iter().filter_map(|e| if let Event::ServerSearched { keys, done: false, .. } = e { Some(keys.len()) } else { None }).collect();
    let found: usize = batches.iter().sum();
    eprintln!("search: {found} found in {:?}, in batches {batches:?}", began.elapsed());
    assert_eq!(found, 30);
    assert!(batches.len() > 1, "shown as found, not all at the end");

    // A search stopped before it starts its next range answers that it's done, with no error.
    pool.submit(Job::SearchServer { account: "r1".into(), folders: vec!["INBOX".into()], query: "nowhere-at-all".into(), search: 2 });
    pool.submit(Job::StopSearch);
    until(&pool, 60, "the stopped search's end", |e| matches!(e, Event::ServerSearched { done: true, error: None, .. }));

    // The 30 MB message, whole: the per-command caps leave real mail alone.
    let big =
        store.load_folder("r1", "INBOX").unwrap().messages.into_iter().find(|m| m.subject == "Big attachment").expect("the big message is kept");
    let began = Instant::now();
    pool.submit(Job::FetchBody { key: big.key.clone() });
    // Its text first (issue #24), then the whole of it.
    let whole = |raw: &[u8]| !sammail_mime::is_text_first(raw);
    let seen = until(&pool, 180, "the big message", |e| {
        matches!(e, Event::Body { key, raw } if *key == big.key && whole(raw)) || matches!(e, Event::BodyFailed { key, .. } if *key == big.key)
    });
    match seen.last() {
        Some(Event::Body { raw, .. }) => {
            eprintln!("big message: {} bytes in {:?}", raw.len(), began.elapsed());
            assert!(raw.len() > 40_000_000, "{}", raw.len());
        }
        other => panic!("the big message didn't come: {other:?}"),
    }

    // Another client puts a message in the Inbox: noticed without waiting for the next sync.
    let mut other = crate::imap::Client::connect(&imap).unwrap();
    other.login(&user, &pass).unwrap();
    let subject = format!("Arrived {}", std::process::id());
    let raw =
        format!("From: x@studio.test\r\nTo: {user}\r\nSubject: {subject}\r\nMessage-ID: <late{}@studio.test>\r\n\r\nhi\r\n", std::process::id());
    let began = Instant::now();
    other.append("INBOX", "", raw.as_bytes()).unwrap();
    let noticed = |_: &[Event]| store.load_folder("r1", "INBOX").unwrap().messages.iter().any(|m| m.subject == subject);
    crate::waiting::events_until_within(&pool, Duration::from_secs(45), "the new message to be noticed", noticed);
    eprintln!("new mail noticed in {:?}", began.elapsed());
    pool.submit(Job::Remove { account: "r1".into() });
}

/// Issue #24 on a real IMAP server (`SAMMAIL_REAL_TEXT_FIRST="127.0.0.1:3143 user password"`,
/// a mailbox of its own): a message with a 45 MB file and a picture shows its text from its
/// structure first, the files listed with no bytes; the whole of it comes after, as it was put.
#[test]
#[ignore = "needs a real IMAP server in SAMMAIL_REAL_TEXT_FIRST"]
fn real_imap_text_first() {
    let Some((imap, user, pass, _)) = server("SAMMAIL_REAL_TEXT_FIRST") else {
        eprintln!("SAMMAIL_REAL_TEXT_FIRST isn't set: skipped");
        return;
    };
    let id = std::process::id();
    // 45 MiB (47,185,920 bytes) as base64, in lines of 76; ASCII, so split as bytes.
    let file = "QUJDRA".repeat(10 << 20);
    let file = file.as_bytes().chunks(76).map(|l| std::str::from_utf8(l).unwrap_or_default()).collect::<Vec<_>>().join("\r\n");
    let raw = format!(
        "From: Sam <sam@studio.test>\r\nTo: {user}\r\nSubject: Rushes {id}\r\nMessage-ID: <rushes{id}@studio.test>\r\nDate: Tue, 3 Nov 2026 10:00:00 +0000\r\n\
         MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"B{id}\"\r\n\r\n\
         --B{id}\r\nContent-Type: multipart/related; boundary=\"R{id}\"\r\n\r\n\
         --R{id}\r\nContent-Type: text/html; charset=iso-8859-1\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n<p>Les notes, =E0 lire tout de suite.</p><img src=3D\"cid:still{id}@x\">\r\n\
         --R{id}\r\nContent-Type: image/png\r\nContent-ID: <still{id}@x>\r\nContent-Transfer-Encoding: base64\r\n\r\niVBORw0KGgo=\r\n--R{id}--\r\n\
         --B{id}\r\nContent-Type: video/quicktime\r\nContent-Disposition: attachment; filename*=utf-8''r%C3%BCsh%20reel.mov\r\n\
         Content-Transfer-Encoding: base64\r\n\r\n{file}\r\n--B{id}--\r\n"
    );
    let mut c = crate::imap::Client::connect(&imap).unwrap();
    c.login(&user, &pass).unwrap();
    c.append("INBOX", "", raw.as_bytes()).unwrap();
    c.logout();
    let store = crate::fake::store("real-text-first");
    let mut pool = Pool::new(store.clone(), std::sync::Arc::new(MemoryCredentials::default()));
    pool.opts.prefetch = 0;
    let account = imap_account("r1", &user, &imap);
    pool.submit(Job::Start { account, password: Some(Secret(pass)) });
    until(&pool, 120, "online", |e| matches!(e, Event::Status { status: SyncStatus::Online { .. }, .. }));
    let subject = format!("Rushes {id}");
    let m = store.load_folder("r1", "INBOX").unwrap().messages.into_iter().find(|m| m.subject == subject).expect("the message is listed");
    let began = Instant::now();
    pool.submit(Job::FetchBody { key: m.key.clone() });
    let seen = until(&pool, 60, "its text", |e| matches!(e, Event::Body { key, .. } if *key == m.key));
    let first_after = began.elapsed();
    let Some(Event::Body { raw: first, .. }) = seen.last() else { panic!("no body") };
    assert!(sammail_mime::is_text_first(first), "its text first");
    let p = sammail_mime::parse(first).unwrap();
    assert!(p.text.contains("Les notes, à lire tout de suite."), "{}", p.text);
    let files: Vec<(String, usize, bool)> = p.attachments.iter().map(|a| (a.name.clone(), a.size, a.inline)).collect();
    eprintln!("text first: {} bytes in {first_after:?}; files {files:?}", first.len());
    assert!(files.iter().any(|(n, s, inline)| n == "rüsh reel.mov" && *s > 40_000_000 && !inline), "{files:?}");
    assert!(files.iter().any(|f| f.2), "the picture, inline: {files:?}");
    assert!(first.len() < 8192);
    let seen = until(&pool, 180, "the whole of it", |e| matches!(e, Event::Body { key, raw } if *key == m.key && !sammail_mime::is_text_first(raw)));
    let Some(Event::Body { raw: whole, .. }) = seen.last() else { panic!("no body") };
    eprintln!("whole: {} bytes in {:?}", whole.len(), began.elapsed());
    assert_eq!(sammail_mime::parse(whole).unwrap().subject, subject);
    assert!(store.has_body(&m.key));
}

/// Issue #38 on a real IMAP server (`SAMMAIL_REAL_FILING="127.0.0.1:3143 user password"`): an
/// Outlook `.msg` and an `.eml` dropped on a folder go to the server as read mail, and come back
/// in the folder's list; a file that isn't a message is said.
#[test]
#[ignore = "needs a real IMAP server in SAMMAIL_REAL_FILING"]
fn real_imap_message_files() {
    let Some((imap, user, pass, _)) = server("SAMMAIL_REAL_FILING") else {
        eprintln!("SAMMAIL_REAL_FILING isn't set: skipped");
        return;
    };
    let dir = std::env::temp_dir().join(format!("sammail-real-filing-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let id = std::process::id();
    let (msg, eml, png) = (dir.join("figures.msg"), dir.join("hello.eml"), dir.join("photo.png"));
    std::fs::write(&msg, crate::data_files::msg::tests::sample()).unwrap();
    std::fs::write(
        &eml,
        format!("From: Zoe <zoe@studio.test>\r\nTo: {user}\r\nSubject: Saved hello {id}\r\nMessage-ID: <saved{id}@studio.test>\r\n\r\nHi.\r\n"),
    )
    .unwrap();
    std::fs::write(&png, b"\x89PNG\r\n\x1a\n").unwrap();
    let store = crate::fake::store("real-filing");
    let mut pool = Pool::new(store.clone(), std::sync::Arc::new(MemoryCredentials::default()));
    pool.opts.prefetch = 0;
    let account = imap_account("r1", &user, &imap);
    pool.submit(Job::Start { account, password: Some(Secret(pass.clone())) });
    until(&pool, 120, "online", |e| matches!(e, Event::Status { status: SyncStatus::Online { .. }, .. }));
    let paths = [&msg, &eml, &png].iter().map(|p| p.to_string_lossy().into_owned()).collect();
    pool.submit(Job::FileMessages { account: "r1".into(), folder: "INBOX".into(), paths });
    let seen = until(&pool, 60, "filed", |e| matches!(e, Event::MessagesFiled { .. }));
    let Some(Event::MessagesFiled { added, failed, .. }) = seen.last() else { panic!() };
    eprintln!("added {added}, failed {failed:?}");
    assert_eq!((*added, failed.len()), (2, 1));
    let listed = store.load_folder("r1", "INBOX").unwrap();
    let subject = format!("Saved hello {id}");
    assert!(listed.messages.iter().any(|m| m.subject == subject && m.flags.seen), "the .eml, read");
    assert!(listed.messages.iter().any(|m| m.subject == "Quarterly figures — räder" && m.has_attachments), "the .msg, with its files");
    // As the server keeps it: the .msg's files and attached message there.
    let mut c = crate::imap::Client::connect(&imap).unwrap();
    c.login(&user, &pass).unwrap();
    c.select("INBOX", true).unwrap();
    let found = c.uid_search("SUBJECT \"Quarterly figures\"").unwrap();
    let last = *found.last().expect("on the server");
    let raw = c.uid_fetch(&last.to_string(), "UID BODY.PEEK[]", "").unwrap().into_iter().find_map(|f| f.body).unwrap();
    let p = sammail_mime::parse(&raw).unwrap();
    let names: Vec<&str> = p.attachments.iter().map(|a| a.name.as_str()).collect();
    eprintln!("on the server: {} bytes, files {names:?}", raw.len());
    assert!(names.contains(&"figures.csv") && p.attachments.iter().any(|a| a.mime == "message/rfc822"), "{names:?}");
    let _ = std::fs::remove_dir_all(dir);
}

/// Issue #39 through a real server (`SAMMAIL_REAL_REACTION="127.0.0.1:3025 ana@studio.test
/// anapw 127.0.0.1:3143 ben@studio.test benpw"`: SMTP and the sender, then IMAP and the
/// recipient): a reaction sent to a message arrives marked a reaction, threaded under it, and
/// its summary, from the recipient's sync, says so.
#[test]
#[ignore = "needs real SMTP and IMAP servers in SAMMAIL_REAL_REACTION"]
fn real_reaction_round_trip() {
    let Some((smtp, from, from_pw, more)) = server("SAMMAIL_REAL_REACTION") else {
        eprintln!("SAMMAIL_REAL_REACTION isn't set: skipped");
        return;
    };
    let [imap_at, to, to_pw] = more.as_slice() else { panic!("…: smtp user password imap user password") };
    let imap = at(imap_at);
    let id = std::process::id();
    let original = format!(
        "From: Ben <{to}>\r\nTo: Ana <{from}>\r\nSubject: Launch plan {id}\r\nMessage-ID: <plan{id}@studio.test>\r\n\r\nHere's the plan.\r\n"
    );
    let parsed = sammail_mime::parse(original.as_bytes()).unwrap();
    let me = sammail_model::EmailAddress::new("Ana", from.as_str());
    let raw = sammail_mime::reaction(&parsed, "🎉", &me, std::slice::from_ref(&from), 1_793_700_000, &format!("<react{id}@studio.test>")).unwrap();
    crate::smtp::send(&smtp, &from, &from_pw, &from, std::slice::from_ref(to), &raw).unwrap();
    let store = crate::fake::store("real-reaction");
    let mut pool = Pool::new(store.clone(), std::sync::Arc::new(MemoryCredentials::default()));
    // Nothing downloaded ahead: the reaction's body comes because its header says what it is.
    pool.opts.prefetch = 0;
    let account = imap_account("r1", to, &imap);
    pool.submit(Job::Start { account, password: Some(Secret(to_pw.clone())) });
    until(&pool, 120, "online", |e| matches!(e, Event::Status { status: SyncStatus::Online { .. }, .. }));
    let subject = format!("Re: Launch plan {id}");
    // The Inbox asked for again until it's there.
    let mut arrived = None;
    crate::waiting::eventually_within(Duration::from_secs(30), "the reaction to arrive marked as one", || {
        arrived = store.load_folder("r1", "INBOX").unwrap().messages.into_iter().find(|m| m.subject == subject && !m.reaction.is_empty());
        if arrived.is_none() {
            pool.submit(Job::SyncFolder { account: "r1".into(), folder: "INBOX".into() });
            let _ = pool.wait(Duration::from_millis(500));
        }
        arrived.is_some()
    });
    let got = arrived.unwrap();
    eprintln!("arrived: {:?} answering {}", got.reaction, got.in_reply_to);
    assert_eq!((got.reaction.as_str(), got.in_reply_to.as_str()), ("🎉", format!("plan{id}@studio.test").as_str()));
}

/// A real SMTP server: a message sent, then found in the recipient's mailbox over IMAP; a
/// refused sign-in, where the server refuses one, is a sign-in failure, not a refusal of the
/// message.
#[test]
#[ignore = "needs a real SMTP server in SAMMAIL_REAL_SMTP"]
fn real_smtp_server() {
    let Some((smtp, user, pass, more)) = server("SAMMAIL_REAL_SMTP") else {
        eprintln!("SAMMAIL_REAL_SMTP isn't set: skipped");
        return;
    };
    let to = if user.contains('@') { user.clone() } else { format!("{user}@gm.test") };
    let subject = format!("Sent {}", std::process::id());
    let raw = format!("From: {to}\r\nTo: {to}\r\nSubject: {subject}\r\nMessage-ID: <sent{}@studio.test>\r\n\r\nhello\r\n", std::process::id());
    crate::smtp::send(&smtp, &user, &pass, &to, std::slice::from_ref(&to), raw.as_bytes()).unwrap();
    // A refused sign-in is a sign-in failure, not a refusal of the message (some test servers,
    // GreenMail among them, take any password: then there's nothing to see).
    let copies = match crate::smtp::send(&smtp, &user, "wrong-password", &to, std::slice::from_ref(&to), raw.as_bytes()) {
        Ok(()) => {
            eprintln!("this server takes any password: a refused sign-in isn't tried");
            2
        }
        Err(e) => {
            eprintln!("wrong password: {e}");
            assert!(matches!(e, crate::NetError::Auth(_)), "{e:?}");
            1
        }
    };
    // Read back over the same server's IMAP, when given.
    if let Some(imap) = more.first() {
        let mut c = crate::imap::Client::connect(&at(imap)).unwrap();
        c.login(&user, &pass).unwrap();
        let info = c.select("INBOX", true).unwrap();
        let found = c.uid_search(&format!("SUBJECT \"{subject}\"")).unwrap();
        eprintln!("inbox has {}, the sent one: {found:?}", info.exists);
        assert_eq!(found.len(), copies);
    }
}

/// S/MIME through a real server (`SAMMAIL_REAL_SMIME="127.0.0.1:3025 127.0.0.1:3143"`:
/// GreenMail's SMTP and IMAP, any password), with the smime crate's test certificates: Ana's
/// encrypted mail (from OpenSSL) delivered to Riley and decrypted by the pool with the key it
/// keeps; Riley's reply signed and encrypted by the pool, sent, fetched back over IMAP as the
/// server delivered it, decrypted and its signature checked. That copy is written to
/// `$SAMMAIL_SMIME_OUT/mc-delivered.eml` too, for OpenSSL to verify and decrypt.
#[test]
#[ignore = "needs real SMTP and IMAP servers in SAMMAIL_REAL_SMIME"]
fn real_smime_round_trip() {
    let Ok(v) = std::env::var("SAMMAIL_REAL_SMIME") else {
        eprintln!("SAMMAIL_REAL_SMIME isn't set: skipped");
        return;
    };
    let p: Vec<&str> = v.split_whitespace().collect();
    let [smtp, imap] = p.as_slice() else { panic!("SAMMAIL_REAL_SMIME: smtp imap") };
    let (smtp, imap) = (at(smtp), at(imap));
    let data = |n: &str| std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../smime/testdata").join(n)).unwrap();
    let pem = |n: &str| der::pem::decode_vec(&data(n)).unwrap().1;
    let riley = "riley@studio.example";
    let store = crate::fake::store("real-smime");
    let mut pool = Pool::new(store.clone(), std::sync::Arc::new(MemoryCredentials::default()));
    let account = AccountConfig { smtp: smtp.clone(), ..imap_account("r1", riley, &imap) };
    // The certificate, imported: its key into the keychain (here, memory).
    pool.submit(Job::ImportIdentity { account: account.clone(), data: data("riley-legacy.p12"), password: Secret("secret".into()) });
    let seen = until(&pool, 30, "the certificate", |e| matches!(e, Event::Identity { .. }));
    assert!(matches!(seen.last(), Some(Event::Identity { error: None, chain, .. }) if chain.len() == 2), "{seen:?}");
    // Ana's encrypted mail, as OpenSSL wrote it, delivered to Riley.
    let tag = std::process::id();
    let from_ana = String::from_utf8(data("encrypted-cbc.eml")).unwrap().replace("Subject: Encrypted CBC", &format!("Subject: From Ana {tag}"));
    crate::smtp::send(&smtp, "ana@posteo.example", "pw", "ana@posteo.example", &[riley.to_string()], from_ana.as_bytes()).unwrap();
    // Riley's reply, signed and encrypted to Ana and to Riley (the Sent copy).
    let reply = format!(
        "From: Riley <{riley}>\r\nTo: ana@posteo.example, {riley}\r\nSubject: Reply {tag}\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <r{tag}@studio.example>\r\n\
MIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nApproved =E2=9C=93, thanks.\r\n"
    );
    pool.submit(Job::Protect {
        account: account.clone(),
        id: 2,
        raw: sammail_model::Private(reply.into_bytes()),
        sign: true,
        encrypt_to: vec![pem("ana.pem"), pem("riley.pem")],
        signer: None,
        gcm: false,
        hide_subject: false,
    });
    let seen = until(&pool, 30, "the protected reply", |e| matches!(e, Event::Protected { .. }));
    let Some(Event::Protected { raw: Some(sealed), error: None, .. }) = seen.last() else { panic!("{seen:?}") };
    crate::smtp::send(&smtp, riley, "pw", riley, &["ana@posteo.example".to_string(), riley.to_string()], &sealed.0).unwrap();
    // Both, as the server delivered them to Riley.
    let mut c = crate::imap::Client::connect(&imap).unwrap();
    c.login(riley, "pw").unwrap();
    let key = |uid: u32| sammail_model::MessageKey { account: "r1".into(), folder: "INBOX".into(), validity: 1, uid };
    for (n, subject) in [(1, format!("From Ana {tag}")), (2, format!("Reply {tag}"))] {
        let (_, raw) = delivered(&mut c, &subject);
        let sammail_mime::smime::Protection::Encrypted(cms) = sammail_mime::smime::protection(&raw) else { panic!("{subject}: not encrypted") };
        pool.submit(Job::Decrypt { account: account.clone(), key: key(n), cms });
        let seen = until(&pool, 30, "decrypted", |e| matches!(e, Event::Decrypted { key: k, .. } if k.uid == n));
        let Some(Event::Decrypted { content: Some(entity), error: None, .. }) = seen.last() else { panic!("{subject}: {seen:?}") };
        let inner = sammail_mime::smime::with_entity(&raw, &entity.0);
        let text = match sammail_mime::smime::protection(&inner) {
            sammail_mime::smime::Protection::Signed { content, signature } => {
                let (signed, _) = sammail_smime::verify(&signature, Some(&content)).unwrap_or_else(|e| panic!("{subject}: {e}"));
                assert_eq!(
                    sammail_smime::cert::check(&signed.signer, &signed.certs, &[pem("ca.pem")], 1_792_900_000, riley).unwrap(),
                    vec![],
                    "{subject}"
                );
                sammail_mime::parse(&sammail_mime::smime::with_entity(&inner, &content)).unwrap().text
            }
            _ => sammail_mime::parse(&inner).unwrap().text,
        };
        eprintln!("{subject}: {}", text.trim());
        assert!(text.contains(if n == 1 { "the proof is approved" } else { "Approved \u{2713}, thanks." }), "{subject}: {text}");
        if n == 2
            && let Some(dir) = std::env::var_os("SAMMAIL_SMIME_OUT")
        {
            std::fs::write(std::path::Path::new(&dir).join("mc-delivered.eml"), &raw).unwrap();
        }
    }
}

/// Categories as keywords on a real server (issue #28), in a folder another user shares:
/// Thunderbird's tags (`r=c3=bcckfrage`, `to=20do`) and SOGo's (`$label6`) come down as they are,
/// one set here goes up as it is; a user who may only read the folder (PERMANENTFLAGS without
/// `\*`, which Dovecot answers a STORE to with OK and forgets) is refused.
///
/// ```text
/// SAMMAIL_REAL_KEYWORDS="127.0.0.1:1143 bob pw shared/alice dave" \
///   cargo test -p sammail-net real_keywords -- --ignored --nocapture
/// ```
///
/// `shared/alice` holds a message with those three keywords; `bob` may write to it (`lrwsite`),
/// `dave` only read (`lrs`); every password is the same.
#[test]
#[ignore = "needs a real IMAP server with a shared folder in SAMMAIL_REAL_KEYWORDS"]
fn real_keywords_in_a_shared_folder() {
    let Some((imap, user, pass, rest)) = server("SAMMAIL_REAL_KEYWORDS") else {
        eprintln!("SAMMAIL_REAL_KEYWORDS isn't set: skipped");
        return;
    };
    let (Some(folder), Some(reader)) = (rest.first().cloned(), rest.get(1).cloned()) else {
        panic!("SAMMAIL_REAL_KEYWORDS: the shared folder and the read-only user are missing");
    };
    let store = crate::fake::store("real-keywords");
    let mut pool = Pool::new(store.clone(), std::sync::Arc::new(MemoryCredentials::default()));
    let start = |pool: &mut Pool, id: &str, who: &str| {
        let account = imap_account(id, who, &imap);
        pool.submit(Job::Start { account, password: Some(Secret(pass.clone())) });
        until(pool, 120, "online", |e| matches!(e, Event::Status { account, status: SyncStatus::Online { .. } } if account == id));
    };
    start(&mut pool, "w", &user);
    let m = store.load_folder("w", &folder).ok().and_then(|f| f.messages.into_iter().next()).expect("the shared folder's message");
    eprintln!("came down: {:?}", m.flags.keywords);
    for k in ["r=c3=bcckfrage", "to=20do", "$label6"] {
        assert!(m.flags.has(k), "{k} in {:?}", m.flags.keywords);
    }

    // One set here, one taken off: the server has them so for every client.
    pool.submit(Job::Apply { account: "w".into(), op: Op::SetKeyword { keys: vec![m.key.clone()], keyword: "$label7".into(), on: true } });
    pool.submit(Job::Apply { account: "w".into(), op: Op::SetKeyword { keys: vec![m.key.clone()], keyword: "to=20do".into(), on: false } });
    let mut other = crate::imap::Client::connect(&imap).unwrap();
    other.login(&user, &pass).unwrap();
    crate::waiting::eventually_within(Duration::from_secs(30), "the keywords set here to be on the server", || {
        other.select(&folder, true).unwrap();
        let f: Vec<String> =
            other.uid_fetch(&m.key.uid.to_string(), "FLAGS", "").unwrap().into_iter().flat_map(|x| x.flags.unwrap_or_default()).collect();
        let has = |k: &str| f.iter().any(|x| x.eq_ignore_ascii_case(k));
        let there = has("$label7") && !has("to=20do");
        if there {
            eprintln!("on the server: {f:?}");
        } else {
            let _ = pool.wait(Duration::from_millis(200));
        }
        there
    });

    // The server searched for a Thunderbird keyword (it was left out of the search before).
    let q = "keyword:r=c3=bcckfrage";
    pool.submit(Job::SearchServer { account: "w".into(), folders: vec![folder.clone()], query: q.into(), search: 1 });
    let mut found = Vec::new();
    until(&pool, 60, "the search", |e| match e {
        Event::ServerSearched { query, keys, done, .. } if query == q => {
            found.extend(keys.iter().cloned());
            *done
        }
        _ => false,
    });
    assert_eq!(found, std::slice::from_ref(&m.key));

    // Read-only: refused, not taken and forgotten.
    start(&mut pool, "r", &reader);
    let mine = store.load_folder("r", &folder).ok().and_then(|f| f.messages.into_iter().next()).expect("the reader's copy");
    pool.submit(Job::Apply {
        account: "r".into(),
        op: Op::SetKeyword { keys: vec![mine.key.clone()], keyword: "dave=20was=20here".into(), on: true },
    });
    let seen = until(&pool, 60, "the refusal", |e| matches!(e, Event::OpFailed { account, .. } if account == "r"));
    eprintln!("refused: {:?}", seen.last());
    // Taking one off too: Dovecot answers the reader's `-FLAGS` with OK and keeps it.
    pool.submit(Job::Apply { account: "r".into(), op: Op::SetKeyword { keys: vec![mine.key.clone()], keyword: "$label6".into(), on: false } });
    let seen = until(&pool, 60, "the refusal to take one off", |e| matches!(e, Event::OpFailed { account, .. } if account == "r"));
    eprintln!("refused: {:?}", seen.last());
    pool.submit(Job::Remove { account: "w".into() });
    pool.submit(Job::Remove { account: "r".into() });
}
