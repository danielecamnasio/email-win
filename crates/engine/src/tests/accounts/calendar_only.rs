use super::*;

#[test]
fn an_account_looking_only_when_asked_is_left_out_of_send_receive_for_all() {
    let mut s = Session::open(Some(temp("check-by-hand")), sammail_model::dates::Clock::new(NOW, 0));
    let add = |s: &mut Session, email: &str| {
        let p = json!({"email": email, "deferSignIn": true, "imapHost": "imap.example.org", "imapPort": 993, "smtpHost": "smtp.example.org", "smtpPort": 465});
        s.run("account.add", &p).unwrap()["account"].as_str().unwrap().to_string()
    };
    let (often, daily) = (add(&mut s, "boss@example.org"), add(&mut s, "news@example.org"));
    s.run("account.checkEvery", &json!({"account": daily, "byHand": true})).unwrap();
    let c = s.account(&daily).unwrap().config.clone();
    assert!(c.check_by_hand && c.check_every.is_none());
    s.take_jobs();
    let synced = |s: &mut Session| -> Vec<String> {
        s.take_jobs()
            .into_iter()
            .filter_map(|j| match j {
                Job::SyncAll { account } => Some(account),
                _ => None,
            })
            .collect()
    };
    assert_eq!(s.run("mail.sync", &json!({})).unwrap()["accounts"], 1);
    assert_eq!(synced(&mut s), std::slice::from_ref(&often), "Send / Receive for all: not the one looking when asked");
    assert_eq!(s.run("mail.sync", &json!({"account": daily})).unwrap()["accounts"], 1);
    assert_eq!(synced(&mut s), std::slice::from_ref(&daily), "Send / Receive on it: it alone");
    s.run("account.checkEvery", &json!({"account": daily, "minutes": 30})).unwrap();
    let c = s.account(&daily).unwrap().config.clone();
    assert!(!c.check_by_hand && c.check_every == Some(30));
}
