# flamebase-console

Management console service, embedded administration UI, and administrator identity store.

## Features
- **Admin Store:** SQLite database with WAL mode storing administrators, hashed sessions, and API tokens.
- **Argon2id Hashing:** Industry-standard password hashing with individual salt.
- **SHA-256 Tokens:** High-entropy random session identifiers stored securely as hashes.
- **Rate-limiting & Lockout:** In-memory tracking of repeated login attempts per IP.
- **Embedded Web UI:** Pre-built Angular single-page application served via `rust-embed` under `/_console/`.
- **Zero Default Credentials:** Operators must initialize administrators via the local CLI:
  ```bash
  flamebase-console admin create <username>
  ```
