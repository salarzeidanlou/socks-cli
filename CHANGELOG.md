# Changelog

All notable changes to this project will be documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and releases use [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-08-12

### Added

- Public repository documentation, contribution guidance, security policy, and GitHub templates.
- Automated formatting, linting, tests, dependency updates, and tagged Linux release builds.
- `--help` and `--version` command-line options.
- Tests for managed-account parsing and input validation.

### Changed

- Account listing and mutations are restricted to users carrying the socks-cli ownership marker.
- Terminal initialization and restoration use Ratatui's current lifecycle API.
- Installer downloads are verified with release-provided SHA-256 checksums.

### Fixed

- New accounts are rolled back if password setup fails.
- `journalctl`, `useradd`, and `userdel` failures now include captured command errors.

[Unreleased]: https://github.com/salarzeidanlou/socks-cli/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/salarzeidanlou/socks-cli/releases/tag/v0.1.0
