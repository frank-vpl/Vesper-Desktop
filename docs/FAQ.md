# FAQ

## Which build should I download?

Windows x64 for 64-bit Windows, Linux x86_64 for 64-bit Linux, and macOS Universal for both Apple Silicon and Intel Macs.

## Why does my operating system warn on first launch?

Windows builds are unsigned and macOS builds are ad-hoc signed. Verify `SHA256SUMS.txt`, then use your OS confirmation flow if you trust the download.

## Can I import my Android Vesper data?

Yes. Settings can import an encrypted Android Vesper backup. Import replaces the desktop vault and resets host trust.

## Does Vesper sync to a cloud?

No. There is no account, analytics or cloud service. Backups are files you control.

## Why did a changed host key block connection?

That is intentional protection against server replacement or interception. Verify the new fingerprint independently before forgetting the old known-host entry.

Linux users can choose AppImage, .deb, .rpm or .tar.gz, all labeled x86_64. Windows users can choose setup or portable ZIP. macOS users can choose Universal .dmg or .zip.
