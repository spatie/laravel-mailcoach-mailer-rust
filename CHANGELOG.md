# Changelog

All notable changes to `spatie-laravel-mailcoach-mailer` will be documented in this file.

## 0.1.4 - Unreleased

- Require Package Tools >=0.1.10, <1.0 and Laravel Rust >=0.3.0, <1.0. Laravel Rust 0.1 and 0.2 are no longer supported.
- Use `Package<Mailcoach>` internally so nested package providers have distinct identities. The public `impl ServiceProvider` return type is unchanged.
- Test Laravel Rust 0.3, 0.4 and latest without older Package Tools pins.

## 0.1.3 - 2026-12-07

- Update base64 to 0.23 and require serde_json 1.0.157 or newer to address RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.1.2 - Unreleased

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## 0.1.1 - 2026-12-01

- Preserve native testing mode, generated encryption keys and in-memory defaults when setting fixture environment variables.
- Verify application overrides of the package's test-mail command and document lazy drivers, callback precedence and application-owned customization in the README and v1 guides. Production APIs and behavior are unchanged.

## 0.1.0

- Add fluent saved-mail options with replacement, sending-mailer and fake setters.
- Return typed test-command configuration errors and reject invalid token header characters before delivery.
- Enforce pedantic Clippy and document local mail fakes with executable examples.
- Read transactional mail credentials from `MAILCOACH_TOKEN`, never from the SDK's `MAILCOACH_API_TOKEN`.
- Rename the Cargo package to `spatie-laravel-mailcoach-mailer`, retaining the `spatie_mailcoach_mailer` library name.
- Add a package-tools service provider, typed environment defaults and the native test-mail command.
- Test saved-mail notifications, application config overrides and custom mailable queue placement with framework fakes.
- Separate configuration, metadata, errors, delivery and provider registration into topic modules.
- Add the Mailcoach transactional transport, native framework driver registration and typed message options.
- Cover HTTP delivery and errors with loopback servers, plus sync-queue dispatch and attachment limits.
