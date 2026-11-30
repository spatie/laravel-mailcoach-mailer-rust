---
title: Usage
weight: 4
---

## Build messages

Use `laravel::mail::Message` or implement the framework's `Mailable` trait. Sender defaults come from `config.mail.from`; `Message::from` overrides them. The framework validates addresses and renders views before passing an immutable `Email` to the transport.

```rust
use laravel::mail::{Attachment, Message};

let message = Message::new()
    .subject("Your link was approved")
    .reply_to(("editor@example.test", "Editor"))
    .html("<p>Your link is live.</p>")
    .text("Your link is live.")
    .attach(Attachment::from_bytes(b"Link #42".to_vec(), "link.txt")
        .content_type("text/plain"));
```

Pass it to `mail::to(recipient).send(message).await?` inside an application context. `mail::mailer("name")` selects a configured named mailer. To, Cc, Bcc and reply-to lists retain their display names. Bcc recipients go into the API's Bcc field, not its To field.

## Saved transactional mail and metadata

Attach one typed `Options` value with `Message::with`. Replacements accept arbitrary JSON values. The framework serializes these options with queued messages.

```rust
use std::collections::BTreeMap;
use laravel::mail::Message;
use serde_json::json;
use spatie_mailcoach_mailer::Options;

let message = Message::new().with(Options {
    mail_name: Some("link-approved".into()),
    replacements: BTreeMap::from([
        ("first_name".into(), json!("Freek")),
        ("link".into(), json!({"id": 42, "title": "A Rust article"})),
    ]),
    mailer: Some("transactional".into()),
    ..Options::default()
});
```

The saved mail supplies its own content when no HTML or text is set. Generic message headers and tags are unsupported and return `DeliveryError::UnsupportedMetadata`. This includes custom tracking headers. `Options::mailer` chooses the Mailcoach-side sending mailer; it does not select the framework's named mailer.

Set `fake: true` to ask Mailcoach to record a fake send. That still makes an HTTP request to the configured Mailcoach server. Local package tests instead use loopback HTTP servers and never contact a real mail provider.

## Attachments

Use native `Attachment` constructors for bytes, paths, storage, or URLs. The framework reads local and storage files before delivery; this transport downloads URL attachments and base64-encodes their bytes. Files retain their names and content types. Use `Message::embed("logo", attachment)` with `cid:logo` in HTML for inline images. The combined attachment limit is 25 MiB, including URL downloads. Failures reading or downloading files propagate before submitting the email.

## Queuing and failures

`mail::to(recipient).queue(message).await?` uses the framework's configured queue connection. Register this package in worker applications too. The local tests exercise queue dispatch, encrypted message serialization and delivery on the framework's sync connection. They do not prove database/Redis persistence, worker restart, managed queue support or retries on a production worker.

Mailcoach acceptance is HTTP 200 or 204. Other statuses return `DeliveryError::Api` with the full body and a framework HTTP error source. The framework treats 4xx responses other than 408, 409 and 429 as permanent rejection. Other API failures and connection problems remain retryable according to its queue policy. Configuration and unsupported-metadata failures have no HTTP status and use that policy too. Correct those errors before queuing.

There are no transport-level retries or idempotency guarantees. A timeout may mean the server accepted an email but did not answer; retrying can duplicate delivery. A returned `SentMessage` has no provider ID because the endpoint does not require one. Acceptance does not prove inbox delivery.
