//! Local recipient resolution and isolation from non-mail sources.

use super::*;

fn writing(s: &mut Session, to: &str) {
    s.run("mail.new", &json!({})).unwrap();
    s.run("compose.update", &json!({"to": to})).unwrap();
}

fn to(s: &Session) -> String {
    s.compose.as_ref().map(|c| c.to.clone()).unwrap_or_default()
}

#[test]
fn names_are_put_in_offered_or_said_missing() {
    let mut s = sample_session("check-names");
    writing(&mut s, "zoe; ops@studio.example; nobody-by-that-name");
    let r = s.run("compose.checkNames", &json!({})).unwrap();
    assert_eq!(r["resolved"], 1, "{r}");
    assert_eq!(to(&s), "Zoe Park <zoe@studio.example>; ops@studio.example; nobody-by-that-name; ");
    assert_eq!(r["none"], json!([{"field": "to", "typed": "nobody-by-that-name"}]));
    // Several people: offered, the box as it was; the one picked goes in its place.
    s.run("compose.update", &json!({"to": "", "cc": "studio"})).unwrap();
    let r = s.run("compose.checkNames", &json!({})).unwrap();
    let several = r["several"].as_array().expect("several");
    assert_eq!((several.len(), several[0]["field"].as_str(), several[0]["typed"].as_str()), (1, Some("cc"), Some("studio")), "{r}");
    let people = several[0]["people"].as_array().unwrap();
    assert!(people.len() > 1 && people.iter().all(|p| p["email"].as_str().is_some_and(|e| e.contains('@'))), "{people:?}");
    assert_eq!(s.compose.as_ref().unwrap().cc, "studio", "left as typed");
    let one = &people[1];
    s.run("compose.pickName", &json!({"field": "cc", "typed": "studio", "email": one["email"], "name": one["name"]})).unwrap();
    let cc = s.compose.as_ref().unwrap().cc.clone();
    assert!(cc.contains(one["email"].as_str().unwrap()) && !cc.contains("studio;"), "{cc}");
    // Gone from the box meanwhile, a field that isn't one, or no address: refused.
    assert!(s.run("compose.pickName", &json!({"field": "cc", "typed": "studio", "email": "a@b.example"})).is_err());
    assert!(s.run("compose.pickName", &json!({"field": "from", "typed": "x", "email": "a@b.example"})).is_err());
    assert!(s.run("compose.pickName", &json!({"field": "to", "typed": "x", "email": "not an address"})).is_err());
}

#[test]
fn checking_names_does_not_query_exchange() {
    let mut s = sample_session("check-names-directory");
    let p = json!({"email": "riley@contoso.example", "password": "pw", "username": "CONTOSO\\riley", "ews": "mail.contoso.example"});
    s.run("account.add", &p).unwrap();
    s.take_jobs();
    writing(&mut s, "unknownrecipient");
    let r = s.run("compose.checkNames", &json!({})).unwrap();
    assert_eq!(r["pending"], json!([]));
    assert_eq!(r["none"], json!([{"field": "to", "typed": "unknownrecipient"}]));
    assert_eq!(to(&s), "unknownrecipient");
    assert!(!s.take_jobs().iter().any(|j| matches!(j, Job::SearchDirectory { .. })));
}

/// A calendar entry alone must not supply a mail recipient.
#[test]
fn calendar_only_guests_are_not_mail_recipients() {
    let mut s = sample_session("check-names-guests");
    assert!(s.suggest_contacts("quinn", 5).is_empty());
    // A meeting made elsewhere (no invitation in Sent), as a server's calendar brings it.
    let guest = |email: &str, name: &str| sammail_model::ical::Attendee { email: email.into(), name: name.into(), ..Default::default() };
    let event = sammail_model::ical::CalEvent {
        uid: "kickoff@lab.example".into(),
        summary: "Kickoff".into(),
        start: NOW + 86_400,
        end: NOW + 90_000,
        organizer: Some(guest("riley@studio.example", "Riley")),
        attendees: vec![guest("quinn@lab.example", "Quinn Avery")],
        ..Default::default()
    };
    let p = s.pim_mut("sample");
    p.events.push(sammail_model::pim::StoredEvent { calendar: sammail_model::pim::LOCAL.into(), event, ..Default::default() });
    s.save_pim("sample");
    assert!(s.suggest_contacts("quinn", 5).is_empty());
    let r = s.run("names.check", &json!({"text": "quinn"})).unwrap();
    assert_eq!(r["resolved"], 0);
    assert_eq!(r["none"], json!([{"typed": "quinn"}]));
    // Several: offered, the text as it was.
    let r = s.run("names.check", &json!({"text": "studio"})).unwrap();
    assert_eq!((r["text"].as_str(), r["several"][0]["typed"].as_str()), (Some("studio"), Some("studio")), "{r}");
    assert!(r["several"][0]["people"].as_array().is_some_and(|p| p.len() > 1));
    assert!(s.run("names.check", &json!({})).is_err(), "nothing to check");
}

#[test]
fn nothing_written_nothing_to_check() {
    let mut s = sample_session("check-names-none");
    assert!(s.run("compose.checkNames", &json!({})).is_err(), "no message being written");
    writing(&mut s, "");
    let r = s.run("compose.checkNames", &json!({})).unwrap();
    assert_eq!((r["resolved"].as_u64(), r["several"].as_array().map(Vec::len)), (Some(0), Some(0)));
}

#[test]
fn missing_saved_book_does_not_expose_mail_history() {
    let mut s = sample_session("missing-book");
    assert!(!s.address_book("all", "").is_empty());
    assert!(s.address_book("book:missing:missing", "").is_empty());
    assert!(!s.address_book("all", "").is_empty());
}
