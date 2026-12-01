use std::sync::LazyLock;

use base64::{Engine, engine::general_purpose::STANDARD};
use laravel::{
    http::client::{self, Client},
    mail::{Address, Email, SentMessage, Transport},
};
use serde_json::json;

use crate::{ConfigError, DeliveryError, Mailcoach, Options};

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
        client::reqwest::header::HeaderValue::from_str(&format!("Bearer {}", settings.token))
            .map_err(|_| ConfigError::InvalidToken)?;
        if settings.timeout.is_zero() {
            return Err(ConfigError::InvalidTimeout);
        }
        let base = if let Some(url) = settings
            .api_base_url
            .as_deref()
            .filter(|url| !url.is_empty())
        {
            url.to_owned()
        } else {
            if settings.domain.is_empty() || settings.domain.contains(['/', '?', '#', '@', ':']) {
                return Err(ConfigError::InvalidEndpoint);
            }
            format!("https://{}", settings.domain)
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
