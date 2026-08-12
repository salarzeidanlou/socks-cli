# Security policy

## Supported versions

Security fixes are provided for the latest published release and the `main` branch.

## Report a vulnerability

Please do not open a public issue for a suspected vulnerability. Use GitHub's [private vulnerability reporting](https://github.com/salarzeidanlou/socks-cli/security/advisories/new) so details can be investigated before disclosure.

Include the affected version, operating system, Dante/PAM setup, reproduction steps, impact, and any suggested mitigation. Do not include real passwords, tokens, server addresses, or other secrets.

You should receive an initial acknowledgement within seven days. Timelines for validation, remediation, and coordinated disclosure depend on severity and complexity.

## Operational scope

`socks-cli` runs with root privileges, manages marked system accounts, and invokes `systemctl`, `journalctl`, `useradd`, `userdel`, and `chpasswd`. Review changes to these boundaries with particular care.
