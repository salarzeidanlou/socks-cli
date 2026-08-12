# Contributing

Thanks for helping improve `socks-cli`.

## Before opening a change

1. Search existing issues and pull requests to avoid duplicate work.
2. Open an issue before a large behavior or interface change.
3. Never test destructive account operations on a machine you cannot rebuild.

## Local setup

Install Rust 1.88 or newer, then run:

```bash
cargo build --locked
cargo test --locked
```

The interactive application requires Linux, systemd, Dante, and root privileges. Unit tests must not modify real users or services.

## Pull requests

Keep changes focused and include tests for new parsing, validation, or state behavior. Before opening a pull request, run:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
bash -n install.sh
```

Explain the user impact and call out any account, PAM, service, installer, or network-security implications.

By contributing, you agree that your contribution is licensed under the project's MIT License.
