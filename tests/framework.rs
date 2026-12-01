//! Native provider, command, notification and customization contracts.

use std::collections::BTreeMap;

use laravel::{
    Application,
    console::{Console, clap},
    http::client,
    mail::{self, Mailable, Message},
    notification::{self, ReceivesMail},
    testing::MakesConsoleRequests,
};
use serde_json::{Value, json};
use spatie_mailcoach_mailer::{Mailcoach, Options, service_provider};

fn application() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("MAILCOACH_DOMAIN", "mailcoach.example.test"),
            ("MAILCOACH_TOKEN", "environment-token"),
            ("MAILCOACH_API_TOKEN", "sdk-only-token"),
            ("MAILCOACH_API_ENDPOINT", "http://127.0.0.1:9/sdk-api"),
            ("MAILCOACH_API_BASE_URL", "http://127.0.0.1:9/prefix/"),
            ("MAILCOACH_TIMEOUT", "3"),
        ])
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            let settings = config.section::<Mailcoach>().clone();
            config.mail.add_mailer("transactional", settings);
            config.mail.from = "sender@example.test".into();
            config.queue.add_connection(
                "priority-sync",
                laravel::config::queue::ConnectionConfig::Sync,
            );
        })
        .create()
}

#[laravel::test(app = application)]
async fn provider_uses_mailer_environment_not_sdk_credentials_without_selecting_a_default() {
    assert_eq!(laravel::config().mail.default, "log");
    let http = client::fake().prevent_stray_requests().with(
        "http://127.0.0.1:9/prefix/api/transactional-mails/send",
        client::response().status(204),
    );
    mail::mailer("transactional")
        .to("reader@example.test")
        .send(Message::new().text("From environment"))
        .await
        .unwrap();
    http.assert_sent_count(1)
        .assert_sent(|request| request.header("Authorization") == Some("Bearer environment-token"));
}

#[laravel::test]
async fn application_config_overrides_provider_defaults() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("MAILCOACH_TOKEN", "wrong-token")
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(
                Mailcoach::new("", "override-token").api_base_url("http://127.0.0.1:9/override"),
            );
            let settings = config.section::<Mailcoach>().clone();
            config.mail.add_mailer("custom", settings);
        })
        .create();
    app.scope(async || {
        let http = client::fake().prevent_stray_requests().with(
            "http://127.0.0.1:9/override/api/transactional-mails/send",
            client::response().status(204),
        );
        mail::mailer("custom")
            .to("reader@example.test")
            .send(Message::new().text("Override"))
            .await
            .unwrap();
        http.assert_sent_count(1).assert_sent(|request| {
            request.header("Authorization") == Some("Bearer override-token")
        });
    })
    .await;
}

#[laravel::test(app = application)]
async fn test_command_sends_with_explicit_sender_recipient_and_mailer(app: Application) {
    let http = client::fake().prevent_stray_requests().with(
        "http://127.0.0.1:9/prefix/api/transactional-mails/send",
        client::response().status(204),
    );
    app.command("mailcoach-mailer:send-test --mailer transactional --from custom@example.test --to reader@example.test")
        .await.assert_successful().assert_error_output_contains("please check if it arrived at reader@example.test");
    http.assert_sent_count(1).assert_sent(|request| {
        let body: Value = request.json().unwrap();
        body["from"] == "custom@example.test"
            && body["to"] == "reader@example.test"
            && body["subject"] == "This is a test mail from Mailcoach"
            && body["html"] == "<p>Your Mailcoach transport is working.</p>"
    });
}

#[laravel::test(app = application)]
async fn test_command_prompts_and_uses_default_sender(app: Application) {
    let mail = mail::fake();
    app.command("mailcoach-mailer:send-test --mailer transactional")
        .expects_question(
            "To which email address should we send a test?",
            "prompted@example.test",
        )
        .await
        .assert_successful();
    mail.assert_sent_times::<Message>(1)
        .assert_sent_where::<Message>(|sent| {
            sent.has_to("prompted@example.test") && sent.from().email() == "sender@example.test"
        });
}

#[laravel::test(app = application)]
async fn test_command_rejects_missing_and_non_mailcoach_mailers(app: Application) {
    let http = client::fake().prevent_stray_requests();
    let mail = mail::fake();
    for name in ["missing", "log"] {
        app.command(&format!(
            "mailcoach-mailer:send-test --mailer {name} --to reader@example.test"
        ))
        .await
        .assert_failed();
    }
    mail.assert_nothing_sent();
    http.assert_nothing_sent();
}

#[derive(Debug, clap::Parser)]
#[command(name = "mailcoach-mailer:send-test")]
struct HostSendTest;

#[laravel::console::command]
impl HostSendTest {
    #[expect(
        clippy::unused_async,
        reason = "The command macro requires async handlers"
    )]
    async fn handle(self, console: &mut Console) {
        console.line("Application-owned test command");
    }
}

#[laravel::test]
async fn application_command_replaces_the_package_command() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_commands(|commands, _| {
            commands.add::<HostSendTest>();
        })
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();

    app.command("mailcoach-mailer:send-test")
        .await
        .assert_successful()
        .assert_output_contains("Application-owned test command");
}

struct Approved {
    post_id: u64,
}

impl Mailable for Approved {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new().with(Options {
            mail_name: Some("approved".into()),
            replacements: BTreeMap::from([("post_id".into(), json!(self.post_id))]),
            ..Options::default()
        }))
    }
}

#[laravel::test(app = application)]
async fn custom_mailable_retains_native_queue_connection_queue_and_options() {
    let mail = mail::fake();
    mail::mailer("transactional")
        .to("reader@example.test")
        .queue(Approved { post_id: 42 })
        .on_connection("priority-sync")
        .on_queue("approvals")
        .await
        .unwrap();
    mail.assert_queued_where::<Approved>(|queued| {
        queued.connection() == "priority-sync"
            && queued.queue() == "approvals"
            && queued.mailable().post_id == 42
            && queued.option::<Options>().unwrap().unwrap().replacements["post_id"] == 42
    });
}

struct Reader;
impl ReceivesMail for Reader {
    fn mail_address(&self) -> Option<mail::Address> {
        Some("reader@example.test".into())
    }
}
struct Approval;
#[laravel::notification]
impl Approval {
    fn mail(&self, _reader: &Reader) -> impl Mailable {
        Approved { post_id: 84 }
    }
}

fn notifications_application() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.mail.add_mailer(
                "mailcoach",
                Mailcoach::new("", "notification-token").api_base_url("http://127.0.0.1:9"),
            );
            config.mail.default = "mailcoach".into();
        })
        .create()
}

#[laravel::test(app = notifications_application)]
async fn test_command_uses_default_mailer_and_fails_on_api_rejection(app: Application) {
    let http = client::fake().prevent_stray_requests().with(
        "http://127.0.0.1:9/api/transactional-mails/send",
        client::response()
            .status(422)
            .json(json!({"message": "Invalid recipient"})),
    );
    app.command("mailcoach-mailer:send-test --to reader@example.test")
        .await
        .assert_failed()
        .assert_error_output_contains("Invalid recipient")
        .assert_error_output_missing("A test mail has been sent");
    http.assert_sent_count(1);
}

#[laravel::test]
async fn env_timeout_and_missing_credentials_fail_before_http_submission() {
    for (vars, expected) in [
        (
            vec![
                ("MAILCOACH_DOMAIN", "example.test"),
                ("MAILCOACH_TOKEN", ""),
                ("MAILCOACH_API_TOKEN", "sdk-only-token"),
                ("MAILCOACH_API_ENDPOINT", "http://127.0.0.1:9/sdk-api"),
                ("MAILCOACH_API_BASE_URL", ""),
                ("MAILCOACH_TIMEOUT", "10"),
            ],
            "nonempty API token",
        ),
        (
            vec![
                ("MAILCOACH_TOKEN", "local-token"),
                ("MAILCOACH_DOMAIN", ""),
                ("MAILCOACH_API_ENDPOINT", "http://127.0.0.1:9/sdk-api"),
                ("MAILCOACH_API_BASE_URL", ""),
                ("MAILCOACH_TIMEOUT", "10"),
            ],
            "needs a domain",
        ),
        (
            vec![
                ("MAILCOACH_TOKEN", "local-token"),
                ("MAILCOACH_DOMAIN", "example.test"),
                ("MAILCOACH_TIMEOUT", "0"),
            ],
            "greater than zero",
        ),
    ] {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs(vars)
            .with_providers(|providers| {
                providers.add(service_provider());
            })
            .with_config(|config, _| {
                let settings = config.section::<Mailcoach>().clone();
                config.mail.add_mailer("mailcoach", settings);
            })
            .create();
        app.scope(async || {
            let http = client::fake().prevent_stray_requests();
            let error = mail::mailer("mailcoach")
                .to("reader@example.test")
                .send(Message::new().text("Never submitted"))
                .await
                .unwrap_err();
            assert!(error.to_string().contains(expected), "{error}");
            assert!(
                error
                    .downcast_ref::<spatie_mailcoach_mailer::ConfigError>()
                    .is_some()
            );
            http.assert_nothing_sent();
        })
        .await;
    }
}

#[laravel::test(app = notifications_application)]
async fn native_notification_sends_saved_mail_without_a_placeholder_subject_or_body() {
    let http = client::fake().prevent_stray_requests().with(
        "http://127.0.0.1:9/api/transactional-mails/send",
        client::response().status(204),
    );
    notification::to(&Reader).send(Approval).await.unwrap();
    http.assert_sent_count(1).assert_sent(|request| {
        let body: Value = request.json().unwrap();
        body["to"] == "reader@example.test"
            && body["subject"] == ""
            && body["mail_name"] == "approved"
            && body["replacements"]["post_id"] == 84
            && body["html"].is_null()
            && body["text"].is_null()
    });
}
