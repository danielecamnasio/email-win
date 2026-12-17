//! Contact and message PDF regression tests.

use sammail_print as print;

use super::*;

/// Every word a block's text holds, a line of runs to a string.
fn texts(blocks: &[print::Block]) -> Vec<String> {
    let mut out = Vec::new();
    for b in blocks {
        match b {
            print::Block::Text(lines) => out.extend(lines.iter().map(|l| l.iter().map(|r| r.text.as_str()).collect::<String>())),
            print::Block::Table(t) => {
                for c in t.rows.iter().flatten() {
                    out.extend(texts(&c.blocks));
                }
            }
            print::Block::Hours(h) => {
                for d in &h.days {
                    out.push(d.heading.clone());
                    out.extend(d.all_day.iter().cloned());
                    out.extend(d.events.iter().flat_map(|e| [e.title.clone(), e.detail.clone()]));
                }
            }
        }
    }
    out
}

/// The rows of the document's one table, each its cells' words.
fn rows(doc: &print::Doc) -> Vec<Vec<String>> {
    let Some(print::Block::Table(t)) = doc.blocks.first() else { panic!("no table: {doc:?}") };
    t.rows.iter().map(|r| r.iter().map(|c| texts(&c.blocks).join(" / ")).collect()).collect()
}

fn header<'a>(doc: &'a print::Doc, name: &str) -> Option<&'a str> {
    doc.header.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

/// A word in the window's language, as a test sees it: marked, and refused when it isn't one of
/// the words the window is asked for.
fn marked(english: &str) -> String {
    assert!(crate::PRINT_WORDS.contains(&english), "`{english}` isn't in PRINT_WORDS: the window wouldn't translate it");
    format!("«{english}»")
}

#[test]
fn a_contact_and_people_print() {
    let s = sample_session("print-people");
    let doc = s.contact_doc(&json!({"name":"Zoe Park", "org":"Studio Lantern", "title":"Director","emails":["zoe@studio.example"],"phones":[{"kind":"mobile","value":"+1 555 0142"}]})).unwrap();
    assert_eq!(doc.title, "Zoe Park");
    assert_eq!((header(&doc, "Company"), header(&doc, "Job title")), (Some("Studio Lantern"), Some("Director")));
    assert_eq!((header(&doc, "Email"), header(&doc, "Mobile")), (Some("zoe@studio.example"), Some("+1 555 0142")));
    // Everyone, A to Z, under the list's heading; or those asked for, in their order.
    let all = rows(&s.people_doc(&[]));
    assert_eq!(all[0], ["Name", "Company", "Email", "Phone"]);
    assert!(s.contact_doc(&json!({"uid": "nobody"})).is_err());
    let edited = s.contact_doc(&json!({"name":"Zoe Park", "title": "Producer"})).unwrap();
    assert_eq!(header(&edited, "Job title"), Some("Producer"));
    // Every detail the form has (issue #324).
    let more = json!({"name":"Zoe Park", "nickname": "Zo", "department": "Story", "profession": "Producer",
        "webPages": ["https://zoe.example"], "ims": ["xmpp:zoe@chat.example"], "anniversary": "2010-06-05", "categories": ["Film", "VIP"]});
    let doc = s.contact_doc(&more).unwrap();
    for (word, value) in [
        ("Nickname", "Zo"),
        ("Department", "Story"),
        ("Profession", "Producer"),
        ("Web page", "https://zoe.example"),
        ("IM address", "xmpp:zoe@chat.example"),
        ("Anniversary", "2010-06-05"),
        ("Categories", "Film, VIP"),
    ] {
        assert_eq!(header(&doc, word), Some(value), "{word}");
    }
}

#[test]
fn printed_words_are_the_windows() {
    let mut s = sample_session("print-words");
    s.mail_words.print.word = marked;
    s.mail_words.print.rtl = true;
    let contact = s.contact_doc(&json!({"name":"Zoe Park"})).unwrap();
    let docs = [
        contact,
        s.people_doc(&[]),
    ];
    assert!(docs.iter().all(|d| d.rtl));
    let people = rows(&docs[1]);
    assert_eq!(people[0].last().map(String::as_str), Some("«Name»"), "the first column at the right");
    // The PDF of each, whole.
    let dir = s.store.as_ref().unwrap().root().join("printed");
    std::fs::create_dir_all(&dir).unwrap();
    for (i, d) in docs.iter().enumerate() {
        let bytes = s.pdf_of(d);
        assert!(bytes.starts_with(b"%PDF-") && bytes.ends_with(b"%%EOF\n"), "{i}");
    }
    for (id, params) in [
        ("contact.exportPdf", json!({"name":"Zoe Park"})),
        ("people.exportPdf", json!({})),
    ] {
        let path = dir.join(format!("{id}.pdf"));
        let mut p = params;
        p["path"] = json!(path.to_string_lossy());
        s.run(id, &p).unwrap();
        assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF-"), "{id}");
    }
}

/// PDFs were A4 whatever the paper: in the US, on Letter, the printer scaled them down. They're
/// laid out on the paper the window says, a message's too.
#[test]
fn pdfs_are_on_the_papers_size() {
    let mut s = sample_session("print-paper");
    let letter = "/MediaBox [0 0 612.00 792.00]";
    let a4 = "/MediaBox [0 0 595.28 841.89]";
    let contacts = |s: &Session| {
        String::from_utf8_lossy(&s.pdf_of(&s.people_doc(&[]))).into_owned()
    };
    assert!(contacts(&s).contains(a4), "A4 unless the window says");
    s.print_paper = crate::Paper::LETTER;
    assert!(contacts(&s).contains(letter));
    let k = key_of(&s, "Storyboard review on Thursday");
    s.run("list.open", &k).unwrap();
    assert!(String::from_utf8_lossy(&s.message_pdf().unwrap()).contains(letter), "a message's too");
}
