## Summary

Describe what changed and why.

## Validation

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `cargo test --locked`
- [ ] `bash -n install.sh` (when installer behavior changes)

## Safety

- [ ] I considered effects on Linux accounts, PAM, systemd, root privileges, installation, and network exposure.
- [ ] I added or updated tests and documentation where appropriate.
