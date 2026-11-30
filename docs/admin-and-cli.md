# Administrator System & CLI Guide

Flamebaze enforces strict separation between application end-users (managed via `flamebaze-auth`) and system administrators who govern the infrastructure.

---

## Zero Default Credentials

Flamebaze does not generate or ship with default credentials. Upon first launch, the console service detects that zero administrators exist and displays a prominent warning:

```
============================================================
 ATTENTION: No admin exists.
 Run: flamebaze-console admin create <username>
============================================================
```

Accessing the web console before initialization displays a bootstrap guidance card.

---

## CLI Commands

The `flamebaze-console` binary functions as both the HTTP server daemon and an administrative CLI tool. CLI subcommands operate directly on `<data_dir>/admin.db` and work even when the HTTP server is stopped.

### 1. Create an Administrator
```bash
flamebaze-console admin create <username> [--role <role>]
```
Prompts securely for password input twice with masking. Minimum length is 10 characters.

### 2. Reset Administrator Password
```bash
flamebaze-console admin reset-password <username>
```
Prompts for a new password and automatically revokes all active HTTP sessions and API tokens for that user.

### 3. List Administrators
```bash
flamebaze-console admin list
```
Prints a table of registered administrator IDs, usernames, roles, and status.

---

## Security Model
- **Password Hashing:** Argon2id with cryptographically secure random per-user salt.
- **Session Tokens:** 32-byte cryptographic random values stored as SHA-256 hashes in SQLite. The raw token is delivered exclusively via an `HttpOnly` cookie.
- **Brute-Force Protection:** Per-IP sliding-window rate limiting locks out login attempts after 5 consecutive failures.
