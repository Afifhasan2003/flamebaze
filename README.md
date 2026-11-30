# Flamebase

> **Status:** Early development (scaffold stage). Not yet production ready.

Flamebase is an open-source, self-hosted, Firebase-compatible backend suite designed for single-node VPS environments. It allows standard client applications using the unmodified `firebase-js-sdk` to connect simply by pointing the SDK emulator/custom endpoints to your self-hosted Flamebase instance.

---

## Architecture Overview

Flamebase is structured as modular, independent micro-services or unified single-host binaries sharing common storage and configuration conventions.

```
                      +-----------------------------+
                      |   firebase-js-sdk (Client)   |
                      +--------------+--------------+
                                     |
               +---------------------+---------------------+
               |                     |                     |
               v                     v                     v
      +--------------------+ +--------------------+ +--------------------+
      |  flamebase-auth    | | flamebase-firestore| | flamebase-storage  |
      |   (Port 9099)      | |    (Port 8080)     | |    (Port 9199)     |
      +--------+-----------+ +--------+-----------+ +--------+-----------+
               |                      |                      |
               |                      |                      |
               +----------------------+----------------------+
                                      |
               +----------------------+----------------------+
               |                                             |
               v                                             v
      +--------------------+                        +--------------------+
      |flamebase-functions |                        | flamebase-console  |
      |   (Port 5001)      |                        |    (Port 4000)     |
      +--------+-----------+                        +--------+-----------+
               |                                             |
               v                                             v
      +--------------------+                        +--------------------+
      |    node-runner     |                        |   Embedded UI &    |
      |  (Worker daemon)   |                        |   Admin SQLite     |
      +--------------------+                        +--------------------+
```

---

## Services & Default Ports

| Service | Binary Name | Default Port | Environment Override | Description |
| :--- | :--- | :--- | :--- | :--- |
| **Auth** | `flamebase-auth` | `9099` | `FLAMEBASE_AUTH_PORT` | Firebase Auth compatible endpoints |
| **Firestore** | `flamebase-firestore` | `8080` | `FLAMEBASE_FIRESTORE_PORT` | Document database and listener gateway |
| **Storage** | `flamebase-storage` | `9199` | `FLAMEBASE_STORAGE_PORT` | File upload, metadata, and bucket storage |
| **Functions**| `flamebase-functions` | `5001` | `FLAMEBASE_FUNCTIONS_PORT`| HTTP functions dispatcher and runner gateway|
| **Console** | `flamebase-console` | `4000` | `FLAMEBASE_CONSOLE_PORT` | Admin API, authentication, and embedded Web UI |

---

## Status & Feature Matrix

| Feature / Capability | flamebase-auth | flamebase-firestore | flamebase-storage | flamebase-functions | flamebase-console |
| :--- | :---: | :---: | :---: | :---: | :---: |
| Crate & Run Lifecycle | [x] | [x] | [x] | [x] | [x] |
| Graceful Shutdown & Healthz | [x] | [x] | [x] | [x] | [x] |
| Config & Environment Parsing | [x] | [x] | [x] | [x] | [x] |
| Quota Policy Extension Hook | [x] | [x] | [x] | [x] | [x] |
| Admin Auth Extension Hook | [x] | [x] | [x] | [x] | [x] |
| SQLite Admin Credentials Store | - | - | - | - | [x] |
| Argon2id Password Hashing | - | - | - | - | [x] |
| Embedded Angular SPA | - | - | - | - | [x] |
| Firebase Protocol Endpoints | Planned | Planned | Planned | Planned | - |

---

## Quick Start

### Option 1: Installer Script (Recommended)

Run the POSIX installer script directly on any supported Linux VPS (x86_64 or aarch64):

```bash
curl -fsSL https://raw.githubusercontent.com/flamebase/installer/main/install.sh | sh
```

To run non-interactively with specific services:

```bash
curl -fsSL https://raw.githubusercontent.com/flamebase/installer/main/install.sh | sh -s -- \
  --mode docker \
  --services auth,firestore,storage,functions \
  --yes
```

### Option 2: Docker Compose

1. Navigate to `docker/`:
   ```bash
   cd docker
   cp .env.example .env
   ```
2. Start the services with desired profiles:
   ```bash
   docker compose --profile auth --profile firestore --profile storage --profile functions up -d
   ```
3. Initialize the admin user:
   ```bash
   docker compose exec console flamebase-console admin create admin
   ```
4. Access the web console at `http://localhost:4000/_console/`.

### Uninstall

To stop services and remove Flamebase binaries while preserving configuration and data:

```bash
curl -fsSL https://raw.githubusercontent.com/flamebase-org/installer/main/install.sh | sh -s -- --uninstall
```

Or, if installed in binary mode:

```bash
flamebase-uninstall
```

To also remove all config (`/etc/flamebase`), data (`/var/lib/flamebase` or Docker volumes), and the `flamebase` system user:

```bash
curl -fsSL https://raw.githubusercontent.com/flamebase-org/installer/main/install.sh | sh -s -- --uninstall --purge
```

---

## Admin Account Initialization

Flamebase ships with **zero default passwords**. Before accessing the console, create your primary administrator account via the CLI:

```bash
flamebase-console admin create myadmin
```
You will be prompted to enter and confirm a password (minimum 10 characters).

To list all current administrators:
```bash
flamebase-console admin list
```

To reset an admin password (invalidates all active sessions):
```bash
flamebase-console admin reset-password myadmin
```

---

## Using with `firebase-js-sdk`

Connect to your self-hosted Flamebase instance using the official `firebase` client SDK emulator hooks:

```javascript
import { initializeApp } from "firebase/app";
import { getAuth, connectAuthEmulator } from "firebase/auth";
import { getFirestore, connectFirestoreEmulator } from "firebase/firestore";
import { getStorage, connectStorageEmulator } from "firebase/storage";
import { getFunctions, connectFunctionsEmulator } from "firebase/functions";

const app = initializeApp({
  projectId: "demo-project",
  apiKey: "self-hosted-placeholder",
  appId: "demo-app"
});

const auth = getAuth(app);
connectAuthEmulator(auth, "http://127.0.0.1:9099");

const db = getFirestore(app);
connectFirestoreEmulator(db, "127.0.0.1", 8080);

const storage = getStorage(app);
connectStorageEmulator(storage, "127.0.0.1", 9199);

const functions = getFunctions(app);
connectFunctionsEmulator(functions, "127.0.0.1", 5001);
```

---

## Development

For full setup details see [CONTRIBUTING.md](CONTRIBUTING.md). Here's the quick version:

### Prerequisites

- **Rust** 1.78.0+ (via rustup)
- **Node.js** 20+ LTS and npm 10+

### Build the UI (required first)

The console crate embeds the Angular SPA at compile time. You must build it before compiling:

```bash
cd ui && npm install && npm run build && cd ..
```

### Build & run services

> **Note:** Binary package names have a `-bin` suffix (e.g., `flamebase-console-bin`) because the library crates already use the unsuffixed names. The compiled binary itself is still `flamebase-console`.

```bash
# Build everything
cargo build --workspace

# Run a service in dev mode
cargo run -p flamebase-console-bin       # Console  → port 4000
cargo run -p flamebase-auth-bin          # Auth     → port 9099
cargo run -p flamebase-flamestore-bin    # Firestore→ port 8080
cargo run -p flamebase-storage-bin       # Storage  → port 9199
cargo run -p flamebase-functions-bin     # Functions→ port 5001
```

### CLI commands in dev mode

Pass subcommands after `--`:

```bash
cargo run -p flamebase-console-bin -- admin create myadmin
cargo run -p flamebase-console-bin -- admin list
cargo run -p flamebase-console-bin -- admin reset-password myadmin
```
## Development (Makefile)

A `Makefile` is included for streamlined development. Run `make help` to see all targets.

```bash
# First-time setup (installs npm deps + builds UI)
make setup

# Build everything (UI + Rust workspace)
make build

# Run all services concurrently (Ctrl+C stops all)
make run-all

# Run a single service
make run-console       # Console  → :4000
make run-auth          # Auth     → :9099
make run-flamestore    # Firestore→ :8080
make run-storage       # Storage  → :9199
make run-functions     # Functions→ :5001

# Admin management
make admin-create USER=myadmin
make admin-list
make admin-reset USER=myadmin

# Code quality (CI equivalent)
make check             # fmt --check + clippy + tests
make fmt               # auto-fix formatting

# Docker
make docker-up         # start all containers
make docker-down       # tear down

# Cleanup
make clean             # cargo clean + remove ui/dist
```

For detailed setup and contribution guidelines, see [CONTRIBUTING.md](CONTRIBUTING.md).

---

## Roadmap

- [x] Phase 1: Modular workspace scaffold, health probes, CLI admin store, and Angular sample dashboard.
- [ ] Phase 2: Firebase Auth Identity Toolkit v1 implementation (Email/Password, Anonymous, Custom Tokens).
- [ ] Phase 3: Firestore v1 gRPC and REST engine backed by local SQLite / RocksDB store.
- [ ] Phase 4: Google Cloud Storage JSON & XML multipart upload protocol.
- [ ] Phase 5: Security rules compiler and runtime evaluation engine.
- [ ] Phase 6: Cloud Functions NodeJS execution worker runner.

---

## License

This project is licensed under the [Apache 2.0 License](LICENSE).
For contribution guidelines, see [CONTRIBUTING.md](CONTRIBUTING.md).
