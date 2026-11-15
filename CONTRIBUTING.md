# Contributing to Flamebase

Thank you for your interest in contributing to Flamebase! We welcome pull requests, bug reports, and suggestions.

---

## Clean-Room Engineering Policy

To preserve the intellectual property integrity of Flamebase:
1. **Never copy or decompile source code** from proprietary Google services, Firebase SDK internals that are closed-source, or non-open binaries.
2. Contributions must be written from scratch using **clean-room principles** based strictly on:
   - Public open-source SDK repositories (e.g., `firebase-js-sdk`, `firebase-android-sdk`).
   - Official public API documentation and OpenAPI/Protobuf specifications.
   - Observable HTTP/WebSocket/gRPC network behavior and wire protocols.
3. **Trademark Policy**: Do not name crates, APIs, or binaries "Firebase". Use "Flamebase" or "flamebase-*" as project designations. Use "Firebase-compatible" solely when describing protocol compatibility.

---

## Development Setup

### Prerequisites
- **Rust Toolchain**: 1.78.0+ (installed via rustup).
- **Node.js**: 20+ LTS and npm 10+.
- **Angular CLI**: Optional, or use `npm run` scripts inside `ui/`.

### Building and Testing

1. **Build all Rust crates and binaries:**
   ```bash
   cargo build --workspace
   ```
2. **Run all workspace tests:**
   ```bash
   cargo test --workspace
   ```
3. **Run linter and formatting checks:**
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace -- -D warnings
   ```
4. **Develop the UI (`ui/`):**
   ```bash
   cd ui
   npm install
   npm run start
   ```
   The UI development server runs on `http://localhost:4200` and proxies `/_admin` requests to `http://localhost:4000` via `proxy.conf.json`.

---

## Repository Layout

```
crates/
  common/              # Shared traits (QuotaPolicy, AdminAuth), config, IDs, tracing
  rules/               # Security rules compilation engine (future)
  proto/               # Vendored protobuf definitions and generated types (future)
  auth/                # Auth service library and router
  firestore/           # Firestore service library and router
  firestore-store/     # Storage backend interface traits
  storage/             # Storage service library and router
  functions-gateway/   # Functions gateway and request router
  console/             # Console admin store, CLI commands, and embedded UI HTTP server
bins/                  # Standalone service binaries (flamebase-auth, flamebase-console, etc.)
ui/                    # Angular standalone SPA dashboard
workers/node-runner/   # Isolated execution runner for node functions
docs/                  # Architecture and configuration documentation
```

---

## Commit Guidelines (Conventional Commits)

Please write commit messages following the [Conventional Commits](https://www.conventionalcommits.org/) specification:
- `feat(auth): add email-password login verification`
- `fix(console): prevent timing attacks on session token lookup`
- `docs(config): document environment overrides`
- `test(firestore): add health check probe test`

---

## Pull Request Checklist

Before submitting a PR, ensure:
- [ ] `cargo fmt --all -- --check` passes.
- [ ] `cargo clippy --workspace -- -D warnings` passes without warnings.
- [ ] `cargo test --workspace` passes.
- [ ] Any new configuration option is documented in `config.example.toml` and `docs/configuration.md`.
- [ ] Clean-room principles were adhered to.
