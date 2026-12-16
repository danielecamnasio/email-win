//! Optional DAV settings retained when reading and writing existing mail accounts.

use serde::{Deserialize, Serialize};

/// Where an account's calendars and contacts are, given by hand: CalDAV and CardDAV addresses
/// (any of the server's, its own address, a home or one calendar: each is followed to the user's
/// home), and their own user name, whose password is kept apart in the keychain.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DavSettings {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub caldav: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub carddav: String,
    /// Signs in as this user with its own password (`None`: as the mail server does).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

impl DavSettings {
    pub(super) fn has_endpoint(&self) -> bool {
        !self.caldav.trim().is_empty() || !self.carddav.trim().is_empty()
    }

    pub(super) fn endpoints(&self) -> (String, String) {
        let normalized = |url: &str| url.trim().trim_end_matches('/').to_lowercase();
        (normalized(&self.caldav), normalized(&self.carddav))
    }
}
