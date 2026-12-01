---
title: Testing
weight: 5
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
```

The package and package-tools are available on crates.io. Run `cargo package --locked` to verify a local archive without publishing it.

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands. In POSIX shells, prefix each command with `RUSTDOCFLAGS='-D warnings'`. In PowerShell, first run `$env:RUSTDOCFLAGS = '-D warnings'`.

README.md and all Markdown pages in docs/ participate in rustdoc tests. Setup lines prefixed with `# ` compile and execute but are hidden in rendered rustdoc. Assertions check the examples' results.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo +1.99.0 test --locked --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

CI runs stable checks on Linux, macOS and Windows, and the MSRV and audit checks on Linux. An audit requires access to the RustSec advisory database.

The integration tests boot the real framework and send to an ephemeral loopback TCP server. They assert the HTTP method, path prefix, authentication, JSON body, recipient separation, attachments and supported metadata. Error tests cover acceptance, rejection, rate limits, outages, connection failures and timeouts. Queue coverage uses the sync connection, not a durable worker. No test requires Mailcoach credentials or sends real mail.

Tests use `#[laravel::test]`, native HTTP fakes with stray requests forbidden, `mail::fake()` and console test requests. They cover provider environment defaults, application overrides, test-mail command prompts and failures, saved-mail notifications, and custom mailables retaining queue connection and queue choices.

Build a fresh application for every test with `Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))`. Add fixture values using `with_env` or `with_envs`; calling `replace_env` afterward would discard testing mode, the generated encryption key and in-memory fallbacks. Application command overrides are tested with a same-name host command registered before the provider in the builder chain.
