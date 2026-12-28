<div align="center">

[English](README.md) · [فارسی](README.fa.md) · [中文](README.zh.md) · [Русский](README.ru.md)

<img src="docs/brand/vesper.svg" width="120" alt="Vesper VPS logo" />

# Vesper VPS Desktop

**A native desktop SSH and VPS manager for Windows, Linux and macOS — fleet, terminal, SFTP, tunnels and an encrypted credential vault, with no account and no cloud.**

[![Latest release](https://img.shields.io/github/v/release/frank-vpl/Vesper-Desktop?style=for-the-badge&label=Latest%20release&color=101719)](https://github.com/frank-vpl/Vesper-Desktop/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/frank-vpl/Vesper-Desktop/total?style=for-the-badge&label=Downloads&color=73E2BE)](https://github.com/frank-vpl/Vesper-Desktop/releases)
[![Platforms](https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-Universal-101719?style=for-the-badge)](https://github.com/frank-vpl/Vesper-Desktop/releases/latest)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=for-the-badge)](LICENSE)

[![Stars](https://img.shields.io/github/stars/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/stargazers)
[![Forks](https://img.shields.io/github/forks/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/forks)
[![Issues](https://img.shields.io/github/issues/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/issues)
[![Last commit](https://img.shields.io/github/last-commit/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/commits)

[Download](https://github.com/frank-vpl/Vesper-Desktop/releases/latest) · [Getting started](docs/Getting-Started.md) · [Documentation](docs/README.md) · [Changelog](CHANGELOG.md) · [Discussions](https://github.com/frank-vpl/Vesper-Desktop/discussions)

</div>

---

## Highlights

- **Fleet first** — hosts with search, favorites, groups, notes, operating-system badges and quick SSH endpoint parsing
- **Real SSH sessions** — multiple sessions, password and private-key authentication, strict host-key verification with first-use fingerprint confirmation
- **Terminal + SFTP** — xterm.js terminal with search and snippets, plus SFTP browsing, upload, download, rename, copy, move and delete
- **Encrypted vault** — passphrase-protected credentials, RSA key generation and encrypted backup import/export compatible with Vesper VPS for Android
- Toast confirmation for copy actions such as snippets, public keys and terminal selection
- **No account, no ads, no analytics, no cloud** — your servers and secrets stay on your computer
- **8 languages** — English, Persian and Arabic with RTL, Simplified Chinese, Russian, Turkish, German and French
- **43 terminal themes** — light and dark palettes with live appearance settings and hide-IP masking for host lists

## Screenshots

|  |  |
| --- | --- |
| ![Fleet in dark theme](docs/screenshots/fleet-dark.jpg) | ![SSH terminal in dark theme](docs/screenshots/terminal-dark.jpg) |
| **Fleet — dark** | **Terminal — dark** |
| ![SFTP file manager](docs/screenshots/sftp.jpg) | ![Linux metrics dashboard](docs/screenshots/metrics.jpg) |
| **SFTP file manager** | **Metrics dashboard** |
| ![Fleet in light theme](docs/screenshots/fleet-light.jpg) | ![Full-screen terminal in light theme](docs/screenshots/terminal-light.jpg) |
| **Fleet — light** | **Terminal — light** |

## Features

### Fleet and connection

- Host creation, edit and delete with search, favorites, grouping, recent/name/group sorting and notes
- Quick connect by pasting an SSH command or endpoint
- Multiple SSH sessions with password or SSH key authentication
- First-use SHA-256 host fingerprint confirmation and strict verification afterwards; a changed key is blocked, never silently replaced
- Known-host management and bounded activity history without command logs

### Terminal, files and tunnels

- Full terminal sessions with output search, command-history autocomplete that can be disabled, snippets and 43 themes
- SFTP directory browsing and search, folder creation, multi-file upload and download with progress and cancel
- Rename, copy, move and delete remote files and folders with confirmation for destructive actions
- Linux metrics dashboard that loads when opened: distribution, kernel, architecture, uptime, CPU/memory/disk gauges, load average, processor, resources and network rates
- SFTP with a clickable path breadcrumb
- Local TCP SSH port forwarding added and removed while connected

### Vault, backup and privacy

- Local vault protected by a passphrase of at least 12 characters by default; the entry password can be disabled in Settings, after which a device key stored beside the vault opens it
- Private-key credentials can be pasted or loaded from a key file; reusable passwords and private keys stay encrypted at rest
- RSA key generation with a copyable public key, plus password and private-key credentials
- Passphrase-protected encrypted backup export and restore, including import of an Android Vesper backup
- Hide-IP masking in host lists, optional secure-screen content protection and vault locking
- No account, advertisements, analytics or cloud dependency

### Experience

- Desktop fleet, sessions, toolkit and settings in one focused workspace
- Persian and Arabic RTL interface support; terminal endpoints and output stay LTR
- Windows x64, Linux x86_64 and macOS Universal (Apple Silicon + Intel) builds
- Companion to [Vesper VPS for Android](https://github.com/frank-vpl/Vesper-VPS) with the same identity, themes and backup format

## Download

Get the latest build from [GitHub Releases](https://github.com/frank-vpl/Vesper-Desktop/releases/latest). Windows builds are unsigned and macOS builds are ad-hoc signed, so the operating system may ask for confirmation on first launch.

| Build |  |
| --- | --- |
| **Windows x64 Setup** | Installer with optional desktop shortcut for 64-bit Windows |
| **Windows x64 Portable** | Portable ZIP for 64-bit Windows |
| **Linux x86_64 AppImage** | Portable AppImage for 64-bit Linux |
| **Linux x86_64 .deb** | Debian/Ubuntu package |
| **Linux x86_64 .rpm** | Fedora/RHEL/openSUSE package |
| **Linux x86_64 .tar.gz** | Portable archive; GTK/WebKitGTK runtime libraries are required |
| **macOS Universal .dmg** | Disk image containing Apple Silicon (ARM64) and Intel (x86_64) |
| **macOS Universal .zip** | ZIP containing the Universal app |

> Verify your download against `SHA256SUMS.txt` published with each release before installing.

## Getting started

1. **Download** the build for your platform from the [latest release](https://github.com/frank-vpl/Vesper-Desktop/releases/latest).
2. **Create your vault** with a local passphrase of at least 12 characters and keep it safe — it cannot be recovered. You can later disable the entry password in Settings if you prefer opening straight away.
3. **Add a credential and host**, then independently verify the SHA-256 host fingerprint on first connection before accepting it.

## Project status

Vesper VPS Desktop is under active public development. Test with non-critical servers first and report issues with your operating system, version and architecture. Full terminal compatibility depends on the remote shell and program; advanced TUI behavior should be verified against your workflow.

## Build from source

Requirements: Rust stable. Linux also needs GTK 3, WebKitGTK 4.1, OpenSSL, libxdo, Ayatana AppIndicator and D-Bus development packages. Windows uses MSVC, WebView2 and NSIS for the installer. macOS packaging uses Xcode command-line tools and creates a Universal app.

```bash
cargo test --locked
cargo build --release --locked
```

## Tech stack

- **UI** — Rust · Dioxus Desktop · xterm.js
- **SSH** — libssh2 via ssh2 · SFTP · local port forwarding
- **Storage** — encrypted local vault · passphrase-derived keys · Android-compatible encrypted backups
- **Build** — Cargo · GitHub Actions · NSIS · Universal macOS packaging

## Developer

**Hossein Pira** — Telegram [@h3dev](https://t.me/h3dev) · GitHub [@frank-vpl](https://github.com/frank-vpl) · h3dev.pira@gmail.com

## License

Vesper VPS Desktop is free software licensed under the [GNU General Public License v3.0](LICENSE). Third-party components and their licenses are listed in [licenses/README.md](licenses/README.md).
