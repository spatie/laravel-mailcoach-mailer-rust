use laravel::{
    console::{Console, clap},
    mail::{self, Message},
};

/// Send a test email through a configured Mailcoach mailer.
#[derive(Debug, clap::Parser)]
#[command(name = "mailcoach-mailer:send-test")]
pub struct SendTestMail {
    /// Override the application's default sender address.
    #[arg(long)]
    pub from: Option<String>,
    /// Recipient address (prompted when omitted).
    #[arg(long)]
    pub to: Option<String>,
    /// Named Mailcoach mailer (defaults to the application's default mailer).
    #[arg(long)]
    pub mailer: Option<String>,
}

#[laravel::console::command]
impl SendTestMail {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let config = laravel::config();
        let name = self.mailer.as_deref().unwrap_or(&config.mail.default);
        if !config
            .mail
            .mailers
            .get(name)
            .is_some_and(|mailer| mailer.driver() == "mailcoach")
        {
            return Err(laravel::Error::new(
                500,
                std::io::Error::other(format!(
                    "Mailer `{name}` must be configured with the mailcoach driver"
                )),
            ));
        }
        let to = match self.to {
            Some(to) => to,
            None => {
                console
                    .ask("To which email address should we send a test?")
                    .default(config.mail.from.email())
                    .await?
            }
        };
        let mut message = Message::new()
            .subject("This is a test mail from Mailcoach")
            .text("Your Mailcoach transport is working.")
            .html("<p>Your Mailcoach transport is working.</p>");
        if let Some(from) = self.from {
            message = message.from(from);
        }
        console.info("Sending test email...");
        mail::mailer(name).to(&to).send(message).await?;
        console.info(format!(
            "A test mail has been sent, please check if it arrived at {to}."
        ));
        Ok(())
    }
}
