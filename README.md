# Send transactional email using Mailcoach

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-mailcoach-mailer-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-mailcoach-mailer-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/laravel-mailcoach-mailer-rust/blob/main/LICENSE.md)

This package adds a Mailcoach HTTP transport to `laravel-rust =0.1.0`. It is not published to crates.io.

## Support us

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99 or newer. Use a path dependency from a neighboring application:

```toml
[dependencies]
spatie-laravel-mailcoach-mailer = { path = "../laravel-mailcoach-mailer-rust" }
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false }
```

## Usage

1. Register the provider and choose a named mailer.

```rust
use laravel::Application;
use spatie_mailcoach_mailer::{Mailcoach, service_provider};

let app = Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        let settings = config.section::<Mailcoach>().clone();
        config.mail.add_mailer("mailcoach", settings);
        // Choose this default only if Mailcoach should send the application's mail.
        config.mail.default = "mailcoach".into();
    })
    .create();
```

- Set `MAILCOACH_DOMAIN` and `MAILCOACH_TOKEN` for the transactional mailer.
- Optionally set `MAILCOACH_API_BASE_URL` and `MAILCOACH_TIMEOUT` (seconds, default 10).
- The provider never reads the SDK's `MAILCOACH_API_TOKEN` or `MAILCOACH_API_ENDPOINT`.
- Application configuration runs after provider defaults. Use `config.set(Mailcoach::new(domain, token))` to replace them, or pass independent settings to each named mailer.
- Installing the provider alone does not choose a default or create a named mailer.

2. Send through the framework's ordinary mail API inside a request or application scope. This example uses the mail fake locally.

```rust
use laravel::mail::{self, Message};
# tokio::runtime::Runtime::new().unwrap().block_on(async {
# let app = laravel::Application::configure()
#     .for_testing(env!("CARGO_MANIFEST_DIR"))
#     .replace_env(laravel::config::Env::default()).create();
# app.scope(async || {
let sent = mail::fake();
mail::to(("reader@example.test", "Reader"))
    .send(Message::new()
        .subject("Your link was approved")
        .html("<p>Thanks for sharing your link.</p>")
        .text("Thanks for sharing your link."))
    .await?;
sent.assert_sent_times::<Message>(1);
# Ok::<(), laravel::Error>(())
# }).await.unwrap();
# });
```

The transport sends `POST /api/transactional-mails/send` with bearer authentication. It supports sender, To/Cc/Bcc/reply-to addresses, HTML and text, native attachments and inline images, saved transactional mail names, replacements, sending-mailer selection, and Mailcoach's fake flag. It does not depend on the Mailcoach SDK.

Only HTTP 200 and 204 count as acceptance. API failures retain status and response body through `DeliveryError::Api`, with the framework HTTP error as their source. Connection failures and timeouts remain distinguishable. A successful response need not contain JSON or a provider message ID, so `SentMessage::id()` is `None`.

Custom message headers and tags are rejected rather than silently discarded. The endpoint has no corresponding payload fields. Use `Options` for supported Mailcoach metadata; generic tracking headers are not implemented. The transport does not retry requests itself or promise idempotent delivery after an ambiguous timeout.

See the [usage guide](https://github.com/spatie/laravel-mailcoach-mailer-rust/blob/main/docs/usage.md).

## Send a test email

The provider registers `mailcoach-mailer:send-test`. Run it through your application's console with `--mailer mailcoach --to reader@example.test`. The mailer defaults to `mail.default`; `--from` overrides the sender. Without `--to`, the command prompts for a recipient, defaulting to the configured sender. It rejects mailers that don't use the Mailcoach driver and reports delivery errors without claiming success.

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](https://github.com/spatie/laravel-mailcoach-mailer-rust/blob/main/docs/testing.md). The README and Markdown guides are tested by rustdoc, including setup on hidden `# ` lines.

## Changelog

See [CHANGELOG.md](https://github.com/spatie/laravel-mailcoach-mailer-rust/blob/main/CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](https://github.com/spatie/laravel-mailcoach-mailer-rust/blob/main/CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](https://github.com/spatie/laravel-mailcoach-mailer-rust/blob/main/SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [Spatie's Mailcoach mailer](https://github.com/spatie/mailcoach-mailer)
- [All contributors](https://github.com/spatie/laravel-mailcoach-mailer-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/laravel-mailcoach-mailer-rust/blob/main/LICENSE.md).
