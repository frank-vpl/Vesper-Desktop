# Security

Please report vulnerabilities privately to h3dev.pira@gmail.com or Telegram [@h3dev](https://t.me/h3dev). Do not publish credentials, private keys, server addresses or exploit details in a public issue.

Supported version: the latest release.

Vesper stores credentials in a local encrypted vault. The vault passphrase cannot be recovered. Disabling the vault password in Settings trades that protection for convenience: a device key beside the vault then opens it for anyone using your device account. Verify SSH host fingerprints independently on first connection; a changed host key is blocked by design.
