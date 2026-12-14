//! Flagged mail across folders, including follow-up dates and message reminders.

use super::*;

/// Flagged messages kept of one folder, at most (the newest).
const FLAGGED_PER_FOLDER: usize = 500;

/// The flagged mail of every folder, as read from the cache.
#[derive(Default)]
pub struct TodoMail {
    pub(super) read: BTreeMap<(String, String), Vec<SharedSummary>>,
    /// Folders to read, or to read again.
    stale: BTreeSet<(String, String)>,
    /// Every folder has been asked for once.
    begun: bool,
}

impl Session {
    /// A folder's mail changed: its flagged mail is read again.
    pub(crate) fn todo_folder_changed(&mut self, account: &str, folder: &str) {
        if self.todo.begun {
            self.todo.stale.insert((account.to_string(), folder.to_string()));
        }
    }

    /// A change made here to messages: what it takes off the task list goes at once, and what it
    /// puts there comes when it's already in the list on screen. A local account's folders are
    /// read again (they're changed on disk by now); a server's, when the server answers.
    pub(crate) fn todo_op(&mut self, account: &str, op: &Op) {
        if !self.todo.begun {
            return;
        }
        self.todo_follow_up_op(op);
        let gone: &[MessageKey] = match op {
            Op::SetFlag { keys, flag: Flag::Flagged, on: false } | Op::Move { keys, .. } | Op::Expunge { keys } => keys,
            Op::SetFlag { keys, flag: Flag::Flagged, on: true } => {
                // The list walked once, and each folder's kept list once (select all and Flag
                // in a list of 20,000 looked each key up in all of it: 470 ms); the newest kept of
                // each folder, however the list is arranged, as many as reading the folder keeps.
                let flagged: HashSet<&MessageKey> = keys.iter().collect();
                let mut new: BTreeMap<(String, String), Vec<SharedSummary>> = BTreeMap::new();
                for m in self.list.iter().filter(|m| flagged.contains(&m.key)) {
                    let mut m = (**m).clone();
                    m.flags.flagged = true;
                    new.entry((m.key.account.clone(), m.key.folder.clone())).or_default().push(SharedSummary::new(m));
                }
                for (folder, mut add) in new {
                    let kept = self.todo.read.entry(folder).or_default();
                    let there: HashSet<&MessageKey> = kept.iter().map(|m| &m.key).collect();
                    add.retain(|m| !there.contains(&m.key));
                    add.append(kept);
                    add.sort_by_key(|m| std::cmp::Reverse(m.when()));
                    add.truncate(FLAGGED_PER_FOLDER);
                    *kept = add;
                }
                &[]
            }
            _ => &[],
        };
        let gone: HashSet<&MessageKey> = gone.iter().collect();
        let folders: BTreeSet<(&str, &str)> = gone.iter().map(|k| (k.account.as_str(), k.folder.as_str())).collect();
        for (account, folder) in folders {
            if let Some(kept) = self.todo.read.get_mut(&(account.to_string(), folder.to_string())) {
                kept.retain(|m| !gone.contains(&m.key));
            }
        }
        if self.account(account).is_none_or(AccountState::is_local) {
            let folders: BTreeSet<String> =
                op.keys().iter().map(|k| k.folder.clone()).chain(if let Op::Move { to, .. } = op { Some(to.clone()) } else { None }).collect();
            for f in folders {
                self.todo_folder_changed(account, &f);
            }
        }
    }

    /// Read one folder's flagged mail from the cache; whether more folders wait. The first call
    /// asks for every folder of every account but the ones mail is thrown away or written in.
    pub fn todo_step(&mut self) -> bool {
        if !self.todo.begun {
            self.todo.begun = true;
            for a in &self.accounts {
                for f in a.folders.iter().filter(|f| f.selectable && !matches!(f.look(), FolderRole::Trash | FolderRole::Junk | FolderRole::Drafts)) {
                    self.todo.stale.insert((a.config.id.clone(), f.path.clone()));
                }
            }
        }
        // A folder whose marks are still being written is read once they're on disk, as the
        // window reads no such folder (`Store::marks_waiting_for`): reading it now held the frame
        // up to ten seconds for them on a slow disk, then read the folder as it was, a message
        // just marked complete back on the list.
        let store = self.store.clone();
        let waiting = |k: &(String, String)| store.as_ref().is_some_and(|s| s.marks_waiting_for(&k.0, Some(&k.1)));
        let Some(next) = self.todo.stale.iter().find(|k| !waiting(k)).cloned() else { return !self.todo.stale.is_empty() };
        self.todo.stale.remove(&next);
        // A folder's flagged mail with a reminder in it, read or gone (gap 9): the Reminders
        // window works its list out again at once, not at its next look.
        let reminds = |s: &Session, list: &[SharedSummary]| list.iter().any(|m| s.message_reminder(m).is_some());
        let had = self.todo.read.get(&next).is_some_and(|l| reminds(self, l));
        let known = self.account(&next.0).is_some_and(|a| a.folders.iter().any(|f| f.path == next.1));
        let flagged: Vec<SharedSummary> = match self.store.as_ref().filter(|_| known).map(|s| s.load_folder(&next.0, &next.1)) {
            Some(Ok(st)) => st.messages.into_iter().filter(|m| m.flags.flagged).take(FLAGGED_PER_FOLDER).collect(),
            // A folder with nothing kept, or gone: nothing flagged in it.
            _ => Vec::new(),
        };
        if had || reminds(self, &flagged) {
            self.pim_revision = self.pim_revision.wrapping_add(1);
        }
        if flagged.is_empty() {
            self.todo.read.remove(&next);
        } else {
            self.todo.read.insert(next, flagged);
        }
        !self.todo.stale.is_empty()
    }

    /// The flagged message of the task list with this key.
    pub fn todo_message(&self, key: &MessageKey) -> Option<&Summary> {
        self.todo_shared(key).map(|m| &**m)
    }

    /// [`Session::todo_message`], shared.
    pub(crate) fn todo_shared(&self, key: &MessageKey) -> Option<&SharedSummary> {
        self.todo.read.get(&(key.account.clone(), key.folder.clone()))?.iter().find(|m| &m.key == key)
    }

    /// The To-Do Bar's copy of flagged mail follows a change to a flag's day or reminder made
    /// here (the server's answer reads the folder again later): or a dismissed reminder would
    /// come back until then.
    fn todo_follow_up_op(&mut self, op: &Op) {
        let (keys, change): (&[MessageKey], &dyn Fn(&mut sammail_model::Flags)) = match op {
            Op::SetReminder { keys, at } => (keys, &|f| f.reminder = *at),
            Op::SetFollowUp { keys, due } => (keys, &|f| f.follow_up_due = due.map(|d| d.day)),
            _ => return,
        };
        let keys: HashSet<&MessageKey> = keys.iter().collect();
        for list in self.todo.read.values_mut() {
            for m in list.iter_mut().filter(|m| keys.contains(&m.key)) {
                change(&mut SharedSummary::make_mut(m).flags);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mail_only_tracks_folder_changes_after_first_scan() {
        let mut mail = Session::open_mail(None, Clock::default());
        assert!(!mail.todo_step());
        mail.apply(Event::FolderChanged { account: "test".into(), folder: "Inbox".into() });
        assert!(mail.todo.stale.contains(&("test".into(), "Inbox".into())));
    }
}
