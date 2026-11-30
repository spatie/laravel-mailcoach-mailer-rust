#![doc = include_str!("../README.md")]

use std::{collections::BTreeMap, fmt, sync::LazyLock, time::Duration};

use base64::{Engine, engine::general_purpose::STANDARD};
use laravel::{
    config::mail::MailerConfig,
    http::client::{self, Client},
    mail::{Address, Drivers, Email, SentMessage, Transport, TransportOption},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Settings for one named Mailcoach mailer. Debug output hides the API token.
#[derive(Clone)]
pub struct Mailcoach {
    domain: String,
    token: String,
    api_base_url: Option<String>,
    timeout: Duration,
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

/// Register the `mailcoach` driver before the application boots.
pub fn register(drivers: &mut Drivers) {
    drivers.extend("mailcoach", async |_app, definition| {
        MailcoachTransport::new(definition.settings::<Mailcoach>()?.clone())
            .map_err(|error| laravel::Error::new(500, error))
    });
}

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

/// Invalid Mailcoach transport settings.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// An API token is required.
    #[error("the Mailcoach mailer needs a nonempty API token")]
    MissingToken,
    /// A domain or absolute HTTP(S) base URL is required.
    #[error(
        "the Mailcoach mailer needs a domain or an absolute HTTP(S) API base URL without credentials, query, or fragment"
    )]
    InvalidEndpoint,
    /// A timeout must be positive.
    #[error("the Mailcoach mailer timeout must be greater than zero")]
    InvalidTimeout,
}

/// A message or API response the Mailcoach transport cannot accept.
#[derive(Debug, thiserror::Error)]
pub enum DeliveryError {
    /// The transactional endpoint has no fields for generic headers or tags.
    #[error(
        "Mailcoach's transactional endpoint does not support custom headers or tags; use Mailcoach Options for replacements and mailer selection"
    )]
    UnsupportedMetadata,
    /// Attachments exceed the framework's aggregate 25 MiB limit.
    #[error("Mailcoach attachments exceed 25 MiB in total")]
    AttachmentsTooLarge,
    /// Mailcoach returned a status other than 200 or 204.
    #[error("Mailcoach rejected the email with HTTP {status}: {body}")]
    Api {
        /// The HTTP response status.
        status: u16,
        /// Mailcoach's complete error body; it may contain recipient data.
        body: String,
        /// Preserves the response so the framework can classify queued failures.
        #[source]
        source: client::Error,
    },
}

static CLIENT: LazyLock<Client> = LazyLock::new(Client::for_provider);

/// Sends native framework emails to Mailcoach's transactional HTTP endpoint.
#[derive(Debug)]
pub struct MailcoachTransport {
    settings: Mailcoach,
    endpoint: String,
}

impl MailcoachTransport {
    /// Build a transport without contacting Mailcoach.
    ///
    /// # Errors
    /// Returns a [`ConfigError`] for missing credentials, invalid URLs or a zero timeout.
    pub fn new(settings: Mailcoach) -> Result<Self, ConfigError> {
        if settings.token.trim().is_empty() {
            return Err(ConfigError::MissingToken);
        }
        if settings.timeout.is_zero() {
            return Err(ConfigError::InvalidTimeout);
        }
        let base = match settings
            .api_base_url
            .as_deref()
            .filter(|url| !url.is_empty())
        {
            Some(url) => url.to_owned(),
            None => {
                if settings.domain.is_empty() || settings.domain.contains(['/', '?', '#', '@', ':'])
                {
                    return Err(ConfigError::InvalidEndpoint);
                }
                format!("https://{}", settings.domain)
            }
        };
        let url = url::Url::parse(&base).map_err(|_| ConfigError::InvalidEndpoint)?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(ConfigError::InvalidEndpoint);
        }
        let endpoint = format!(
            "{}/api/transactional-mails/send",
            url.as_str().trim_end_matches('/')
        );
        Ok(Self { settings, endpoint })
    }
}

impl Transport for MailcoachTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        if !email.headers().is_empty() || !email.tags().is_empty() {
            return Err(laravel::Error::new(500, DeliveryError::UnsupportedMetadata));
        }
        let mut attachments = Vec::with_capacity(email.attachments().len());
        let mut remaining: usize = 25 * 1024 * 1024;
        for attachment in email.attachments() {
            let bytes = attachment.bytes().await?;
            remaining = remaining
                .checked_sub(bytes.len())
                .ok_or_else(|| laravel::Error::new(500, DeliveryError::AttachmentsTooLarge))?;
            let mut entry = json!({
                "name": attachment.file_name(),
                "content": STANDARD.encode(&bytes),
                "content_type": attachment.mime_type(),
            });
            if let Some(id) = attachment.content_id() {
                entry["content_id"] = format!("cid:{id}").into();
            }
            attachments.push(entry);
        }
        let mut body = json!({
            "from": email.from().to_string(),
            "to": addresses(email.to()),
            "cc": addresses(email.cc()),
            "bcc": addresses(email.bcc()),
            "reply_to": addresses(email.reply_to()),
            "subject": email.subject(),
            "html": email.html(),
            "text": email.text(),
            "attachments": attachments,
        });
        if let Some(options) = email.option::<Options>()? {
            if let Some(name) = options.mail_name {
                body["mail_name"] = name.into();
            }
            if !options.replacements.is_empty() {
                body["replacements"] = serde_json::to_value(options.replacements)?;
            }
            if let Some(mailer) = options.mailer {
                body["mailer"] = mailer.into();
            }
            if options.fake {
                body["fake"] = "1".into();
            }
        }
        let response = CLIENT
            .post(&self.endpoint)
            .token(&self.settings.token)
            .header("Accept", "application/json")
            .json(body)
            .timeout(self.settings.timeout)
            .send()
            .await
            .map_err(|error| laravel::Error::new(500, error).context("couldn't reach Mailcoach"))?;
        if !matches!(response.status().as_u16(), 200 | 204) {
            return Err(laravel::Error::new(
                500,
                DeliveryError::Api {
                    status: response.status().as_u16(),
                    body: response.text().into_owned(),
                    source: client::Error::Status(Box::new(response)),
                },
            ));
        }
        // Mailcoach also accepts an empty 200 or 204; it does not promise a message ID.
        Ok(SentMessage::default())
    }
}

fn addresses(addresses: &[Address]) -> String {
    addresses
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
