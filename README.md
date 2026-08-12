# socks-cli

[![CI](https://github.com/salarzeidanlou/socks-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/salarzeidanlou/socks-cli/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/salarzeidanlou/socks-cli?display_name=tag)](https://github.com/salarzeidanlou/socks-cli/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A focused terminal UI for operating a [Dante](https://www.inet.no/dante/) SOCKS5 proxy on systemd-based Linux servers. Manage dedicated proxy accounts, control `danted`, inspect `/etc/danted.conf`, and follow service logs without leaving the terminal.

```text
╭──────────────────────╮╭────────────────────────────────────────────────────────╮
│ ◈ DANTE PROXY MANAGER││ [1] Users  [2] Status  [3] Config  [4] Logs            │
╰──────────────────────╯╰────────────────────────────────────────────────────────╯
╭─ Users  2 users ───────────────────────────────────────────────────────────────╮
│  #      Username             UID        Shell         Status                  │
│ ▶ 1    alice                1001       nologin       ● active                 │
│   2    bob                  1002       nologin       ● locked                 │
╰────────────────────────────────────────────────────────────────────────────────╯
```

## Why socks-cli?

- Safer account management: only accounts created with the `Dante SOCKS5 proxy user` marker are listed or modified. Normal Linux login accounts stay out of scope.
- Fast service operations: view status and start, stop, or restart `danted` from one screen.
- Built-in diagnostics: browse the active Dante configuration and recent `journalctl` entries.
- Small deployment footprint: use a checksummed release binary or build the Rust project from source.
- Keyboard-first interface: no web panel, database, or background daemon.

> [!IMPORTANT]
> `socks-cli` changes Linux system accounts and controls a system service. Run it only on a server you administer, review the source before installation, and keep SSH access open while testing account or PAM changes.

## Requirements

- A systemd-based Linux distribution
- Dante installed as the `danted` service
- A working `/etc/danted.conf`
- Root privileges for account and service management
- `curl` and `sha256sum` for binary installation, or Rust 1.88+ for source builds

Ubuntu and Debian provide Dante as `dante-server`:

```bash
sudo apt-get update
sudo apt-get install -y dante-server
```

## Install

Download and inspect the installer before running it:

```bash
curl -fsSLo /tmp/socks-cli-install.sh \
  https://raw.githubusercontent.com/salarzeidanlou/socks-cli/main/install.sh
less /tmp/socks-cli-install.sh
sudo bash /tmp/socks-cli-install.sh
```

The installer verifies the SHA-256 checksum of the latest `x86_64` or `aarch64` release binary. If no matching release is available, it builds from source. The final binary is installed at `/usr/local/bin/socks-cli`.

Run the application:

```bash
sudo socks-cli
```

You can check the installed version without root:

```bash
socks-cli --version
```

### Build manually

```bash
git clone https://github.com/salarzeidanlou/socks-cli.git
cd socks-cli
cargo build --release --locked
sudo install -m 0755 target/release/socks-cli /usr/local/bin/socks-cli
```

## Keyboard controls

| Context | Key | Action |
| --- | --- | --- |
| Global | `Tab` / `Shift+Tab` | Switch tabs |
| Global | `1`–`4` | Open a specific tab |
| Global | `r` | Refresh the current tab |
| Global | `q` / `Ctrl+C` | Quit |
| Users | `↑` / `↓` or `k` / `j` | Select an account |
| Users | `a` | Add a proxy account |
| Users | `d` / `Delete` | Delete the selected proxy account |
| Users | `p` | Change the selected account password |
| Status | `s` / `S` / `R` | Start / stop / restart `danted` |
| Config | `↑` / `↓`, `PgUp` / `PgDn` | Scroll configuration |
| Logs | `↑` / `↓`, `PgUp` / `PgDn` | Scroll logs |
| Logs | `G` | Jump to the bottom and resume following |

## Account safety model

Dante can authenticate against regular Linux users through PAM. `socks-cli` creates proxy-only accounts with:

- no home directory;
- `/usr/sbin/nologin` as the shell;
- `Dante SOCKS5 proxy user` as the account comment;
- a password supplied to `chpasswd` over standard input.

The comment is the ownership marker. The UI lists only marked accounts, and delete/password operations verify the marker again immediately before changing an account. Accounts created by earlier versions of this project already use the same marker.

This marker limits accidental administration mistakes; it is not an authorization boundary. Root can change any local account, and Dante/PAM policy remains responsible for deciding who may authenticate to the proxy.

## Minimal Dante configuration

The following example enables username/password authentication. Replace `eth0` with the server's outbound interface and restrict the client network to your trusted address range whenever possible.

```text
logoutput: syslog
user.privileged: root
user.unprivileged: nobody

internal: 0.0.0.0 port = 1080
external: eth0

clientmethod: none
socksmethod: username

client pass {
    from: 203.0.113.0/24 to: 0.0.0.0/0
    log: connect disconnect error
}

socks pass {
    from: 0.0.0.0/0 to: 0.0.0.0/0
    socksmethod: username
    log: connect disconnect error
}
```

Validate and start Dante using your distribution's tools, then run:

```bash
sudo systemctl enable --now danted
sudo systemctl status danted
```

Test from an allowed client:

```bash
curl --proxy socks5h://username:password@SERVER_IP:1080 https://ifconfig.me
```

Do not expose an unrestricted proxy to the public internet. Use host/network firewall rules, strong unique passwords, log monitoring, and a narrow `client pass` rule.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
```

The project layout is intentionally small:

```text
src/
├── main.rs      # terminal lifecycle, event loop, key handling
├── app.rs       # application state
├── ui.rs        # Ratatui rendering
├── users.rs     # managed system-account operations
├── service.rs   # systemctl integration
├── config.rs    # Dante configuration reader
└── logs.rs      # journalctl integration
```

See [CONTRIBUTING.md](CONTRIBUTING.md) before submitting a change. Security issues should follow [SECURITY.md](SECURITY.md), not a public issue.

## License

Released under the [MIT License](LICENSE).
