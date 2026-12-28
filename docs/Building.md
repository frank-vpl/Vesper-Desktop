# Building

Requirements: Rust stable.

## Linux

Install GTK 3, WebKitGTK 4.1, OpenSSL, libxdo, Ayatana AppIndicator and D-Bus development packages, then:

```bash
cargo test --locked
cargo build --release --locked
```

## Windows

Use MSVC and WebView2. Build with Cargo, then create the installer with NSIS:

```powershell
cargo test --locked
cargo build --release --locked
makensis packaging/windows/setup.nsi
```

## macOS

Install Xcode command-line tools, then:

```bash
bash packaging/macos/package.sh
```

The script builds x86_64 and ARM64, combines them with `lipo`, ad-hoc signs the app and creates a DMG.

Release packaging produces Windows setup/portable, Linux x86_64 AppImage/.deb/.rpm/.tar.gz, macOS Universal .dmg/.zip and `SHA256SUMS.txt` — 9 assets, without a source ZIP.
