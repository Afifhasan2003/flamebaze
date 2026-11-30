# Configuration Guide

Flamebaze reads configuration from a TOML file and supports environment variable overrides for all settings.

---

## Resolution Order
1. CLI flag: `--config <path>`
2. Environment variable: `FLAMEBAZE_CONFIG=<path>`
3. Local file: `./config.toml`
4. System path: `/etc/flamebaze/config.toml`
5. Built-in defaults

---

## Configuration Keys & Environment Variables

| TOML Key | Environment Variable | Default Value | Description |
| :--- | :--- | :--- | :--- |
| `general.data_dir` | `FLAMEBAZE_DATA_DIR` | `./data` | Directory for databases and assets |
| `general.log_level`| `FLAMEBAZE_LOG_LEVEL` | `info` | Log verbosity (`trace`, `debug`, `info`, `warn`, `error`) |
| `auth.host` | `FLAMEBAZE_AUTH_HOST` / `FLAMEBAZE_HOST` | `0.0.0.0` | Bind IP for Auth service |
| `auth.port` | `FLAMEBAZE_AUTH_PORT` | `9099` | Port for Auth service |
| `firestore.host` | `FLAMEBAZE_FIRESTORE_HOST` / `FLAMEBAZE_HOST`| `0.0.0.0` | Bind IP for Firestore service |
| `firestore.port` | `FLAMEBAZE_FIRESTORE_PORT` | `8080` | Port for Firestore service |
| `storage.host` | `FLAMEBAZE_STORAGE_HOST` / `FLAMEBAZE_HOST` | `0.0.0.0` | Bind IP for Storage service |
| `storage.port` | `FLAMEBAZE_STORAGE_PORT` | `9199` | Port for Storage service |
| `functions.host` | `FLAMEBAZE_FUNCTIONS_HOST` / `FLAMEBAZE_HOST`| `0.0.0.0` | Bind IP for Functions gateway |
| `functions.port` | `FLAMEBAZE_FUNCTIONS_PORT` | `5001` | Port for Functions gateway |
| `console.host` | `FLAMEBAZE_CONSOLE_HOST` / `FLAMEBAZE_HOST` | `0.0.0.0` | Bind IP for Console service |
| `console.port` | `FLAMEBAZE_CONSOLE_PORT` | `4000` | Port for Console service |
| `console.admin_mode` | `FLAMEBAZE_CONSOLE_ADMIN_MODE` | `password` | `password`, `none`, or `external_jwt` |
| `console.secure_cookie`| `FLAMEBAZE_CONSOLE_SECURE_COOKIE`| `false` | Sets `Secure` flag on session cookies |
| `console.session_ttl_secs`| `FLAMEBAZE_SESSION_TTL_SECS`| `86400` | Session lifetime in seconds |
