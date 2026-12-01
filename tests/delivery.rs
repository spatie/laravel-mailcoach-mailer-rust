//! Delivery through the real framework against a loopback-only Mailcoach server.

use std::{collections::BTreeMap, time::Duration};

use laravel::{
    Application,
    http::client,
    mail::{self, Attachment, Message},
};
use serde_json::{Value, json};
use spatie_mailcoach_mailer::{
    ConfigError, DeliveryError, Mailcoach, MailcoachTransport, Options, service_provider,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

async fn server(status: u16, body: &'static str) -> (String, JoinHandle<(String, Value)>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/mailcoach/", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut bytes = Vec::new();
        let (head, body_start, length) = loop {
            let mut buffer = [0; 4096];
            let count = socket.read(&mut buffer).await.unwrap();
            assert_ne!(count, 0, "client closed the request before its headers");
            bytes.extend_from_slice(&buffer[..count]);
            if let Some(end) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
                let head = String::from_utf8(bytes[..end].to_vec()).unwrap();
                let length: usize = head
                    .lines()
                    .find_map(|line| {
                        let (key, value) = line.split_once(':')?;
                        key.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse().unwrap())
                    })
                    .unwrap();
                break (head, end + 4, length);
            }
        };
        while bytes.len() < body_start + length {
            let mut buffer = [0; 4096];
            let count = socket.read(&mut buffer).await.unwrap();
            assert_ne!(count, 0, "client closed the request before its body");
            bytes.extend_from_slice(&buffer[..count]);
        }
        let payload = serde_json::from_slice(&bytes[body_start..body_start + length]).unwrap();
        let location = if status == 302 {
            "Location: http://127.0.0.1:1/must-not-follow\r\n"
        } else {
            ""
        };
        socket.write_all(format!(
            "HTTP/1.1 {status} Test\r\n{location}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()
        ).as_bytes()).await.unwrap();
        (head, payload)
    });
    (base, task)
}

fn app(settings: Mailcoach) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(move |config, _| {
            config.mail.default = "mailcoach".into();
            config.mail.from = ("sender@example.test", "Blog Sender").into();
            config.mail.add_mailer("mailcoach", settings);
        })
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create()
}

async fn captured(task: JoinHandle<(String, Value)>) -> (String, Value) {
    tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn framework_send_delivers_the_exact_transactional_http_payload() {
    let (base, request) = server(204, "").await;
    let app = app(Mailcoach::new("unused.example.test", "local-test-token").api_base_url(base));
    let message = Message::new()
        .from(("from@example.test", "Freek, Blog"))
        .cc("editor@example.test")
        .bcc(["audit@example.test", "archive@example.test"])
        .reply_to(("reply@example.test", "Replies"))
        .subject("Link approved – café")
        .html("<p>Approved</p><img src=\"cid:logo\">")
        .text("Approved, plain text")
        .attach(
            Attachment::from_bytes(vec![0, 1, 255, 128], "proof.bin")
                .content_type("application/octet-stream"),
        )
        .embed(
            "logo",
            Attachment::from_bytes(b"PNG".to_vec(), "logo.png").content_type("image/png"),
        )
        .with(
            Options::new("link-approved")
                .replacement("post", "replaced")
                .replacement("post", json!({"id": 42, "labels": ["Rust", "Mail"]}))
                .mailer("transactional")
                .fake(true),
        );
    let sent = app
        .scope(async || {
            mail::mailer("mailcoach")
                .to([
                    ("reader@example.test", "Reader"),
                    ("other@example.test", "Other"),
                ])
                .send(message)
                .await
                .unwrap()
        })
        .await;
    assert_eq!(sent.id(), None);
    let (head, payload) = captured(request).await;
    assert!(
        head.starts_with("POST /mailcoach/api/transactional-mails/send HTTP/1.1\r\n"),
        "{head}"
    );
    let lower = head.to_ascii_lowercase();
    assert!(
        lower.contains("authorization: bearer local-test-token\r\n"),
        "{head}"
    );
    assert!(lower.contains("accept: application/json"), "{head}");
    assert!(lower.contains("content-type: application/json"), "{head}");
    assert_eq!(
        payload,
        json!({
            "from": "\"Freek, Blog\" <from@example.test>",
            "to": "Reader <reader@example.test>,Other <other@example.test>",
            "cc": "editor@example.test",
            "bcc": "audit@example.test,archive@example.test",
            "reply_to": "Replies <reply@example.test>",
            "subject": "Link approved – café",
            "html": "<p>Approved</p><img src=\"cid:logo\">",
            "text": "Approved, plain text",
            "attachments": [
                {"name": "proof.bin", "content": "AAH/gA==", "content_type": "application/octet-stream"},
                {"name": "logo.png", "content": "UE5H", "content_type": "image/png", "content_id": "cid:logo"}
            ],
            "mail_name": "link-approved",
            "replacements": {"post": {"id": 42, "labels": ["Rust", "Mail"]}},
            "mailer": "transactional",
            "fake": "1"
        })
    );
}

#[laravel::test]
async fn framework_send_uses_default_sender_and_preserves_text_only_mail() {
    let (base, request) = server(200, "not a JSON response").await;
    let app = app(Mailcoach::new("", "local-token").api_base_url(base));
    app.scope(async || {
        mail::to("reader@example.test")
            .send(Message::new().text("Reset your password"))
            .await
            .unwrap();
    })
    .await;
    let (_, payload) = captured(request).await;
    assert_eq!(
        payload,
        json!({
            "from": "Blog Sender <sender@example.test>", "to": "reader@example.test",
            "cc": "", "bcc": "", "reply_to": "", "subject": "",
            "text": "Reset your password", "html": null, "attachments": []
        })
    );
}

#[laravel::test]
async fn framework_queue_on_sync_connection_delivers_serialized_options() {
    let (base, request) = server(204, "").await;
    let app = app(Mailcoach::new("", "queue-token").api_base_url(base));
    app.scope(async || {
        mail::to("reader@example.test")
            .queue(Message::new().html("<p>Queued approval</p>").with(Options {
                replacements: BTreeMap::from([("name".into(), json!("Freek"))]),
                mail_name: Some("approval".into()),
                ..Options::default()
            }))
            .await
            .unwrap();
    })
    .await;
    let (_, payload) = captured(request).await;
    assert_eq!(payload["replacements"], json!({"name": "Freek"}));
    assert_eq!(payload["mail_name"], "approval");
    assert_eq!(payload["html"], "<p>Queued approval</p>");
    assert_eq!(payload["text"], Value::Null);
    assert!(payload.get("fake").is_none());
}

#[laravel::test]
async fn named_mailers_keep_separate_credentials_and_send_a_native_mailable() {
    struct LinkApproved {
        title: String,
    }
    impl mail::Mailable for LinkApproved {
        fn build(&self) -> laravel::Result<Message> {
            Ok(Message::new()
                .subject(format!("Approved: {}", self.title))
                .text("Your link is live."))
        }
    }
    let (first, first_request) = server(204, "").await;
    let (second, second_request) = server(204, "").await;
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(move |config, _| {
            config.mail.add_mailer(
                "first",
                Mailcoach::new("", "first-token").api_base_url(first.clone()),
            );
            config.mail.add_mailer(
                "second",
                Mailcoach::new("", "second-token").api_base_url(second),
            );
        })
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();
    assert_eq!(app.config().mail.default, "log");
    app.scope(async || {
        for name in ["second", "first"] {
            mail::mailer(name)
                .to("reader@example.test")
                .send(LinkApproved { title: name.into() })
                .await
                .unwrap();
        }
    })
    .await;
    let (first, first_body) = captured(first_request).await;
    let (second, second_body) = captured(second_request).await;
    assert!(first.contains("Bearer first-token"));
    assert!(!first.contains("second-token"));
    assert!(second.contains("Bearer second-token"));
    assert_eq!(first_body["subject"], "Approved: first");
    assert_eq!(second_body["subject"], "Approved: second");
}

#[laravel::test]
async fn base_url_options_preserve_saved_mail_and_replacements() {
    // Dataset from the PHP transport tests; actual HTTP is exercised above.
    for (override_url, expected) in [
        (
            None,
            "https://domain.mailcoach.test/api/transactional-mails/send",
        ),
        (
            Some(""),
            "https://domain.mailcoach.test/api/transactional-mails/send",
        ),
        (
            Some("http://127.0.0.1:8080"),
            "http://127.0.0.1:8080/api/transactional-mails/send",
        ),
        (
            Some("http://127.0.0.1:8080/"),
            "http://127.0.0.1:8080/api/transactional-mails/send",
        ),
        (
            Some("https://internal.example.test:8443/mailcoach/"),
            "https://internal.example.test:8443/mailcoach/api/transactional-mails/send",
        ),
    ] {
        let mut settings = Mailcoach::new("domain.mailcoach.test", "domain-token");
        if let Some(url) = override_url {
            settings = settings.api_base_url(url);
        }
        let app = app(settings);
        app.scope(async || {
            let http = client::fake().prevent_stray_requests().with(expected, client::response().status(204));
            mail::to("reader@example.test")
                .send(Message::new().with(Options {
                    mail_name: Some("saved-approval".into()),
                    replacements: BTreeMap::from([
                        ("first_name".into(), json!("John")),
                        ("last_name".into(), json!("Doe")),
                        ("array".into(), json!(["foo", "bar"])),
                        ("optional".into(), Value::Null),
                    ]),
                    ..Options::default()
                })).await.unwrap();
            http.assert_sent_count(1).assert_sent(|request| {
                let body: Value = request.json().unwrap();
                body["mail_name"] == "saved-approval"
                    && body["html"].is_null() && body["text"].is_null()
                    && body["replacements"] == json!({"first_name": "John", "last_name": "Doe", "array": ["foo", "bar"], "optional": null})
            });
        }).await;
    }
}

#[laravel::test]
async fn framework_reports_missing_local_attachments_before_api_submission() {
    let app = app(Mailcoach::new("", "local-token").api_base_url("http://127.0.0.1:1"));
    app.scope(async || {
        let http = client::fake().prevent_stray_requests();
        let error = mail::to("reader@example.test")
            .send(Message::new().text("Hi").attach(Attachment::from_path(
                "definitely-missing-mailcoach-attachment.bin",
            )))
            .await
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("definitely-missing-mailcoach-attachment.bin"),
            "{error}"
        );
        http.assert_nothing_sent();
    })
    .await;
}

#[laravel::test]
async fn url_attachments_count_toward_the_combined_size_limit() {
    let app = app(Mailcoach::new("mailcoach.test", "local-token"));
    for (first_mib, accepted) in [(12, true), (13, false)] {
        app.scope(async || {
            let http = client::fake()
                .prevent_stray_requests()
                .with(
                    "https://files.test/first",
                    client::response().body(vec![0; first_mib * 1024 * 1024]),
                )
                .with(
                    "https://files.test/second",
                    client::response().body(vec![255; 13 * 1024 * 1024]),
                )
                .with(
                    "https://mailcoach.test/api/transactional-mails/send",
                    client::response().status(204),
                );
            let result = mail::to("reader@example.test")
                .send(
                    Message::new()
                        .text("Files")
                        .attach(Attachment::from_url("https://files.test/first").name("first.bin"))
                        .attach(
                            Attachment::from_url("https://files.test/second").name("second.bin"),
                        ),
                )
                .await;
            if accepted {
                result.unwrap();
                http.assert_sent_count(3);
            } else {
                let error = result.unwrap_err();
                assert!(
                    matches!(
                        error.downcast_ref::<DeliveryError>(),
                        Some(DeliveryError::AttachmentsTooLarge)
                    ),
                    "{error}"
                );
                http.assert_sent_count(2)
                    .assert_not_sent(|request| request.url().contains("mailcoach.test"));
            }
        })
        .await;
    }
}

#[laravel::test]
async fn api_errors_preserve_response_body_status_and_queue_retry_classification() {
    for (status, permanent) in [
        (201, false),
        (202, false),
        (302, false),
        (403, true),
        (422, true),
        (408, false),
        (409, false),
        (429, false),
        (500, false),
    ] {
        let (base, request) = server(
            status,
            r#"{"message":"mailbox rejected","errors":{"to":["invalid"]}}"#,
        )
        .await;
        let app = app(Mailcoach::new("", "error-token").api_base_url(base));
        let error = app
            .scope(async || {
                mail::to("reader@example.test")
                    .send(Message::new().text("Hi"))
                    .await
                    .unwrap_err()
            })
            .await;
        assert!(error.to_string().contains("Mailcoach"), "{error}");
        assert!(error.to_string().contains("mailbox rejected"), "{error}");
        let source = error
            .chain()
            .find_map(|source| source.downcast_ref::<client::Error>())
            .unwrap();
        assert_eq!(source.response().unwrap().status().as_u16(), status);
        assert_eq!(
            client::is_permanent_status(source.response().unwrap().status().as_u16()),
            permanent,
            "HTTP {status}"
        );
        captured(request).await;
    }
}

#[laravel::test]
async fn unsupported_headers_and_tags_fail_instead_of_being_silently_lost() {
    let app = app(Mailcoach::new("", "local-token").api_base_url("http://127.0.0.1:1"));
    for message in [
        Message::new().text("Hi").header("X-Track-Opens", "true"),
        Message::new().text("Hi").tag("category", "blog"),
    ] {
        let error = app
            .scope(async || {
                mail::to("reader@example.test")
                    .send(message)
                    .await
                    .unwrap_err()
            })
            .await;
        assert!(
            error
                .to_string()
                .contains("does not support custom headers or tags"),
            "{error}"
        );
        assert!(error.downcast_ref::<DeliveryError>().is_some());
    }
}

#[laravel::test]
async fn connection_failures_and_timeouts_are_reported_without_retrying_inline() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let app = app(Mailcoach::new("", "local-token")
        .api_base_url(base)
        .timeout(Duration::from_millis(50)));
    let error = app
        .scope(async || {
            mail::to("reader@example.test")
                .send(Message::new().text("Hi"))
                .await
                .unwrap_err()
        })
        .await;
    let source = error
        .chain()
        .find_map(|source| source.downcast_ref::<client::Error>())
        .unwrap();
    assert!(source.is_timeout(), "{error}");
    assert!(source.response().is_none());
    drop(listener);
    let error = app
        .scope(async || {
            mail::to("reader@example.test")
                .send(Message::new().text("Hi"))
                .await
                .unwrap_err()
        })
        .await;
    assert!(
        error.to_string().contains("couldn't reach Mailcoach"),
        "{error}"
    );
}

#[test]
fn configuration_errors_are_typed_and_tokens_are_redacted() {
    assert!(matches!(
        MailcoachTransport::new(Mailcoach::new("mail.example.test", " ")),
        Err(ConfigError::MissingToken)
    ));
    assert!(matches!(
        MailcoachTransport::new(Mailcoach::new("mail.example.test", "bad\r\ntoken")),
        Err(ConfigError::InvalidToken)
    ));
    assert!(matches!(
        MailcoachTransport::new(
            Mailcoach::new("mail.example.test", "secret").timeout(Duration::ZERO)
        ),
        Err(ConfigError::InvalidTimeout)
    ));
    for endpoint in [
        "relative",
        "ftp://example.test",
        "https://user:secret@example.test",
        "https://example.test?token=secret",
        "https://example.test#fragment",
    ] {
        assert!(
            matches!(
                MailcoachTransport::new(Mailcoach::new("", "secret").api_base_url(endpoint)),
                Err(ConfigError::InvalidEndpoint)
            ),
            "{endpoint}"
        );
    }
    for domain in [
        "",
        "https://example.test",
        "example.test/path",
        "user@example.test",
    ] {
        assert!(matches!(
            MailcoachTransport::new(Mailcoach::new(domain, "secret")),
            Err(ConfigError::InvalidEndpoint)
        ));
    }
    let settings = Mailcoach::new("mail.example.test", "never-print-this");
    assert!(!format!("{settings:?}").contains("never-print-this"));
    assert!(
        !format!("{:?}", MailcoachTransport::new(settings).unwrap()).contains("never-print-this")
    );
}
