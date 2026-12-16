.PHONY: help setup build build-rust build-release \
       ui-install ui-build ui-dev \
       run-console run-auth run-flamestore run-storage run-functions run-all dev \
       admin-create admin-list admin-reset \
       fmt lint test test-sdk check \
       docker-up docker-down docker-build docker-logs \
       clean clean-data \
       _ensure-ui-deps _require-ui _print-ports

.DEFAULT_GOAL := help

# ── Variables ──────────────────────────────────────────────────────
CARGO        := cargo
NPM          := npm
UI_DIR       := ui
UI_DIST      := $(UI_DIR)/dist/flamebaze-ui/browser
DOCKER_COMP  := docker compose -f docker/docker-compose.yml
PROFILES     := --profile auth --profile flamestore --profile storage --profile functions
BACKEND_BINS := flamebaze-auth-bin flamebaze-flamestore-bin flamebaze-storage-bin flamebaze-functions-bin flamebaze-console-bin
BACKEND_PORTS := 4000 9099 8080 9199 5001

# ── Help ───────────────────────────────────────────────────────────
help: ## Show all available commands
	@echo ""
	@echo "  Flamebaze Development Makefile"
	@echo "  =============================="
	@echo ""
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-20s\033[0m %s\n", $$1, $$2}'
	@echo ""

# ── Setup ──────────────────────────────────────────────────────────
setup: ui-install ui-build ## First-time setup (install deps + build UI)
	@echo ""
	@echo "  ✓ Setup complete. Run 'make build' to compile the Rust workspace."
	@echo ""
	@$(MAKE) --no-print-directory _print-ports

ui-install: ## Install UI npm dependencies
	cd $(UI_DIR) && $(NPM) install

ui-build: _ensure-ui-deps ## Build Angular SPA (required before Rust compilation)
	cd $(UI_DIR) && $(NPM) run build

ui-dev: _ensure-ui-deps ## Start Angular dev server on :4200 (proxies to :4000)
	cd $(UI_DIR) && $(NPM) run start

ui-test: _ensure-ui-deps ## Run Angular unit/component tests
	cd $(UI_DIR) && $(NPM) test

# ── Build ──────────────────────────────────────────────────────────
build: ui-build build-rust ## Build UI + full Rust workspace

build-rust: _require-ui ## Build all Rust crates (requires UI dist)
	$(CARGO) build --workspace

build-release: ui-build ## Build UI + Rust workspace in release mode
	$(CARGO) build --workspace --release

# ── Run Services ───────────────────────────────────────────────────
run-console: _require-ui ## Run console service (:4000)
	$(CARGO) run -p flamebaze-console-bin

run-auth: ## Run auth service (:9099)
	$(CARGO) run -p flamebaze-auth-bin

run-flamestore: ## Run flamestore service (:8080)
	$(CARGO) run -p flamebaze-flamestore-bin

run-storage: ## Run storage service (:9199)
	$(CARGO) run -p flamebaze-storage-bin

run-functions: ## Run functions gateway (:5001)
	$(CARGO) run -p flamebaze-functions-bin

run-all: _require-ui ## Run ALL services concurrently (Ctrl+C stops all)
	@echo "Starting all Flamebaze services..."
	@trap 'kill 0' EXIT; \
	for bin in $(BACKEND_BINS); do $(CARGO) run -p $$bin & done; \
	(bash -c 'for _ in $$(seq 1 240); do ok=1; for p in $(BACKEND_PORTS); do (</dev/tcp/127.0.0.1/$$p) 2>/dev/null || { ok=0; break; }; done; [ $$ok -eq 1 ] && break; sleep 0.5; done; sleep 0.5'; $(MAKE) --no-print-directory _print-ports) & \
	wait

dev: _require-ui _ensure-ui-deps ## Run ALL services + UI dev server concurrently (Ctrl+C stops all)
	@echo "Starting all Flamebaze services + UI dev server..."
	@trap 'kill 0' EXIT; \
	for bin in $(BACKEND_BINS); do $(CARGO) run -p $$bin & done; \
	(cd $(UI_DIR) && $(NPM) run start) & \
	(bash -c 'for _ in $$(seq 1 240); do ok=1; for p in $(BACKEND_PORTS) 4200; do (</dev/tcp/127.0.0.1/$$p) 2>/dev/null || { ok=0; break; }; done; [ $$ok -eq 1 ] && break; sleep 0.5; done; sleep 0.5'; SHOW_UI_DEV=1 $(MAKE) --no-print-directory _print-ports) & \
	wait

# ── Admin CLI ──────────────────────────────────────────────────────
admin-create: _require-ui ## Create admin user (prompts or pass USER=<username>)
	@username=""; \
	if [ "$(origin USER)" = "command line" ] && [ -n "$(USER)" ]; then \
		username="$(USER)"; \
	elif [ -t 0 ]; then \
		printf "Enter admin username: "; \
		read -r username; \
	fi; \
	if [ -z "$$username" ]; then \
		echo "Usage: make admin-create USER=<username>"; \
		echo "Example: make admin-create USER=admin"; \
		exit 1; \
	fi; \
	$(CARGO) run -p flamebaze-console-bin -- admin create "$$username"

admin-list: _require-ui ## List all admin users
	$(CARGO) run -p flamebaze-console-bin -- admin list

admin-reset: _require-ui ## Reset admin password (prompts or pass USER=<username>)
	@username=""; \
	if [ "$(origin USER)" = "command line" ] && [ -n "$(USER)" ]; then \
		username="$(USER)"; \
	elif [ -t 0 ]; then \
		printf "Enter admin username: "; \
		read -r username; \
	fi; \
	if [ -z "$$username" ]; then \
		echo "Usage: make admin-reset USER=<username>"; \
		echo "Example: make admin-reset USER=admin"; \
		exit 1; \
	fi; \
	$(CARGO) run -p flamebaze-console-bin -- admin reset-password "$$username"

# ── Code Quality ───────────────────────────────────────────────────
fmt: ## Format all Rust code
	$(CARGO) fmt --all

lint: ## Run fmt check + clippy
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --workspace -- -D warnings

test: ## Run all workspace tests
	$(CARGO) test --workspace

test-sdk: _require-ui ## Run Firebase JS SDK E2E compatibility tests
	$(CARGO) build -p flamebaze-console-bin -p flamebaze-auth-bin
	@[ -d tests/firebase-sdk/node_modules ] || (cd tests/firebase-sdk && $(NPM) install)
	cd tests/firebase-sdk && $(NPM) test

check: lint test ## Full CI check (fmt + clippy + tests)
	@echo ""
	@echo "  ✓ All checks passed."
	@echo ""

# ── Docker ─────────────────────────────────────────────────────────
docker-up: ## Start all services via Docker Compose
	@cd docker && cp -n .env.example .env 2>/dev/null || true
	$(DOCKER_COMP) $(PROFILES) up -d

docker-down: ## Stop Docker Compose services
	$(DOCKER_COMP) down

docker-build: ## Rebuild Docker images
	$(DOCKER_COMP) $(PROFILES) build

docker-logs: ## Tail Docker Compose logs
	$(DOCKER_COMP) logs -f

# ── Clean ──────────────────────────────────────────────────────────
clean: ## Remove build artifacts (cargo clean + ui/dist)
	$(CARGO) clean
	rm -rf $(UI_DIR)/dist

clean-data: ## Remove local data directory (SQLite DBs, uploads)
	rm -rf data
	@echo "  ✓ Local data directory removed."

# ── Internal Guards ────────────────────────────────────────────────
_print-ports:
	@echo ""
	@echo "  Services & Ports:"
	@echo "    • Console     http://localhost:4000            (:4000)"
	@echo "    • Auth        http://localhost:9099            (:9099)"
	@echo "    • Flamestore  http://localhost:8080            (:8080)"
	@echo "    • Storage     http://localhost:9199            (:9199)"
	@echo "    • Functions   http://localhost:5001            (:5001)"
	@if [ "$(SHOW_UI_DEV)" = "1" ]; then echo "    • UI Dev      http://localhost:4200            (:4200)"; fi
	@echo ""

_ensure-ui-deps:
	@if [ ! -d "$(UI_DIR)/node_modules" ]; then \
		echo ""; \
		echo "  → UI dependencies not found at $(UI_DIR)/node_modules, installing..."; \
		echo ""; \
		$(MAKE) ui-install; \
	fi

_require-ui:
	@if [ ! -d "$(UI_DIST)" ]; then \
		echo ""; \
		echo "  ✗ UI assets not found at $(UI_DIST)"; \
		echo "    Run 'make setup' or 'make ui-build' first."; \
		echo ""; \
		exit 1; \
	fi
