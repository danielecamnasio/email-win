//! Parse unsaved fields for print preview without registering task commands.

use sammail_model::pim::{Task, TaskPriority, TaskStatus};

use super::*;

fn day_param(s: &Session, v: &Value, k: &str) -> Result<Option<Option<i64>>, CmdError> {
    match v.get(k) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(Value::String(x)) if x.trim().is_empty() || x.trim() == "none" => Ok(Some(None)),
        Some(Value::String(x)) => match parse_local(x, &s.clock) {
            Some((t, true)) => Ok(Some(Some(t))),
            Some((t, false)) => Ok(Some(Some(s.clock.local(t).div_euclid(86_400).saturating_mul(86_400)))),
            None => Err(CmdError::Params(format!("`{x}` is not a date (YYYY-MM-DD)"))),
        },
        Some(_) => Err(CmdError::Params(format!("`{k}` is a date (YYYY-MM-DD)"))),
    }
}

pub(super) fn task_from(s: &Session, v: &Value, mut t: Task) -> Result<Task, CmdError> {
    if let Some(x) = p::str(v, "title") {
        t.title = x.chars().take(1_000).collect();
    }
    if let Some(x) = p::str(v, "notes") {
        t.notes = x.chars().take(100_000).collect();
    }
    if let Some(d) = day_param(s, v, "start")? {
        t.start = d;
    }
    if let Some(d) = day_param(s, v, "due")? {
        t.due = d;
    }
    if let Some(x) = p::str(v, "priority") {
        t.priority = TaskPriority::from_code(x).ok_or_else(|| CmdError::Params(format!("`{x}` is not low, normal or high")))?;
    }
    if let Some(n) = v.get("percent") {
        let n = n.as_u64().filter(|n| *n <= 100).ok_or_else(|| CmdError::Params("`percent` is 0 to 100".into()))?;
        t.percent = u8::try_from(n).unwrap_or(100);
        // Less than all of it: not done, whatever it was.
        if t.percent < 100 && t.is_done() {
            t.status = if t.percent > 0 { TaskStatus::InProgress } else { TaskStatus::NotStarted };
        }
    }
    if let Some(x) = p::str(v, "status") {
        let status = TaskStatus::from_code(x).ok_or_else(|| CmdError::Params(format!("`{x}` is not a task status")))?;
        // Taken out of done without a percent of its own: it starts again.
        if t.is_done() && status != TaskStatus::Completed && v.get("percent").is_none() {
            t.percent = 0;
        }
        t.status = status;
    }
    if let Some(list) = categories_param(v) {
        t.categories = list;
    }
    match v.get("reminder") {
        None => {}
        Some(Value::Null) => t.reminder = None,
        Some(Value::String(x)) if matches!(x.trim(), "" | "none") => t.reminder = None,
        Some(Value::String(x)) => match parse_local(x, &s.clock) {
            // A day alone reminds at nine in its morning, as Outlook's task reminders do by default.
            Some((day, true)) => t.reminder = Some(s.clock.utc(day.saturating_add(9 * 3600))),
            Some((at, false)) => t.reminder = Some(at),
            None => return Err(CmdError::Params(format!("`{x}` is not a date and time (YYYY-MM-DDTHH:MM)"))),
        },
        Some(_) => return Err(CmdError::Params("`reminder` is a date and time (YYYY-MM-DDTHH:MM) or none".into())),
    }
    if let Some(rule) = repeat_param(v)? {
        t.rrule = rule;
    }
    Ok(t)
}
