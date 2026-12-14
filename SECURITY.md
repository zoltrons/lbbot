# Security

## Reporting a vulnerability

Report security issues privately through [GitHub's vulnerability reporting](https://github.com/zoltrons/lbbot/security/advisories/new). Please don't open a public issue for them.

## How tokens are protected

Users connect with their ListenBrainz user token. By default the bot keeps the token encrypted (`TOKEN_V3`) so `,update full` can request official ListenBrainz exports in one command and the user's own commands authenticate with their own ListenBrainz token; users may optionally choose **Delete after import** during `/login` so the token is deleted once the initial export verifies. While stored, the token is always encrypted (it can't be hashed because a hash can't be turned back into the token). For users without a stored token, metadata lookups use the operator's own `LB_TOKEN`.

- The token is entered in an ephemeral Discord modal, so only the user sees it. The text command `,login` doesn't accept a token and points to `/login`, so tokens don't end up in public channels.
- The bot checks the token with ListenBrainz before storing anything and takes the username from ListenBrainz's answer.
- Tokens are encrypted in format `TOKEN_V3` (`version || 32-byte random salt || 24-byte random nonce || XChaCha20-Poly1305 ciphertext + tag`), using the RustCrypto implementation.
- Each stored token uses its own unique encryption key derived via BLAKE3 keyed hashing from `TOKEN_KEY` (optionally split with a separate `TOKEN_ENC_KEY`), the user's **raw Discord ID** (which is never stored in PostgreSQL), and the per-token 32-byte random salt. Associated data (AAD) authenticates the version byte, the user's hashed Discord ID, the lowercase ListenBrainz username, and the salt, so a ciphertext cannot be moved to another user or ListenBrainz account.
- Because the raw Discord ID is never stored in PostgreSQL, a leaked database plus `TOKEN_KEY` does not directly contain the Discord IDs needed to derive per-token keys — however, because Discord user IDs are public to anyone sharing a server with a user, an attacker who has both the database and `TOKEN_KEY` can hash known Discord IDs to match `discord_hash` and derive the key unless `TOKEN_ENC_KEY` is set. Supplying a separate `TOKEN_ENC_KEY` (stored independently from `TOKEN_KEY`) is the real separation that keeps stored tokens undecryptable if the database and `TOKEN_KEY` leak.
- Decrypted tokens are held in `Zeroizing<String>` (wiped from heap RAM on drop) only for the duration of the caller's command or import.
- **Threat-model limit:** Because ListenBrainz's API requires the plaintext token in the HTTPS `Authorization` header, any server operator with live root/memory access to the running bot host can still inspect plaintext tokens in RAM while a request is in flight. True zero-knowledge against a malicious host operator is only achievable with attested confidential computing (TEE / Nitro Enclave) or by choosing **Delete after import** so the bot never retains your token.
- The key is `TOKEN_KEY`: 32 random bytes, base64 encoded, created with `openssl rand -base64 32`. It is read from the environment and never stored in the database or the repository. The bot derives a separate subkey from it for each use with BLAKE3, so the encryption key and the hashing key below are never the same. Setting an optional `TOKEN_ENC_KEY` (also 32 random bytes, base64) splits `TOKEN_V3` token encryption onto a second independent secret without changing Discord ID hashes.

There is no key rotation. Changing `TOKEN_KEY` would make every hashed id unrecognizable, so the database stores a fingerprint of the key it was set up with, and the bot refuses to start with a different one.

## Hashed Discord ids

The database doesn't contain Discord user or server ids. It stores a keyed BLAKE3 hash of each one (64 bits, from its own subkey of `TOKEN_KEY`). The bot hashes the id of whoever runs a command and looks that up. ListenBrainz usernames and listens are public, so the sensitive part is the link between a Discord account and a ListenBrainz account. Without the key, a leaked database doesn't reveal it.

Display names in each server are stored in plain text, because WhoKnows lists show them.

## Other measures

- All SQL uses bound parameters. The few queries that build SQL text only insert fixed table and column names from the code.
- Usernames are URL-encoded before they go into ListenBrainz URLs. MusicBrainz usernames can contain characters like `/`, `?` and `#`, which would otherwise change the request.
- Names from ListenBrainz are cut to 512 characters before they reach the database.
- Requests to ListenBrainz follow its `X-RateLimit-*` headers, and requests to MusicBrainz are limited to one per second, so the bot doesn't get its IP blocked.
- `/prefix` and `/refreshmembers` require the Manage Server permission, which Discord enforces. Deleting data requires an explicit confirmation.
- The Docker image is distroless: no shell or package manager, and the bot runs as the unprivileged `nonroot` user (65532). The provided `docker-compose.yml` also gives it a read-only file system, drops all Linux capabilities and blocks privilege escalation. Its only writable directories are `/tmp`, for export downloads, which are created readable by that user only, and `/var/lib/lbbot`, for the telemetry snapshot.
- Logs don't contain Discord ids, command text or replies.
- Secrets come only from environment variables. `.env` is listed in `.gitignore`. The bot checks `LB_TOKEN` with ListenBrainz at startup and refuses to start if ListenBrainz says it is invalid. If ListenBrainz can't be reached, it logs a warning and starts anyway.

## Running the bot safely

- Keep `.env` readable only by the account that runs the bot, and don't expose the Postgres port to the internet. The provided `docker-compose.yml` doesn't publish it.
- Use a long random `POSTGRES_PASSWORD`.
- If `DISCORD_TOKEN` leaks, reset it in the Discord Developer Portal. The old token stops working immediately. If `LB_TOKEN` leaks, reset it on listenbrainz.org/settings.
- The optional MCP server (`MCP_TOKEN`) can read logs and post messages as the bot. It needs a token of at least 32 characters, compared in constant time. Its `Host` check only stops browser-based DNS rebinding, because the client sets that header. Keeping it off the internet is up to the bind address (`127.0.0.1` by default) and the compose file's port mapping, so reach it through an SSH tunnel. When run as the owner, commands that change the owner's account or settings are refused.
- Logs contain the hourly avatar user's ListenBrainz username and short hashes of Discord ids (see [PRIVACY.md](PRIVACY.md)). Limit how long they are kept.
