//! Commands: online meetings (issue #25). The user's own rooms (the generic link provider: a
//! BigBlueButton, Jitsi or OpenTalk room's permanent link and access code), the hosts whose links
//! join a meeting, and adding a room's meeting to an event (Outlook's Teams Meeting button).

use sammail_model::ical::{CalEvent, MeetingLabels, MeetingRoom};

use super::*;

impl Session {
    /// The hosts whose links join a meeting beyond the services everyone knows: the user's own
    /// list, and the servers of their rooms.
    pub fn meeting_hosts(&self) -> Vec<String> {
        let mut out = self.prefs.meeting_hosts.clone();
        for h in self.prefs.meeting_rooms.iter().filter_map(MeetingRoom::host_entry) {
            if !out.contains(&h) {
                out.push(h);
            }
        }
        out
    }

    /// The address that joins an event online, counting the user's meeting hosts.
    pub fn join_link(&self, e: &CalEvent) -> Option<String> {
        e.join_link_in(&self.meeting_hosts())
    }

    /// A saved room by its name or link (case aside); `""` or `"default"`: the first.
    fn meeting_room(&self, which: &str) -> Option<&MeetingRoom> {
        let w = which.trim();
        if w.is_empty() || w.eq_ignore_ascii_case("default") {
            return self.prefs.meeting_rooms.first();
        }
        self.prefs.meeting_rooms.get(room_index(&self.prefs.meeting_rooms, w)?)
    }
}

/// Which saved room is meant: its link exactly (two rooms' links can differ in case only), else
/// its name or link, case aside.
fn room_index(rooms: &[MeetingRoom], which: &str) -> Option<usize> {
    let w = which.trim();
    rooms.iter().position(|r| r.url == w).or_else(|| rooms.iter().position(|r| r.name.eq_ignore_ascii_case(w) || r.url.eq_ignore_ascii_case(w)))
}

/// A text of a few words from the params, capped.
fn words(v: &Value, k: &str, default: &str) -> String {
    let w: String = p::str(v, k).unwrap_or(default).chars().filter(|c| !c.is_control()).take(60).collect();
    if w.trim().is_empty() { default.to_string() } else { w.trim().to_string() }
}

/// Apply `onlineMeeting` to an event being made or changed: a saved room (by name or link, or
/// `true` for the first), a room given whole (`{"url", "name", "code", "details", "labels"}`), or
/// `false` to take its meeting out.
pub(super) fn apply(s: &Session, v: &Value, e: &mut CalEvent) -> Result<(), CmdError> {
    let Some(m) = v.get("onlineMeeting") else { return Ok(()) };
    // The block's words in the window's language, unless given (issue #235: a saved room's was
    // English).
    let mut labels = s.mail_words.meeting.clone();
    let room = match m {
        Value::Null | Value::Bool(false) => None,
        Value::String(x) if matches!(x.trim(), "" | "none") => None,
        Value::Bool(true) => Some(
            s.meeting_room("").cloned().ok_or_else(|| CmdError::Params("no online meeting rooms yet (File › Options › Online meetings)".into()))?,
        ),
        Value::String(x) => Some(
            s.meeting_room(x)
                .cloned()
                .ok_or_else(|| CmdError::Params(format!("no online meeting room `{}`", x.chars().take(100).collect::<String>())))?,
        ),
        Value::Object(_) => {
            if let Some(l) = m.get("labels") {
                labels = MeetingLabels {
                    heading: words(l, "heading", &labels.heading),
                    join: words(l, "join", &labels.join),
                    code: words(l, "code", &labels.code),
                };
            }
            let get = |k: &str| p::str(m, k).unwrap_or_default();
            Some(
                MeetingRoom::new(get("name"), p::req_str(m, "url")?, get("code"), get("details"))
                    .ok_or_else(|| CmdError::Params("`url` isn't a web link".into()))?,
            )
        }
        _ => return Err(CmdError::Params("`onlineMeeting` is a room's name, true, false, or {\"url\": …}".into())),
    };
    match room {
        Some(r) => e.add_online_meeting(&r, &labels),
        None => {
            e.remove_online_meeting();
        }
    }
    Ok(())
}

/// Outlook's "Add online meeting to all meetings": a new meeting with guests, and no meeting
/// asked for or already in it, gets the first room's.
pub(super) fn for_all(s: &Session, v: &Value, e: &mut CalEvent) {
    if v.get("onlineMeeting").is_none()
        && s.prefs.meeting_for_all
        && !e.attendees.is_empty()
        && s.join_link(e).is_none()
        && let Some(r) = s.prefs.meeting_rooms.first()
    {
        e.add_online_meeting(r, &s.mail_words.meeting);
    }
}
