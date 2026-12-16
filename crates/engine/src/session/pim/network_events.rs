//! Network replies owned by calendars, availability and room scheduling.

use super::*;

impl Session {
    pub(in crate::session) fn apply_personal_event(&mut self, event: Event) {
        if !self.personal_data_enabled {
            return;
        }
        match event {
            Event::CalendarFetched { account, calendar, ics, etag, modified, unchanged, error } => {
                let read = match (ics, error) {
                    (_, Some(e)) => web::WebRead::Failed(e),
                    (Some(ics), None) => web::WebRead::Read { ics, etag, modified },
                    (None, None) if unchanged => web::WebRead::Unchanged,
                    (None, None) => web::WebRead::Failed("nothing came back".into()),
                };
                self.apply_web_calendar(&account, &calendar, read);
            }
            Event::DavSynced { account, sync } => {
                self.apply_dav(&account, &sync);
                // With its calendar, the work time its mailbox keeps (once an hour at most).
                self.read_mailbox_work(&account, false);
            }
            Event::WorkTime { account, request, work, error, written } => self.mailbox_work_read(&account, request, work, error, written),
            Event::FreeBusy { account, from, to, answers } => self.free_busy_answered(&account, from, to, answers),
            Event::Rooms { account, rooms, error } => self.rooms_answered(&account, rooms, error),
            _ => unreachable!("only personal data events are dispatched here"),
        }
    }
}
