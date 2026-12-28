# Getting started

1. Download the build for Windows x64, Linux x86_64 or macOS Universal from GitHub Releases and verify `SHA256SUMS.txt`.
2. Create a local vault with a passphrase of at least 12 characters. It cannot be recovered.
3. Add a password or private-key credential (paste the key or choose a key file), or generate an RSA key in Toolkit. The vault entry password can be disabled later in Settings → Security.
4. Add a host in Fleet or use quick connect with an SSH command/endpoint.
5. On first connection, independently verify the SHA-256 host fingerprint before accepting it.
6. Use session panels for SFTP, Metrics and local TCP tunnels. Disable command autocomplete in Settings if you do not want shell history read for suggestions.

You can import an encrypted backup created by Vesper VPS for Android from Settings. Import replaces the vault and resets host trust, so verify fingerprints again afterwards.
