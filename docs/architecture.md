# Flamebase Architecture

Flamebase is a high-performance, Firebase-compatible backend engineered in Rust, designed for single-node VPS deployments and extensible for enterprise distributed platforms.

---

## Workspace Layout & Crates vs Binaries

```
crates/
  common/             -> Shared traits, config loader, error definitions, telemetry
  rules/              -> Security rules compiler & AST parser (Stub)
  proto/              -> Google API protobuf & gRPC definitions (Stub)
  auth/               -> Core authentication library & HTTP router
  firestore/          -> Firestore database engine library & router
  firestore-store/    -> Pluggable storage engine abstractions
  storage/            -> Google Cloud Storage XML/JSON protocol library
  functions-gateway/  -> Cloud Functions HTTP routing & worker dispatcher
  console/            -> Admin SQLite database, management CLI, embedded Web UI
bins/
  flamebase-auth/           -> Standalone auth daemon
  flamebase-firestore/      -> Standalone firestore daemon
  flamebase-storage/        -> Standalone storage daemon
  flamebase-functions/      -> Standalone functions daemon
  flamebase-console/        -> Standalone management console & CLI binary
```

---

## Extension Traits & Private SaaS Integration

Flamebase separates service execution logic from cloud tenancy and administrative policies. Every service exposes an identical entry point signature:

```rust
pub async fn run(
    cfg: Config,
    quota: Arc<dyn QuotaPolicy>,
    admin_auth: Arc<dyn AdminAuth>,
) -> anyhow::Result<()>
```

### 1. `QuotaPolicy` Trait
Defined in `flamebase_common::traits`:
```rust
pub trait QuotaPolicy: Send + Sync {
    fn check(&self, project: &str, event: QuotaEvent) -> Result<(), QuotaError>;
    fn allows(&self, feature: Feature) -> bool { true }
}
```
In this open-source repository, public binaries invoke `run()` using `flamebase_common::Unlimited`, which allows all operations and imposes no limits. A private SaaS or multi-tenant repository imports these crates as libraries, supplying a custom `QuotaPolicy` implementation connecting to billing tables or quota services. Do not hardcode limits in open-source crates.

### 2. `AdminAuth` Trait
Defined in `flamebase_common::traits`:
```rust
pub trait AdminAuth: Send + Sync {
    fn verify(&self, token: &str) -> Result<AdminIdentity, AdminAuthError>;
    fn mode(&self) -> &str;
}
```
Public binaries utilize local SQLite credentials or `NoAdminAuth`. Enterprise builds inject OIDC/JWT SSO authenticators without modifying service crates.

---

## Data Layer & Single VPS Target

By default, all services persist data within a unified directory (`./data` or `/var/lib/flamebase`).
- `admin.db`: SQLite database running in WAL mode with immediate sync.
- Document and Blob Storage: Written to local partitioned filesystem storage managed under the data directory.
