# Changelog

All notable changes to `spatie-laravel-mailcoach-mailer` will be documented in this file.

## Unreleased

- Read transactional mail credentials from `MAILCOACH_TOKEN`, never from the SDK's `MAILCOACH_API_TOKEN`.
- Rename the Cargo package to `spatie-laravel-mailcoach-mailer`, retaining the `spatie_mailcoach_mailer` library name.
- Add a package-tools service provider, typed environment defaults and the native test-mail command.
- Test saved-mail notifications, application config overrides and custom mailable queue placement with framework fakes.
- Separate configuration, metadata, errors, delivery and provider registration into topic modules.
- Add the Mailcoach transactional transport, native framework driver registration and typed message options.
- Cover HTTP delivery and errors with loopback servers, plus sync-queue dispatch and attachment limits.
