//! Exchange account identification and mail-only spelling names.

use super::*;

/// An EWS account in the sample session, with what adding it queued taken.
fn exchange(s: &mut Session, agent: Option<&str>) -> String {
    let mut p = json!({"email": "riley@contoso.example", "password": "pw", "username": "CONTOSO\\riley", "ews": "mail.contoso.example"});
    if let Some(a) = agent {
        p["userAgent"] = json!(a);
    }
    let id = s.run("account.add", &p).unwrap()["account"].as_str().unwrap().to_string();
    s.take_jobs();
    id
}

#[test]
fn an_exchange_account_names_the_user_agent_it_is_given() {
    let mut s = sample_session("user-agent");
    assert!(
        s.run("account.add", &json!({"email": "x@contoso.example", "password": "pw", "ews": true, "userAgent": "Evil\r\nX-Injected: 1"}))
            .unwrap_err()
            .to_string()
            .contains("User-Agent")
    );
    let id = exchange(&mut s, Some("  Evolution/3.46.4  "));
    assert_eq!(s.account(&id).unwrap().config.user_agent.as_deref(), Some("Evolution/3.46.4"));
    let listed = s.run("account.list", &json!({})).unwrap();
    assert!(listed.as_array().unwrap().iter().any(|a| a["userAgent"] == "Evolution/3.46.4"), "{listed}");
    // Changed: the account connects again naming it; emptied: SamMail's own.
    s.run("account.update", &json!({"account": id, "userAgent": "Evolution/3.50.0"})).unwrap();
    let jobs = s.take_jobs();
    assert!(jobs.iter().any(|j| matches!(j, Job::Start { account, .. } if account.user_agent.as_deref() == Some("Evolution/3.50.0"))), "{jobs:?}");
    s.run("account.update", &json!({"account": id, "userAgent": ""})).unwrap();
    assert_eq!(s.account(&id).unwrap().config.user_agent, None);
    assert!(s.run("account.update", &json!({"account": id, "userAgent": "é".repeat(10)})).is_err());
    assert!(s.run("account.update", &json!({"account": id, "userAgent": 7})).is_err());
    // A user name with a line break in it (a `\r` from JSON) is refused, not kept to fail.
    assert!(s.run("account.update", &json!({"account": id, "username": "CONTOSO\riley"})).unwrap_err().to_string().contains("user name"));
    assert!(s.run("account.add", &json!({"email": "q@contoso.example", "password": "pw", "ews": true, "username": "CONTOSO\tq"})).is_err());
    // Kept with the account, read back after a restart.
    s.run("account.update", &json!({"account": id, "userAgent": "Evolution/3.46.4"})).unwrap();
    let saved = std::fs::read_to_string(s.store.as_ref().unwrap().root().join("accounts.json")).unwrap();
    assert!(saved.contains("\"user_agent\": \"Evolution/3.46.4\"") || saved.contains("\"user_agent\":\"Evolution/3.46.4\""), "{saved}");
    // Only Exchange's requests name it: an IMAP account takes none.
    let imap = s
        .run(
            "account.add",
            &json!({"email": "zoe@mail.example", "password": "pw", "imapHost": "mail.example", "smtpHost": "mail.example", "userAgent": "X/1"}),
        )
        .unwrap()["account"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(s.account(&imap).unwrap().config.user_agent, None);
}

/// The words of the user's own names, for spelling to take as right (audit
/// M22: the user's name was underlined in their own signature).
#[test]
fn the_names_known_are_words_spelling_takes() {
    let s = sample_session("name-words");
    let words = s.name_words();
    assert!(words.contains("Riley") && words.contains("Moreno"), "the account's own name: {words:?}");
    assert!(!words.contains("Okafor"), "retired sample contacts must not supply spelling words");
    assert!(!words.iter().any(|w| w.chars().count() < 2 || w.contains(' ')), "words, not names or initials: {words:?}");
}
