#![doc = include_str!("../README.md")]

/// The registered test-mail console command.
pub mod commands;
mod config;
mod error;
mod options;
mod provider;
mod transport;

pub use config::Mailcoach;
pub use error::{ConfigError, DeliveryError, InvalidMailer};
pub use options::Options;
pub use provider::{register, service_provider};
pub use transport::MailcoachTransport;

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
