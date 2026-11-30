use laravel::http::client;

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
        /// The HTTP response status (403: unauthorized; 422: invalid email).
        status: u16,
        /// Mailcoach's complete error body; it may contain recipient data.
        body: String,
        /// Preserves the response so the framework can classify queued failures.
        #[source]
        source: client::Error,
    },
}
