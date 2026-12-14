//! Compose mail and personal data at one boundary. Keep fields flat for existing
//! clients and for disjoint mutable borrows of individual session fields.
//! Both macros expand in the session module or its startup child.

macro_rules! define_session {
    ($($mail:tt)*) => {
        pub struct Session {
            $($mail)*
            pub(crate) personal_data_enabled: bool,
            /// What the meeting mail SamMail writes says, in the window's language (issue #235).
            pub mail_words: pim::invite::MailWords,
            /// Bumped whenever a calendar, a task list or an address book changes (an account's go with
            /// it), and when a reminder is dismissed or snoozed.
            pub pim_revision: u64,
            /// The organisation directory's answers (issue #9).
            pub directory: pim::Directory,
            /// When each account's mailbox was last asked for its work time (Unix seconds).
            pub(crate) work_read: HashMap<String, i64>,
            /// Each account's latest ask of its mailbox's work time: its request, and for a write, the
            /// work time (hours and zone) it was asked with. An answer to another (older, or the
            /// account's before it was removed) is let go.
            pub(crate) work_asked: HashMap<String, (u64, Option<crate::session::AgreedWork>)>,
            /// The last work time request made.
            pub(crate) work_requests: u64,
            /// Mail that arrived and may hold an invitation, waiting for its body (issue #20).
            pub(crate) arrived_invites: Vec<MessageKey>,
            /// Answered invitations to put out of the way once the server has the answer (issue #101).
            pub(crate) tidy_waiting: Vec<invite::WaitingTidy>,
            /// Each account's calendars and address books.
            pub pim: HashMap<String, sammail_model::pim::Pim>,
            /// The accounts whose calendars and contacts couldn't be read: never saved over.
            pub(crate) pim_unread: HashSet<String>,
            /// The flagged mail of every folder, for the To-Do Bar's task list.
            pub(crate) todo: pim::TodoMail,
            /// Colleagues' free/busy times, asked for while the calendar shows them (issue #140).
            pub(crate) free_busy: pim::FreeBusyKept,
            /// Mail, Calendar, People, Tasks or Notes.
            pub module: pim::Module,
            pub cal_mode: pim::CalMode,
            /// The local day the calendar shows (`None`: today).
            pub cal_day: Option<i64>,
            /// The time last found free for everyone shown (issue #186), marked in the calendar.
            pub(crate) free_slot: Option<(i64, i64)>,
        }
    };
}

macro_rules! new_session {
    ($enabled:expr; $($mail:tt)*) => {
        Session {
            personal_data_enabled: $enabled,
            $($mail)*
            mail_words: pim::invite::MailWords::default(),
            pim_revision: 0,
            directory: pim::Directory::default(),
            work_read: HashMap::new(),
            work_asked: HashMap::new(),
            work_requests: 0,
            arrived_invites: Vec::new(),
            tidy_waiting: Vec::new(),
            pim: HashMap::new(),
            pim_unread: HashSet::new(),
            todo: pim::TodoMail::default(),
            free_busy: Default::default(),
            module: pim::Module::Mail,
            cal_mode: pim::CalMode::Week,
            cal_day: None,
            free_slot: None,
        }
    };
}

use super::Session;

impl Session {
    pub(super) fn load_extensions(&mut self) {
        if self.personal_data_enabled {
            self.load_pim();
        }
    }
}
