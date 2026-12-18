//! Mail-only regression tests for the retired calendar command surface.
//! Legacy calendar test sources remain in calendar/ for reference, but are
//! not compiled into the mail-only suite because those features are absent.
use super::*;

#[test]
fn calendar_commands_are_not_available_in_mail_only_mode() {
    let mut s = sample_session("mail-only-calendar");
    for command in ["calendar.openShared", "calendar.closeShared", "event.create", "event.delete", "invite.respond", "contact.create", "contact.update", "contact.fromMessage", "contact.searchDirectory", "contact.allowDirectory", "contact.refreshDirectory", "task.complete"] {
        assert!(matches!(s.run(command, &json!({})), Err(CmdError::Unknown(_))), "{command} must not be registered");
    }
}
