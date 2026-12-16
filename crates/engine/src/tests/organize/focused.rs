//! Regression tests for the unified Inbox and legacy Focused/Other preferences.

use super::*;

/// Old saved preferences are migrated without hiding messages.
#[test]
fn legacy_focus_preferences_are_disabled() {
    let mut prefs = crate::session::Prefs::default();
    prefs.focused_inbox = true;
    prefs.notify_other = false;
    let saved = serde_json::to_value(&prefs).unwrap();
    let (loaded, unread) = crate::session::Prefs::from_saved(&saved).unwrap();
    assert!(unread.is_empty());
    assert!(!loaded.focused_inbox);
    assert!(loaded.notify_other);
}

/// Incoming newsletters and personal mail both trigger notifications, even with old settings.
#[test]
fn all_eligible_mail_is_announced() {
    let (mut s, id) = server_account("focused-notify", json!({"email": "zoe@example.org", "password": "pw"}), &[("INBOX", FolderRole::Inbox)]);
    let store = s.store.clone().unwrap();
    let m = |uid: u32, from: &str, bulk: bool| sammail_model::Summary {
        key: sammail_model::MessageKey { account: id.clone(), folder: "INBOX".into(), validity: 9, uid },
        subject: format!("m{uid}"),
        from: sammail_model::EmailAddress::new("", from),
        date: NOW - 10,
        bulk,
        ..Default::default()
    };
    let mut kept: Vec<sammail_model::Summary> = Vec::new();
    let mut arrive = |s: &mut Session, more: Vec<sammail_model::Summary>| -> Vec<String> {
        kept.extend(more);
        let st = sammail_store::FolderState {
            validity: 9,
            uid_next: 99,
            highest_modseq: 0,
            messages: kept.iter().rev().cloned().map(Into::into).collect(),
            window: 0,
        };
        store.save_folder(&id, "INBOX", &st).unwrap();
        s.apply(Event::FolderChanged { account: id.clone(), folder: "INBOX".into() });
        s.take_new_mail().into_iter().map(|m| m.subject).collect()
    };
    arrive(&mut s, vec![m(1, "old@x.example", false)]);
    s.prefs.focused_inbox = true;
    s.prefs.notify_other = false;
    let mut subjects = arrive(&mut s, vec![m(2, "news@shop.example", true), m(3, "ana@x.example", false)]);
    subjects.sort();
    assert_eq!(subjects, ["m2", "m3"]);
    assert!(!s.focus_split());
    assert!(s.run("view.focused", &json!({"on": true})).is_err());
    assert!(s.run("list.focusTab", &json!({"value": "other"})).is_err());
}

/// A new-mail notification clicked shows its message where it is (issue #273): from another
/// folder, its folder opens; in the unified Inbox a filter hiding it is
/// lifted; and it's shown. One no longer there is said, the view as it was.
#[test]
fn a_message_is_shown_where_it_is() {
    let mut s = sample_session("reveal");
    s.prefs.focused_inbox = true; // An old profile cannot split the Inbox.
    let other = s.list.iter().find(|m| m.subject == "Open call: winter group show").map(|m| m.key.clone()).expect("in Inbox");
    // Read, so the Unread filter hides it.
    s.run("list.select", &json!({"key": other.to_id()})).unwrap();
    s.run("mail.markRead", &json!({})).unwrap();
    s.run("folder.open", &json!({"account": "sample", "folder": "Sent"})).unwrap();
    s.run("list.filter", &json!({"value": "unread"})).unwrap();
    s.run("message.reveal", &json!({"key": other.to_id()})).unwrap();
    assert_eq!(s.filter, crate::session::ListFilter::All, "the filter lifted");
    assert!(matches!(&s.view, View::Folder { account, folder } if account == "sample" && folder == "INBOX"), "{:?}", s.view);
    assert!(!s.focus_split(), "the unified Inbox is shown");
    assert!(s.reading.as_ref().is_some_and(|r| r.key == other));
    assert_eq!(s.selection, std::slice::from_ref(&other));
    // One no longer there.
    let gone = sammail_model::MessageKey { uid: 99_999, ..other.clone() };
    assert!(s.run("message.reveal", &json!({"key": gone.to_id()})).is_err());
    let elsewhere = sammail_model::MessageKey { folder: "No such folder".into(), ..other };
    assert!(s.run("message.reveal", &json!({"key": elsewhere.to_id()})).is_err());
    assert!(s.run("message.reveal", &json!({})).is_err());
}
