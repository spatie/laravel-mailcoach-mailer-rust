use std::{fmt, time::Duration};

use laravel::config::{Env, mail::MailerConfig};

/// Settings for a named Mailcoach mailer and the provider's typed config section.
#[derive(Clone)]
pub struct Mailcoach {
    pub(crate) domain: String,
    pub(crate) token: String,
    pub(crate) api_base_url: Option<String>,
    pub(crate) timeout: Duration,
}

impl Mailcoach {
    /// Use `https://{domain}` and a ten-second request timeout.
    /// Settings are checked when the transport is created on the first send.
    pub fn new(domain: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
            token: token.into(),
            api_base_url: None,
            timeout: Duration::from_secs(10),
        }
    }

    /// Read `MAILCOACH_DOMAIN`, `MAILCOACH_API_TOKEN`, `MAILCOACH_API_BASE_URL`
    /// and `MAILCOACH_TIMEOUT` (seconds) through the framework environment.
    pub fn from_env(env: &Env) -> Self {
        Self {
            domain: env.get("MAILCOACH_DOMAIN").unwrap_or_default(),
            token: env.get("MAILCOACH_API_TOKEN").unwrap_or_default(),
            api_base_url: env.get("MAILCOACH_API_BASE_URL"),
            timeout: Duration::from_secs(env.get("MAILCOACH_TIMEOUT").unwrap_or(10)),
        }
    }

    /// Override the API origin, optionally including a path prefix.
    /// Use HTTP only for a trusted internal service or a local test server.
    #[must_use]
    pub fn api_base_url(mut self, url: impl Into<String>) -> Self {
        self.api_base_url = Some(url.into());
        self
    }

    /// Limit how long the API request may take. Zero is rejected on first send.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
}

impl fmt::Debug for Mailcoach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Mailcoach")
            .field("domain", &self.domain)
            .field("token", &"[redacted]")
            .field("api_base_url", &self.api_base_url)
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl From<Mailcoach> for MailerConfig {
    fn from(settings: Mailcoach) -> Self {
        MailerConfig::custom("mailcoach").settings(settings).into()
    }
}
