//! What a start works out before anything opens: what SamMail was started with, whether it's
//! portable, whether another SamMail already runs on the same data, and the log.

pub(super) mod args;
pub(super) mod logfile;
pub(super) mod portable;
pub(super) mod single_instance;
