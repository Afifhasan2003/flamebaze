# Configuration Guide

Flamebase reads configuration from a TOML file and supports environment variable overrides for all settings.

---

## Resolution Order
1. CLI flag: `--config <path>`
2. Environment variable: `FLAMEBASE_CONFIG=<path>`
3. Local file: `./config.toml`
4. System path: `/etc/flamebase/config.toml`
5. Built-in defaults

---

## Configuration Keys & Environment Variables

| TOML Key | Environment Variable | Default Value | Description |
| :--- | :--- | :--- | :--- |
| `general.data_dir` | `FLAMEBASE_DATA_DIR` | `./data` | Directory for databases and assets |
| `general.log_level`| `FLAMEBASE_LOG_LEVEL` | `info` | Log verbosity (`trace`, `debug`, `info`, `warn`, `error`) |
| `auth.host` | `FLAMEBASE_AUTH_HOST` / `FLAMEBASE_HOST` | `0.0.0.0` | Bind IP for Auth service |
| `auth.port` | `FLAMEBASE_AUTH_PORT` | `9099` | Port for Auth service |
| `firestore.host` | `FLAMEBASE_FIRESTORE_HOST` / `FLAMEBASE_HOST`| `0.0.0.0` | Bind IP for Firestore service |
| `firestore.port` | `FLAMEBASE_FIRESTORE_PORT` | `8080` | Port for Firestore service |
| `storage.host` | `FLAMEBASE_STORAGE_HOST` / `FLAMEBASE_HOST` | `0.0.0.0` | Bind IP for Storage service |
| `storage.port` | `FLAMEBASE_STORAGE_PORT` | `9199` | Port for Storage service |
| `functions.host` | `FLAMEBASE_FUNCTIONS_HOST` / `FLAMEBASE_HOST`| `0.0.0.0` | Bind IP for Functions gateway |
| `functions.port` | `FLAMEBASE_FUNCTIONS_PORT` | `5001` | Port for Functions gateway |
| `console.host` | `FLAMEBASE_CONSOLE_HOST` / `FLAMEBASE_HOST` | `0.0.0.0` | Bind IP for Console service |
| `console.port` | `FLAMEBASE_CONSOLE_PORT` | `4000` | Port for Console service |
| `console.admin_mode` | `FLAMEBASE_CONSOLE_ADMIN_MODE` | `password` | `password`, `none`, or `external_jwt` |
| `console.secure_cookie`| `FLAMEBASE_CONSOLE_SECURE_COOKIE`| `false` | Sets `Secure` flag on session cookies |
| `console.session_ttl_secs`| `FLAMEBASE_SESSION_TTL_SECS`| `86400` | Session lifetime in seconds |
