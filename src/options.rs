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

impl Options {
    /// Use a saved transactional email, keeping other options at their defaults.
    #[must_use]
    pub fn new(mail_name: impl Into<String>) -> Self {
        Self {
            mail_name: Some(mail_name.into()),
            ..Self::default()
        }
    }

    /// Set a replacement, overwriting any earlier value with the same name.
    #[must_use]
    pub fn replacement(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.replacements.insert(name.into(), value.into());
        self
    }

    /// Select Mailcoach's sending mailer, not the framework's named mailer.
    #[must_use]
    pub fn mailer(mut self, mailer: impl Into<String>) -> Self {
        self.mailer = Some(mailer.into());
        self
    }

    /// Ask Mailcoach to record a fake send. This still sends an HTTP request.
    #[must_use]
    pub fn fake(mut self, fake: bool) -> Self {
        self.fake = fake;
        self
    }
}

impl TransportOption for Options {
    const NAME: &'static str = "mailcoach.options";
}
