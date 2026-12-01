# Send transactional email using Mailcoach

Send your application's mail through Mailcoach's transactional email API. Use the ordinary mail API with attachments, saved mail templates and replacements.

```rust
use laravel::Application;
use spatie_mailcoach_mailer::{Mailcoach, service_provider};

let app = Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        let settings = config.section::<Mailcoach>().clone();
        config.mail.add_mailer("mailcoach", settings);
        config.mail.default = "mailcoach".into();
    })
    .create();
```

Set `MAILCOACH_DOMAIN` and `MAILCOACH_TOKEN` for your Mailcoach installation before sending mail.

Register the provider in your application's `src/app.rs`; adding the Cargo dependency alone does not register the driver or test-mail command. Package config runs before application config. Driver construction stays lazy until the named mailer's first send, so boot needs no Mailcoach credentials. Application `with_services` driver registrations and `with_commands` commands take precedence over package defaults.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-mailcoach-mailer-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-mailcoach-mailer-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-mailcoach-mailer-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-mailcoach-mailer
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All Contributors](https://github.com/spatie/laravel-mailcoach-mailer-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
