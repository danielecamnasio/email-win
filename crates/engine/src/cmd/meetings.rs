//! Recognition of online meeting links in incoming mail.

use sammail_model::ical::{CalEvent, MeetingRoom};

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
}
