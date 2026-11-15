# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-11-16

### Added
- Initial modular workspace architecture.
- `crates/common`: `QuotaPolicy`, `QuotaEvent`, and `AdminAuth` extension traits.
- Service crates for `auth`, `firestore`, `storage`, and `functions-gateway` featuring standard `run()` signatures, configuration loaders, and `/healthz` endpoints.
- `crates/console`: SQLite-backed admin store with argon2id password hashing, SHA-256 session tokens, and rate-limiting.
- CLI subcommands for `flamebase-console`: `serve`, `admin create`, `admin reset-password`, and `admin list`.
- Standalone Angular 18/19 sample UI with zero-admin detection and session-authenticated dashboard.
- Embedded static UI serving via `rust-embed` with SPA fallback.
- Multi-stage Dockerfile and multi-profile `docker-compose.yml`.
- Standalone POSIX `install.sh` script with binary and containerized installation options.
