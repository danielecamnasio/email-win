//! Exercise the public startup paths independently of the legacy test fixtures.
use sammail_engine::{Module, Prefs, Session};
use sammail_model::{AccountConfig, DavSettings, Job, dates::Clock};
use sammail_store::Store;
use serde_json::json;

#[test]
fn every_constructor_starts_in_mail() {
    for mut session in [Session::blank(), Session::open(None, Clock::default()), Session::open_mail(None, Clock::default())] {
        assert_eq!(session.module, Module::Mail);
        assert!(session.pim.is_empty());
        session.tick();
        assert!(!session.take_jobs().iter().any(Job::requires_calendar));
        assert!(session.run("view.mail", &json!({})).is_ok());
        for cmd in ["calendar.show", "calendar.goto", "event.create", "task.create", "note.arrange"] {
            assert!(session.registry().get(cmd).is_none(), "{cmd}");
        }
    }
}

#[test]
fn old_preferences_cannot_reopen_calendar_panes() {
    let saved = json!({"todoBar":{"calendar":true,"appointments":true,"tasks":true},
                       "tentativeInvites":true,"recordAnswers":true});
    let (p, _) = Prefs::from_saved(&saved).unwrap();
    assert!(!p.todo_bar.calendar && !p.todo_bar.appointments);
    assert!(p.todo_bar.tasks);
    assert!(!p.record_answers && !p.tentative_invites);
}

#[test]
fn saved_accounts_start_mail_only_and_leave_existing_documents_intact() {
    let store = Store::memory();
    let dav = DavSettings { caldav: "https://calendar.example.org/".into(), ..Default::default() };
    let local = AccountConfig { id: "local1".into(), email: "local@example.org".into(), dav: Some(dav), ..Default::default() };
    let mut remote = AccountConfig { id: "mail1".into(), email: "mail@example.org".into(), ..Default::default() };
    remote.imap.host = "imap.example.org".into();
    store.save_accounts(&[local, remote]).unwrap();
    let old = json!({"notes":[{"title":"keep"}],"events":[],"tasks":[]});
    store.save_account_doc("local1", "pim.json", &old).unwrap();
    let before = store.load_account_doc_bytes("local1", "pim.json").unwrap();
    assert!(before.is_some());
    let mut mail = Session::open(Some(store.clone()), Clock::default());
    assert_eq!(mail.accounts.len(), 2);
    assert!(mail.pim.is_empty());
    let jobs = mail.take_jobs();
    let starts: Vec<_> = jobs.iter().filter_map(|j| match j {
        Job::Start { account, .. } => Some(account.id.as_str()),
        _ => None,
    }).collect();
    assert_eq!(starts, ["mail1"]);
    assert!(!jobs.iter().any(Job::requires_calendar));
    drop(mail);
    assert_eq!(store.load_account_doc_bytes("local1", "pim.json").unwrap(), before);
}

#[test]
fn sample_starts_with_an_inbox_and_no_personal_document() {
    use sammail_engine::sample;
    let store = Store::memory();
    let now = 1_791_979_200;
    assert!(sample::seed_if_empty(&store, now).unwrap());
    assert!(!sample::seed_if_empty(&store, now).unwrap());
    let mut mail = Session::open_mail(Some(store.clone()), Clock::new(now, 0));
    assert_eq!(mail.module, Module::Mail);
    assert_eq!(mail.view_title(), "Inbox");
    assert!(!mail.list.is_empty());
    assert!(mail.take_jobs().is_empty());
    assert!(store.load_account_doc_bytes(sample::SAMPLE_ACCOUNT, "pim.json").unwrap().is_none());
    for id in ["event.exportPdf", "calendar.exportPdf", "tasks.exportPdf", "task.exportPdf"] {
        assert!(mail.registry().get(id).is_none());
    }
}
