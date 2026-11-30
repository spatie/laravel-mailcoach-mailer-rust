---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer and `laravel-rust =0.1.0`. Use a local path dependency:

```toml
[dependencies]
spatie-mailcoach-mailer = { path = "../laravel-mailcoach-mailer-rust" }
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false }
```

Register `spatie_mailcoach_mailer::register(app.mail())` in the application builder's `with_services` callback. Add a named mailer with `config.mail.add_mailer("mailcoach", Mailcoach::new(domain, token))`. Registration does not choose a default mailer; set `config.mail.default` separately when needed.

`domain` is a hostname without a scheme or path. It uses HTTPS. To route through a trusted internal proxy or a local fake, call `.api_base_url("http://mailcoach-service:8080/prefix/")`. The request appends `/api/transactional-mails/send`, preserving the prefix. An empty override falls back to the domain. The override must be an absolute HTTP(S) URL without user credentials, query or fragment.

The token must not be empty. Configuration errors occur on the named mailer's first send, or immediately when constructing `MailcoachTransport::new(settings)` explicitly. Tokens are redacted in Debug output. API response bodies may contain personal data; treat delivery errors accordingly.

The request timeout defaults to ten seconds and can be changed with `.timeout(Duration::from_secs(30))`. Zero is rejected. No SDK, database, worker or external service is needed for the local transport tests.
