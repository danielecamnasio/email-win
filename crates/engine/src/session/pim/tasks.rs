//! Read-only task metadata for older archives.

use sammail_model::pim::{StoredTask, Task};
use sammail_model::search::{fold_all, folded_has_phrase};

use super::reminders::{REMINDER_KEPT_AFTER_END, ReminderKey};
use super::*;

mod grouping;
pub use grouping::{SUBTASK_DEPTH_MAX, TaskHeading, TaskLine};

/// The calendar a task is drawn in (it's no calendar's).
pub const TASKS_CALENDAR: &str = "tasks";

/// A task with the account it's in, and its CalDAV task list (empty: none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskRef {
    pub account: String,
    pub list: String,
    pub task: Task,
}

/// A task in the list, with the account it's in: borrowed, as the list is drawn every frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListedTask<'a> {
    pub account: &'a str,
    /// Its CalDAV task list (empty: none).
    pub list: &'a str,
    pub task: &'a Task,
    /// Its place among its account's tasks (`Pim::tasks`), to find it again without a search.
    pub at: usize,
}

/// How tasks are listed (Outlook's Arrange by for tasks). Done ones go last whichever it is.
/// Those but A to Z and Last changed put them under headings, as Outlook's do (issue #325):
/// [`Session::task_lines`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TasksOrder {
    /// The soonest due first; those with no due day after them. Under when they're due (Overdue,
    /// Today… No date), as the To-Do Bar has them.
    #[default]
    Due,
    /// The most important first, then by due day.
    Priority,
    /// A to Z.
    Title,
    /// The last changed first.
    Modified,
    /// Under each category, A to Z (a task in two under both), then those in none; by due day.
    Categories,
    /// Under each status, in Status's order; by due day.
    Status,
    /// Under each task list (Outlook's Folder), as the side pane lists them; by due day.
    List,
}

impl TasksOrder {
    pub const ALL: [TasksOrder; 7] = [
        TasksOrder::Due,
        TasksOrder::Priority,
        TasksOrder::Title,
        TasksOrder::Modified,
        TasksOrder::Categories,
        TasksOrder::Status,
        TasksOrder::List,
    ];

    pub fn code(self) -> &'static str {
        match self {
            TasksOrder::Due => "due",
            TasksOrder::Priority => "priority",
            TasksOrder::Title => "title",
            TasksOrder::Modified => "modified",
            TasksOrder::Categories => "categories",
            TasksOrder::Status => "status",
            TasksOrder::List => "list",
        }
    }

    pub fn from_code(s: &str) -> Option<TasksOrder> {
        TasksOrder::ALL.into_iter().find(|o| o.code().eq_ignore_ascii_case(s.trim()))
    }
}

/// Which tasks the list shows, as Outlook's views of Tasks pick them (issue #325): every one
/// (or, with `Prefs::tasks_hide_done`, those not done: Active tasks), those due in the next
/// seven days, those overdue, or those done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TasksView {
    #[default]
    All,
    /// Not done, due today or in the six days after.
    Next7Days,
    Overdue,
    Completed,
}

impl TasksView {
    /// The views, as `task.view` names them: Active tasks is All with the done ones hidden.
    pub const CODES: [&'static str; 5] = ["all", "active", "next7Days", "overdue", "completed"];

    /// Whether a task not done or done (`t`) is shown, `today` a local day.
    fn shows(self, t: &Task, today: i64) -> bool {
        match self {
            TasksView::All => true,
            TasksView::Next7Days => !t.is_done() && t.due_day().is_some_and(|d| (today..today.saturating_add(7)).contains(&d)),
            TasksView::Overdue => t.overdue(today),
            TasksView::Completed => t.is_done(),
        }
    }
}

/// Whether a task's words (title, notes, categories) hold every word of a search, as words'
/// starts, ignoring case and accents.
fn task_matches(t: &Task, words: &[String]) -> bool {
    if words.is_empty() {
        return true;
    }
    let has_all = |text: &str| words.iter().all(|w| folded_has_phrase(text, std::slice::from_ref(w)));
    // Its title and categories first: the notes, longer, only when those don't hold every word.
    let short = fold_all(&format!("{} {}", t.title, t.categories.join(" ")));
    if has_all(&short) {
        return true;
    }
    let notes: String = t.notes.chars().take(64 * 1024).collect();
    has_all(&format!("{short} {}", fold_all(&notes)))
}

impl Session {
    /// Every task matching a search (in its title, notes and categories), in the order chosen;
    /// done ones last, and left out when the list hides them.
    pub fn tasks(&self, query: &str) -> Vec<ListedTask<'_>> {
        let mut out = self.tasks_matching(query);
        let title = |r: &ListedTask<'_>| r.task.title.trim().to_lowercase();
        // No due day sorts after every due day.
        let due = |r: &ListedTask<'_>| r.task.due.unwrap_or(i64::MAX);
        let rank = |r: &ListedTask<'_>| std::cmp::Reverse(r.task.priority);
        // The uid borrowed (it was copied for every task, every frame).
        match self.prefs.tasks_order {
            // Under their headings, by due day ([`Session::task_lines`]).
            TasksOrder::Due | TasksOrder::Categories | TasksOrder::Status | TasksOrder::List => {
                out.sort_by_cached_key(|r| (r.task.is_done(), due(r), rank(r), title(r), r.task.uid.as_str()))
            }
            TasksOrder::Priority => out.sort_by_cached_key(|r| (r.task.is_done(), rank(r), due(r), title(r), r.task.uid.as_str())),
            TasksOrder::Title => out.sort_by_cached_key(|r| (r.task.is_done(), title(r), r.task.uid.as_str())),
            TasksOrder::Modified => out.sort_by_key(|r| (r.task.is_done(), std::cmp::Reverse(r.task.modified), r.task.uid.as_str())),
        }
        out
    }

    /// How many tasks [`Session::tasks`] lists, and how many of them are overdue `today`: the
    /// side pane's counts, each frame, without putting them in order.
    pub fn task_counts(&self, query: &str, today: i64) -> (usize, usize) {
        let list = self.tasks_matching(query);
        (list.len(), list.iter().filter(|r| r.task.overdue(today)).count())
    }

    /// The task list shown alone (issue #201): the one chosen, while an account has it.
    pub fn shown_task_list(&self) -> Option<&str> {
        let l = self.prefs.tasks_list.as_deref()?;
        self.pim.values().any(|p| p.task_lists.iter().any(|x| x.id == l)).then_some(l)
    }

    /// The view of the tasks shown (issue #325), as `task.view` names it: Active tasks is every
    /// task with the done ones hidden.
    pub fn tasks_view_code(&self) -> &'static str {
        match self.prefs.tasks_view {
            TasksView::All if self.prefs.tasks_hide_done => "active",
            TasksView::All => "all",
            TasksView::Next7Days => "next7Days",
            TasksView::Overdue => "overdue",
            TasksView::Completed => "completed",
        }
    }

    /// Show the tasks of a view ([`TasksView::CODES`]).
    pub fn set_tasks_view(&mut self, code: &str) -> CmdResult {
        let (view, hide_done) = match code.trim() {
            c if c.eq_ignore_ascii_case("all") => (TasksView::All, false),
            c if c.eq_ignore_ascii_case("active") => (TasksView::All, true),
            c if c.eq_ignore_ascii_case("next7Days") => (TasksView::Next7Days, false),
            c if c.eq_ignore_ascii_case("overdue") => (TasksView::Overdue, false),
            c if c.eq_ignore_ascii_case("completed") => (TasksView::Completed, false),
            c => return Err(CmdError::Params(format!("`view` is {}, not `{c}`", TasksView::CODES.join(", ")))),
        };
        self.prefs.tasks_view = view;
        self.prefs.tasks_hide_done = hide_done;
        Ok(serde_json::json!({"view": self.tasks_view_code()}))
    }

    /// The tasks a search finds, of the view shown (done ones left out when the list hides
    /// them), in no order; of the task list shown alone, when one is.
    fn tasks_matching(&self, query: &str) -> Vec<ListedTask<'_>> {
        let words: Vec<String> = fold_all(query).split(' ').filter(|w| !w.is_empty()).map(str::to_string).collect();
        let view = self.prefs.tasks_view;
        let hide_done = self.prefs.tasks_hide_done && view == TasksView::All;
        let today = sammail_model::dates::today(&self.clock);
        let only = self.shown_task_list();
        self.pim
            .iter()
            .flat_map(|(a, p)| {
                p.tasks
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| only.is_none_or(|l| t.list == l))
                    .filter(move |(_, t)| !(hide_done && t.task.is_done()) && view.shows(&t.task, today))
                    .filter(|(_, t)| task_matches(&t.task, &words))
                    .map(|(at, t)| ListedTask { account: a, list: &t.list, task: &t.task, at })
            })
            .collect()
    }

    /// The task with a uid, and its account.
    pub fn find_task(&self, uid: &str) -> Option<TaskRef> {
        self.pim.iter().find_map(|(a, p)| {
            p.tasks.iter().find(|t| t.task.uid == uid).map(|t| TaskRef { account: a.clone(), list: t.list.clone(), task: t.task.clone() })
        })
    }

    /// Tasks go to the server only where it keeps them: an on-premises Exchange account's Tasks
    /// folder (issue #161), as its notes go to its Notes folder.
    fn tasks_sync(&self, account: &str) -> bool {
        self.account(account).is_some_and(|a| a.config.ews.is_some())
    }

    /// Whether a task made in `account` (or the one a new task goes to) keeps its link to the
    /// message it was made from (issue #325): on a CalDAV server, as its `URL`, and on this
    /// computer; not in an Exchange account's Tasks folder, read back from Exchange as it keeps
    /// it (Outlook keeps the message itself in the task, as a file, which SamMail doesn't
    /// write).
    pub(crate) fn task_keeps_link(&self, account: Option<&str>) -> bool {
        self.account_or_shown(account).is_ok_and(|a| !self.tasks_sync(&a))
    }

    /// The message with this `Message-ID` that's on this computer (issue #325: the one a task
    /// was made from), wherever it was filed since: the list shown first, then `account`'s
    /// folders, then every other account's. Folders not read yet are read from the cache, not
    /// kept read.
    pub fn message_by_id(&self, id: &str, account: Option<&str>) -> Option<MessageKey> {
        let id = sammail_model::thread::norm_id(id);
        if id.is_empty() {
            return None;
        }
        let same = |m: &Summary| sammail_model::thread::norm_id(&m.message_id) == id;
        if let Some(m) = self.list.iter().find(|m| same(m)) {
            return Some(m.key.clone());
        }
        let mut accounts: Vec<_> = self.accounts.iter().collect();
        accounts.sort_by_key(|a| Some(a.config.id.as_str()) != account);
        for a in accounts {
            for f in a.folders.iter().filter(|f| f.selectable) {
                let found = match self.cache.get(&(a.config.id.clone(), f.path.clone())) {
                    Some(st) => st.messages.iter().find(|m| same(m)).map(|m| m.key.clone()),
                    // One that can't be read is looked past.
                    None => self
                        .store
                        .as_ref()
                        .and_then(|s| s.load_folder(&a.config.id, &f.path).ok())
                        .and_then(|st| st.messages.iter().find(|m| same(m)).map(|m| m.key.clone())),
                };
                if found.is_some() {
                    return found;
                }
            }
        }
        None
    }

    /// The accounts a task list can be made on (issue #294): those whose calendars are on a
    /// CalDAV server, found.
    pub fn task_list_accounts(&self) -> Vec<&str> {
        self.accounts
            .iter()
            .filter(|a| a.config.has_server() && a.config.graph.is_none() && a.config.ews.is_none())
            .filter(|a| self.pim.get(&a.config.id).is_some_and(|p| p.caldav_home.as_deref().is_some_and(|h| !h.is_empty())))
            .map(|a| a.config.id.as_str())
            .collect()
    }

    /// Each account's CalDAV task lists (issue #201), in the order the server gave them.
    pub fn task_lists(&self) -> Vec<(&str, &sammail_model::pim::TaskList)> {
        self.accounts
            .iter()
            .filter_map(|a| self.pim.get(&a.config.id).map(|p| (a.config.id.as_str(), p)))
            .flat_map(|(a, p)| p.task_lists.iter().map(move |l| (a, l)))
            .collect()
    }

    /// Whether a task's item on the server holds more than it ([`StoredTask::partial`]).
    pub fn task_partial(&self, uid: &str) -> bool {
        self.pim.values().flat_map(|p| &p.tasks).any(|t| t.task.uid == uid && t.partial)
    }

    /// The tasks' reminders due at `now`: those not done whose reminder time has passed, that
    /// weren't dismissed and aren't snoozed past `now`, unless the day the task was due (or the
    /// reminder itself, when it has none) ended a day ago, as an event's reminder goes.
    pub fn task_reminders(&self, now: i64) -> Vec<DueReminder> {
        let mut out = Vec::new();
        for (account, p) in &self.pim {
            if self.account(account).is_none() {
                continue;
            }
            for t in p.tasks.iter().map(|t| &t.task).filter(|t| !t.is_done()) {
                let Some(at) = t.reminder else { continue };
                let key = ReminderKey { account, uid: &t.uid, at }.to_string();
                let due = match self.prefs.reminders.get(&key) {
                    // Dismissed (an event's are kept negative, with when: a task's is for good).
                    Some(v) if *v <= 0 => continue,
                    Some(until) => *until,
                    None => at,
                };
                let (start, end) = match t.due {
                    Some(d) => (self.clock.utc(d), self.clock.utc(d).saturating_add(86_400)),
                    None => (at, at),
                };
                if due > now || end < now.saturating_sub(REMINDER_KEPT_AFTER_END) {
                    continue;
                }
                out.push(DueReminder {
                    key,
                    account: account.clone(),
                    uid: t.uid.clone(),
                    occurrence: at,
                    summary: t.title.clone(),
                    location: String::new(),
                    start,
                    end,
                    all_day: t.due.is_some(),
                    due,
                    task: true,
                    message: None,
                });
            }
        }
        out
    }

    /// Tasks due in `[from, to)` as the calendar draws them: on their due day, all day, each
    /// in its account's colour (or its first category's), done ones as completed. They aren't
    /// events: `task` is set, and the uid is the task's.
    pub fn task_items(&self, from: i64, to: i64) -> Vec<AgendaItem> {
        let mut out = Vec::new();
        for (account, p) in &self.pim {
            let Some(acc) = self.account(account) else { continue };
            for t in p.tasks.iter().map(|t| &t.task) {
                let Some(due) = t.due else { continue };
                let start = self.clock.utc(due);
                if start >= to || start.saturating_add(86_400) <= from {
                    continue;
                }
                out.push(AgendaItem {
                    account: account.clone(),
                    calendar: TASKS_CALENDAR.into(),
                    uid: t.uid.clone(),
                    occurrence: due,
                    recurring: t.rrule.is_some(),
                    summary: t.title.clone(),
                    location: String::new(),
                    start,
                    end: start.saturating_add(86_400),
                    all_day: true,
                    color: CalColor::Account(acc.config.color),
                    category: t.categories.first().map(|c| self.category_color_of(c)),
                    status: if t.is_done() { "COMPLETED".into() } else { String::new() },
                    needs_reply: false,
                    privacy: ical::Privacy::Public,
                    show_as: ical::ShowAs::Busy,
                    task: true,
                    busy_only: false,
                });
            }
        }
        // Each day's done ones after the rest.
        out.sort_by(|a, b| (a.start, !a.status.is_empty(), &a.summary).cmp(&(b.start, !b.status.is_empty(), &b.summary)));
        out
    }
}