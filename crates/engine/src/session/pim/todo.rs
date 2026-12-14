//! The To-Do Bar beside the mail (Outlook's View › To-Do Bar): which of its parts show, and
//! what its task list holds: the tasks still to do and the mail flagged in any folder, by when
//! each is due.
//!
//! Flagged mail is in every folder's list, and nothing lists it across them: the folders are
//! read from the cache one at a time ([`Session::todo_step`], a folder a frame while the bar
//! shows), and a folder is read again when its mail changes.

use serde::{Deserialize, Serialize};

use super::*;

mod flag_reminders;

/// The bar's width, at least and at most.
pub const TODO_BAR_WIDTH: std::ops::RangeInclusive<u16> = 200..=480;
/// The appointments' share of the height under the month when the tasks are under them, in
/// percent, at least and at most (issue #196): each part keeps a few rows.
pub const TODO_BAR_SPLIT: std::ops::RangeInclusive<u8> = 15..=85;

/// The To-Do Bar's settings: its parts, each shown or not, its width, and where the line between
/// the appointments and the tasks is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TodoBar {
    /// The date navigator: a month, the days with something on them in bold.
    pub calendar: bool,
    /// What's coming up in the calendars.
    pub appointments: bool,
    /// Tasks and flagged mail, by when they're due.
    pub tasks: bool,
    pub width: u16,
    /// The appointments' share of the room under the month, in percent ([`TODO_BAR_SPLIT`]),
    /// when the tasks are under them; the tasks have the rest (issue #196).
    pub split: u8,
}

impl Default for TodoBar {
    fn default() -> Self {
        TodoBar { calendar: false, appointments: false, tasks: false, width: 260, split: 50 }
    }
}

impl TodoBar {
    /// Whether any of it shows.
    pub fn shown(&self) -> bool {
        self.calendar || self.appointments || self.tasks
    }
}

/// Where the task list puts something, by its due day (Outlook's groups).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TodoGroup {
    Overdue,
    Today,
    Tomorrow,
    ThisWeek,
    NextWeek,
    Later,
    NoDate,
}

impl TodoGroup {
    /// The group of something due on `day` (a local day), seen on `today`, weeks beginning on
    /// the weekday `first_day` (0 Monday … 6 Sunday, issue #444).
    pub fn of(day: Option<i64>, today: i64, first_day: u32) -> TodoGroup {
        let Some(day) = day else { return TodoGroup::NoDate };
        let week_end = sammail_model::dates::week_start(today, first_day).saturating_add(7);
        match day.saturating_sub(today) {
            i64::MIN..=-1 => TodoGroup::Overdue,
            0 => TodoGroup::Today,
            1 => TodoGroup::Tomorrow,
            _ if day < week_end => TodoGroup::ThisWeek,
            _ if day < week_end.saturating_add(7) => TodoGroup::NextWeek,
            _ => TodoGroup::Later,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TodoGroup::Overdue => "Overdue",
            TodoGroup::Today => "Today",
            TodoGroup::Tomorrow => "Tomorrow",
            TodoGroup::ThisWeek => "This week",
            TodoGroup::NextWeek => "Next week",
            TodoGroup::Later => "Later",
            TodoGroup::NoDate => "No date",
        }
    }
}

/// What a line of the task list is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TodoWhat {
    Task { uid: String },
    Mail { key: MessageKey },
}

/// A line of the To-Do Bar's task list: a task to do, or a flagged message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TodoItem {
    pub what: TodoWhat,
    pub title: String,
    /// The local day it's due, if it has one.
    pub due: Option<i64>,
    pub group: TodoGroup,
}

impl Session {
    /// The To-Do Bar's task list: tasks not done and flagged mail, the soonest due first (those
    /// with no day last), each with the group it goes under.
    pub fn todo_items(&self) -> Vec<TodoItem> {
        let today = sammail_model::dates::today(&self.clock);
        let mut out: Vec<TodoItem> = Vec::new();
        for (account, p) in &self.pim {
            if self.account(account).is_none() {
                continue;
            }
            for t in p.tasks.iter().map(|t| &t.task).filter(|t| !t.is_done()) {
                let due = t.due.map(|d| d.div_euclid(86_400));
                out.push(TodoItem {
                    what: TodoWhat::Task { uid: t.uid.clone() },
                    title: t.title.clone(),
                    due,
                    group: TodoGroup::of(due, today, self.clock.first_day),
                });
            }
        }
        for ((account, _), list) in &self.todo.read {
            if self.account(account).is_none() {
                continue;
            }
            for m in list {
                let due = self.follow_up_due(m);
                // Without its `RE:` / `FW:`, as Outlook's task list shows a reply or forward
                // flagged (issue #163); its `[tags]` kept. One that's all prefix stays as it is.
                let bare = sammail_model::thread::without_prefixes(&m.subject);
                let title = if bare.trim().is_empty() { m.subject.clone() } else { bare };
                out.push(TodoItem {
                    what: TodoWhat::Mail { key: m.key.clone() },
                    title,
                    due,
                    group: TodoGroup::of(due, today, self.clock.first_day),
                });
            }
        }
        out.sort_by_cached_key(|i| (i.group, i.due, i.title.to_lowercase()));
        out
    }

    /// The To-Do Bar's appointments overlapping `[from, to)`, by start, as [`Session::agenda`]
    /// has them, of the user's own calendars only (issue #205). A colleague's calendar opened
    /// here, or listed with the user's as someone else's, and their free/busy time stay in the
    /// Calendar: a colleague's holiday was listed under Today as if it were the user's own.
    ///
    /// The accounts' own calendars whether they're ticked in the Calendar or not, as Outlook's
    /// bar shows them (issue #433): one unticked there to look at colleagues' alone emptied the
    /// bar. A calendar subscribed to by its link (holidays) as it's ticked: one hidden for its
    /// noise stays hidden.
    pub fn todo_appointments(&self, from: i64, to: i64) -> Vec<AgendaItem> {
        let mut out = self.agenda_where(from, to, |account, cal| {
            !cal.foreign
                && sammail_model::pim::shared_calendar_owner(&cal.id).is_none()
                && (!sammail_model::pim::is_web_calendar(&cal.id) || self.calendar_shown(account, &cal.id))
        });
        out.sort_by(|a, b| (b.all_day, a.start, &a.summary).cmp(&(a.all_day, b.start, &b.summary)));
        out
    }

    /// Mark a flagged message of the task list complete ([`Session::complete_messages`]).
    pub fn todo_complete(&mut self, key: &MessageKey) -> CmdResult {
        let m = self.todo_message(key).cloned().ok_or_else(|| CmdError::Params(format!("`{}` isn't flagged", key.to_id())))?;
        self.complete_messages(vec![m])
    }

    /// Show or hide a part of the To-Do Bar (`on: None` turns it the other way), or all of it.
    pub fn todo_bar_part(&mut self, part: Option<&str>, on: Option<bool>) -> Result<(), CmdError> {
        let bar = &mut self.prefs.todo_bar;
        match part {
            Some("calendar") => bar.calendar = on.unwrap_or(!bar.calendar),
            Some("appointments") => bar.appointments = on.unwrap_or(!bar.appointments),
            Some("tasks") => bar.tasks = on.unwrap_or(!bar.tasks),
            Some(other) => return Err(CmdError::Params(format!("unknown part `{other}`"))),
            None => {
                let on = on.unwrap_or(!bar.shown());
                (bar.calendar, bar.appointments, bar.tasks) = (on, on, on);
            }
        }
        Ok(())
    }
}
