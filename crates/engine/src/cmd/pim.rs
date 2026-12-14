//! Mail reminders and recipient lookup.

use super::*;

use crate::session::pim::MAX_SECONDS;

mod card;
mod event;
pub(super) use card::card_from;
pub(super) use event::event_from;

pub(super) fn commands() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("reminders.list", "Reminders", "File › Reminders", |s, _| {
            let now = s.clock.now;
            Ok(json!(s
                .due_reminders(now)
                .iter()
                .map(|r| json!({
                    "key": r.key, "uid": r.uid, "account": r.account, "summary": r.summary, "location": r.location,
                    "start": r.start, "end": r.end, "allDay": r.all_day, "occurrence": r.occurrence, "due": r.due,
                }))
                .collect::<Vec<_>>()))
        })
        .params("(the reminders due now)"),
        CommandSpec::new("reminders.dismiss", "Dismiss", "Reminders", |s, v| {
            let now = s.clock.now;
            let key = p::str(v, "key");
            if let Some(k) = key
                && !s.due_reminders(now).iter().any(|r| r.key == k)
            {
                return Err(CmdError::Params(format!("no reminder `{k}` is due")));
            }
            let n = s.dismiss_reminders(key, now);
            Ok(json!({ "dismissed": n }))
        })
        .params(r#"{"key"?: string (one reminder; none: every one due)}"#),
        CommandSpec::new("reminders.snooze", "Snooze", "Reminders", |s, v| {
            let now = s.clock.now;
            let key = p::req_str(v, "key")?.to_string();
            let Some(r) = s.due_reminders(now).into_iter().find(|r| r.key == key) else {
                return Err(CmdError::Params(format!("no reminder `{key}` is due")));
            };
            // Minutes from now, or `"beforeStart": n` (n minutes before it starts, as Outlook's
            // "0 minutes before start").
            let until = match (p::i64(v, "minutes"), p::i64(v, "beforeStart")) {
                (Some(m), _) if (1..=sammail_model::ical::REMINDER_MAX_MINUTES).contains(&m) => now + m * 60,
                (None, Some(b)) if (0..=sammail_model::ical::REMINDER_MAX_MINUTES).contains(&b) && r.start - b * 60 > now => r.start - b * 60,
                (None, Some(_)) => return Err(CmdError::Params("that time has passed".into())),
                _ => return Err(CmdError::Params("`minutes` from 1 to four weeks, or `beforeStart`".into())),
            };
            s.snooze_reminder(&key, until);
            Ok(json!({ "key": key, "until": until }))
        })
        .params(r#"{"key": string, "minutes"?: 1…40320 | "beforeStart"?: minutes before the event starts}"#),
        CommandSpec::new("contact.addressBook", "Address book", "Message › Names", |s, v| {
            let source = p::str(v, "source").map_or_else(|| s.prefs.address_book.clone(), str::to_string);
            let list = s.address_book(&source, p::str(v, "query").unwrap_or_default());
            Ok(json!(list.iter().map(|a| json!({"name": a.name, "email": a.email})).collect::<Vec<_>>()))
        })
        .key("Mod+Shift+B")
        .params(r#"{"query"?: string, "source"?: "all" | "people" | "book:<account>:<book id>" (default: the one it opens with)}"#),
    ]
}

/// The user organizes this event and it has guests to tell.
pub(super) fn organized_by_me(s: &Session, e: &sammail_model::ical::CalEvent) -> bool {
    !e.attendees.is_empty() && s.organizes(e)
}
