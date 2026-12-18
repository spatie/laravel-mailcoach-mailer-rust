use laravel::{foundation::ServiceProvider, mail::Drivers};
use spatie_package_tools::Package;

use crate::{Mailcoach, MailcoachTransport, commands::SendTestMail};

/// Register config, the `mailcoach` driver, and `mailcoach-mailer:send-test`.
///
/// The provider does not select the default mailer. Configure a named mailer
/// using the [`Mailcoach`] section, or supply settings for each named mailer.
#[must_use]
pub fn service_provider() -> impl ServiceProvider {
    Package::<Mailcoach>::new("mailcoach-mailer")
        .config(|config, env| {
            config.set(Mailcoach::from_env(env));
        })
        .register(|app| register(app.mail()))
        .command::<SendTestMail>()
}

/// Register only the `mailcoach` driver before the application boots.
pub fn register(drivers: &mut Drivers) {
    drivers.extend("mailcoach", async |_app, definition| {
        MailcoachTransport::new(definition.settings::<Mailcoach>()?.clone())
            .map_err(|error| laravel::Error::new(500, error))
    });
}
