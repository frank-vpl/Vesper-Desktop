# Changelog

All notable changes to Vesper VPS Desktop are documented here.

## [0.2.1] - 2026-12-28

### Added

- Toast notifications for copy actions (snippets, public keys and terminal selection), localized in all 8 languages, with a failure toast when copying does not succeed.
- Re-enabling the vault password uses an entry screen asking for the new passphrase and its repeat; disabling asks for the current passphrase.

### Fixed

- Disabling or enabling the vault password no longer strands the app on the unlock screen with an endless “Working…” indicator; the vault stays open during rekeying, errors recover in place, and data is preserved.
- Metrics loads on servers where the terminal and SFTP already connect: the probe script is line-ending-normalized and run through `sh -c` exactly like Android, and failures now show the exact channel/exec/exit detail with retry, keeping the last good sample.

## [0.2.0] - 2026-12-28

### Added

- SSH private-key credentials can be loaded from a key file as well as pasted.
- Settings can disable the vault entry password (enabled by default); the vault then opens with a device key stored beside it, and re-enabling asks for a new passphrase.

### Fixed

- The native title bar now follows the light/dark appearance.
- The SFTP current path is a clickable breadcrumb that no longer wraps vertically.
- Metrics loads automatically when opened and shows the parsed dashboard (system summary, CPU/memory/disk gauges, load, processor, resources and network) like Android, keeping the last good sample on refresh errors.
- The “Type a command” panel toggles closed when its button is clicked again.

## [0.1.0] - 2026-12-28

### Added

- First public desktop release for Windows x64, Linux x86_64 and macOS Universal.
- Fleet management with groups, favorites, search, notes and quick connect.
- Multiple SSH terminal sessions with password/private-key authentication and strict host-key verification.
- SFTP browsing, upload/download progress and cancel, rename, copy, move and delete.
- On-demand Linux server metrics and local TCP SSH port forwarding.
- Encrypted local vault, RSA key generation and Android-compatible encrypted backup import/export.
- 43 terminal themes, hide-IP masking and 8 interface languages including Persian/Arabic RTL.
- Release outputs: Windows setup/portable, Linux AppImage/.deb/.rpm/.tar.gz, macOS Universal .dmg/.zip and SHA256SUMS.
