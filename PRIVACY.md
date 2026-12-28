# Privacy

Vesper VPS Desktop has no account, advertising, analytics or cloud service. Hosts, credentials, snippets, known-host keys and preferences are stored in a local encrypted vault protected by your passphrase by default. If you disable the vault password in Settings, a random device key is stored beside the vault file and anyone who can use your device account can open Vesper without a passphrase. Network connections are made only to SSH servers you configure and to destinations you explicitly forward through them.

Command autocomplete can read shell history from a connected server to suggest previous commands. Suggestions stay in the running session; disable autocomplete in Settings if you do not want remote history read. Metrics are requested only when you open the Metrics panel and remain in memory.

Encrypted backups contain your vault data and must be protected like passwords. Never share a backup or its passphrase publicly. Report privacy issues privately through the contact in [SECURITY.md](SECURITY.md).
