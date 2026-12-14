//! Mail operations on saved personal data. Account replacement preserves local edits.

use super::{EmailAddress, Pim, Session};

pub(in crate::session) struct LocalData(Pim);

impl Session {
    pub(in crate::session) fn forget_personal_data(&mut self, id: &str) {
        self.pim.remove(id);
        self.pim_revision = self.pim_revision.wrapping_add(1);
        // A later account with this ID must be able to save its own data.
        self.pim_unread.remove(id);
    }

    pub(in crate::session) fn local_data_for_transfer(&self, id: &str) -> Result<LocalData, crate::CmdError> {
        // Graph migration removes the old account. Read its document before that
        // point, even when mail startup deliberately skipped personal data.
        let mut data: Pim = match (self.pim.get(id), &self.store) {
            (Some(p), _) if self.personal_data_enabled && !self.pim_unread.contains(id) => p.clone(),
            (_, Some(store)) => store.load_account_doc(id, super::PIM_DOC).map_err(|e| {
                crate::CmdError::Disabled(format!("Cannot preserve local account data: {e}"))
            })?,
            _ => Pim::default(),
        };
        data.leave_server();
        Ok(LocalData(data))
    }

    pub(in crate::session) fn restore_local_data(&mut self, id: &str, data: LocalData) {
        if !self.personal_data_enabled {
            if let Some(store) = &self.store {
                if let Err(e) = store.save_account_doc(id, super::PIM_DOC, &data.0) {
                    self.notice(format!("Could not restore local account data: {e}"), true);
                }
            }
            return;
        }
        *self.pim_mut(id) = data.0;
        self.after_pim_change(id, false);
    }

    pub(in crate::session) fn disconnect_personal_data(&mut self, id: &str) {
        self.pim_mut(id).leave_server();
        self.save_pim(id);
    }

    /// An empty saved book must never fall back to all mail correspondents.
    pub(in crate::session) fn saved_recipients(&self, source: &str, query: &str, limit: usize) -> Option<Vec<EmailAddress>> {
        let book = source.strip_prefix("book:").and_then(|b| b.split_once(':'));
        if source == "people" || book.is_some() {
            let v: Vec<EmailAddress> = self
                .people(query)
                .into_iter()
                .filter(|p| book.is_none_or(|(a, b)| p.account == a && p.book == b))
                .flat_map(|p| p.card.emails.iter().map(|e| EmailAddress::new(p.card.display(), e.value.clone())).collect::<Vec<_>>())
                .take(limit)
                .collect();
            return Some(v);
        }
        None
    }

    /// The address books Select Names can show besides everyone (`all`) and every contact
    /// (`people`): each account's, as (source, name, the account's address).
    pub fn address_books(&self) -> Vec<(String, String, String)> {
        self.accounts
            .iter()
            .filter_map(|a| self.pim.get(&a.config.id).map(|p| (a, p)))
            .flat_map(|(a, p)| p.books.iter().map(move |b| (format!("book:{}:{}", a.config.id, b.id), b.name.clone(), a.config.email.clone())))
            .collect()
    }
}
