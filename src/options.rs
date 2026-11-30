use std::collections::BTreeMap;

use laravel::mail::TransportOption;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Mailcoach-specific metadata attached with `Message::with`.
/// These options are serialized by the framework, including when queued.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Options {
    /// Name of a saved transactional email in Mailcoach.
    pub mail_name: Option<String>,
    /// Values substituted into the saved email. Values may be structured JSON.
    #[serde(default)]
    pub replacements: BTreeMap<String, Value>,
    /// Mailcoach's sending mailer, not the framework's named mailer.
    pub mailer: Option<String>,
    /// Ask Mailcoach to record a fake send. Defaults to false.
    #[serde(default)]
    pub fake: bool,
}

impl TransportOption for Options {
    const NAME: &'static str = "mailcoach.options";
}
