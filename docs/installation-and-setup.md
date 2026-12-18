---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer and `laravel-rust >=0.3.0, <1.0`. Install version 0.1.4 from crates.io:

```toml
[dependencies]
spatie-laravel-mailcoach-mailer = "0.1.4"
laravel = { package = "laravel-rust", version = ">=0.3.0, <1.0", default-features = false }
```

Register the native service provider, then configure a named mailer. Registration does not choose a default mailer; set `config.mail.default` separately when needed.

Put this registration in the consuming application's `src/app.rs`. Adding the Cargo dependency alone does not register it. All provider config callbacks run before application config; registrations run before application callbacks regardless of their position in the builder chain.

```rust
use laravel::Application;
use spatie_mailcoach_mailer::{Mailcoach, service_provider};

let app = Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        let settings = config.section::<Mailcoach>().clone();
        config.mail.add_mailer("mailcoach", settings);
    })
    .create();
# assert_eq!(app.config().mail.default, "log");
```

The provider requires `spatie-laravel-package-tools >=0.1.10, <1.0` from crates.io. Laravel Rust 0.1 and 0.2 are no longer supported. No GitHub token is required to install either crate.

Environment defaults are read through the framework's `Env`:

- `MAILCOACH_DOMAIN`: installation hostname.
- `MAILCOACH_TOKEN`: transactional mail bearer token.
- `MAILCOACH_API_BASE_URL`: optional HTTP(S) override.
- `MAILCOACH_TIMEOUT`: request timeout in seconds, default 10.

`MAILCOACH_API_TOKEN` and `MAILCOACH_API_ENDPOINT` belong to the Mailcoach SDK and are never read by this mailer. A missing `MAILCOACH_TOKEN` fails delivery configuration even when an SDK token is present. Keep the mailer's credentials separate from SDK credentials when using both packages in one application.

The provider stores these in the typed `Mailcoach` config section. Application config can replace it with `config.set(Mailcoach::new(domain, token))` before adding a named mailer. Alternatively, pass settings directly to `config.mail.add_mailer` for independent credentials and endpoints. `Mailcoach::from_env(env)` is available when configuring a mailer without the provider. Low-level `register(app.mail())` still registers just the driver, not config defaults or the command.

The driver factory runs only on the named mailer's first send; boot does not construct a transport or contact Mailcoach. Applications can replace the `mailcoach` driver with `services.mail().extend("mailcoach", factory)` inside `with_services`. A same-name command registered through `with_commands` replaces `mailcoach-mailer:send-test`. Custom mailables, notification recipients and queue placement remain application-owned; there are no package model or job classes to replace.

`domain` is a hostname without a scheme or path. It uses HTTPS. To route through a trusted internal proxy or a local fake, call `.api_base_url("http://mailcoach-service:8080/prefix/")`. The request appends `/api/transactional-mails/send`, preserving the prefix. An empty override falls back to the domain. The override must be an absolute HTTP(S) URL without user credentials, query or fragment.

- Tokens must be nonempty and contain only valid HTTP header characters.
- Configuration errors occur on the named mailer's first send, or immediately when constructing `MailcoachTransport::new(settings)` explicitly. Match `ConfigError` variants instead of parsing error text.
- Debug output redacts tokens. API response bodies may contain personal data; treat delivery errors accordingly.

The request timeout defaults to ten seconds and can be changed with `.timeout(Duration::from_secs(30))`. Zero is rejected. No SDK, database, worker or external service is needed for the local transport tests.
