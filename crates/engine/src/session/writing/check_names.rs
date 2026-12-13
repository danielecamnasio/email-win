//! Resolve recipient names from mail history. Keep pending empty for existing callers.

use std::collections::HashMap;

use sammail_model::addr::check_names::{self, MAX_PEOPLE};
use serde_json::{Value, json};

use super::*;

/// The recipient boxes, as Check Names says them.
const FIELDS: [&str; 3] = ["to", "cc", "bcc"];

impl Session {
    /// Resolve recipients locally without sending typed names to a directory.
    pub fn check_names(&mut self) -> CmdResult {
        let c = self.composing_mut()?;
        if c.sending {
            return Err(CmdError::Disabled("the message is being sent".into()));
        }
        let texts = [c.to.clone(), c.cc.clone(), c.bcc.clone()];
        let found = self.look_up_names(&texts);
        let (mut resolved, mut several, mut none) = (0usize, Vec::new(), Vec::new());
        let mut after: Vec<Option<String>> = Vec::new();
        for (field, text) in FIELDS.iter().zip(texts.iter()) {
            let checked = check_names::check_names(text, |t| found.get(t).cloned().unwrap_or_default());
            resolved = resolved.saturating_add(checked.resolved);
            for u in checked.unresolved {
                if !u.people.is_empty() {
                    let people: Vec<Value> = u.people.iter().map(|p| json!({"name": p.name, "email": p.email})).collect();
                    several.push(json!({"field": field, "typed": u.typed, "people": people}));
                } else {
                    none.push(json!({"field": field, "typed": u.typed}));
                }
            }
            after.push((checked.resolved > 0).then_some(checked.field));
        }
        let c = self.composing_mut()?;
        // Only a box with someone put in changes: the others stay as typed.
        for (field, text) in [&mut c.to, &mut c.cc, &mut c.bcc].into_iter().zip(after) {
            if let Some(text) = text {
                *field = text;
            }
        }
        Ok(json!({"resolved": resolved, "several": several, "none": none, "pending": []}))
    }

    /// Resolve recipients locally without sending typed names to a directory.
    pub fn check_names_in(&mut self, text: &str) -> CmdResult {
        let found = self.look_up_names(&[text.to_string()]);
        let checked = check_names::check_names(text, |t| found.get(t).cloned().unwrap_or_default());
        let (mut several, mut none) = (Vec::new(), Vec::new());
        for u in checked.unresolved {
            if !u.people.is_empty() {
                let people: Vec<Value> = u.people.iter().map(|p| json!({"name": p.name, "email": p.email})).collect();
                several.push(json!({"typed": u.typed, "people": people}));
            } else {
                none.push(json!({"typed": u.typed}));
            }
        }
        let text = if checked.resolved > 0 { checked.field } else { text.to_string() };
        Ok(json!({"text": text, "resolved": checked.resolved, "several": several, "none": none, "pending": []}))
    }

    /// Look up each distinct token once in local mail history.
    fn look_up_names(&mut self, texts: &[String]) -> HashMap<String, Vec<EmailAddress>> {
        let mut typed: Vec<String> = Vec::new();
        for t in texts {
            for u in check_names::check_names(t, |_| Vec::new()).unresolved {
                if !typed.contains(&u.typed) {
                    typed.push(u.typed);
                }
            }
        }
        self.ensure_contacts();
        let now = self.clock.now;
        let mut found: HashMap<String, Vec<EmailAddress>> = HashMap::new();
        for t in &typed {
            let people: Vec<EmailAddress> =
                self.contacts.as_ref().map(|b| b.suggest(t, MAX_PEOPLE, now)).unwrap_or_default().into_iter().map(|c| c.address).collect();
            found.insert(t.clone(), people);
        }
        found
    }

    /// The person picked for a name Check Names offered several for: put in where `typed` was in
    /// the box `field` (`to`, `cc` or `bcc`).
    pub fn pick_name(&mut self, field: &str, typed: &str, person: &EmailAddress) -> CmdResult {
        if !person.is_valid() {
            return Err(CmdError::Params(format!("`{}` isn't an address", person.email)));
        }
        let c = self.composing_mut()?;
        let text = match field {
            "to" => &mut c.to,
            "cc" => &mut c.cc,
            "bcc" => &mut c.bcc,
            other => return Err(CmdError::Params(format!("`{other}` isn't to, cc or bcc"))),
        };
        let picked = check_names::pick(text, typed, person).ok_or_else(|| CmdError::Disabled(format!("“{typed}” isn't in the box any more")))?;
        *text = picked;
        Ok(json!({"field": field, "text": text.clone()}))
    }
}
