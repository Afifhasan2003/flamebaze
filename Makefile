.PHONY: help setup build build-rust build-release \
       ui-install ui-build ui-dev \
       run-console run-auth run-flamestore run-storage run-functions run-all \
       admin-create admin-list admin-reset \
       fmt lint test check \
       docker-up docker-down docker-build docker-logs \
       clean clean-data \
       _ensure-ui-deps _require-ui

.DEFAULT_GOAL := help

# ── Variables ──────────────────────────────────────────────────────
CARGO        := cargo
NPM          := npm
UI_DIR       := ui
UI_DIST      := $(UI_DIR)/dist/flamebaze-ui/browser
DOCKER_COMP  := docker compose -f docker/docker-compose.yml
PROFILES     := --profile auth --profile flamestore --profile storage --profile functions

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

ui-install: ## Install UI npm dependencies
	cd $(UI_DIR) && $(NPM) install

ui-build: _ensure-ui-deps ## Build Angular SPA (required before Rust compilation)
	cd $(UI_DIR) && $(NPM) run build

ui-dev: _ensure-ui-deps ## Start Angular dev server on :4200 (proxies to :4000)
	cd $(UI_DIR) && $(NPM) run start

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
	@echo ""
	@trap 'kill 0' EXIT; \
	$(CARGO) run -p flamebaze-auth-bin & \
	$(CARGO) run -p flamebaze-flamestore-bin & \
	$(CARGO) run -p flamebaze-storage-bin & \
	$(CARGO) run -p flamebaze-functions-bin & \
	$(CARGO) run -p flamebaze-console-bin & \
	wait

# ── Admin CLI ──────────────────────────────────────────────────────
admin-create: _require-ui ## Create admin user (USER=<username>)
	@if [ -z "$(USER)" ] || [ "$(USER)" = "$$(whoami)" ]; then \
		echo "Usage: make admin-create USER=<username>"; \
		exit 1; \
	fi
	$(CARGO) run -p flamebaze-console-bin -- admin create $(USER)

admin-list: _require-ui ## List all admin users
	$(CARGO) run -p flamebaze-console-bin -- admin list

admin-reset: _require-ui ## Reset admin password (USER=<username>)
	@if [ -z "$(USER)" ] || [ "$(USER)" = "$$(whoami)" ]; then \
		echo "Usage: make admin-reset USER=<username>"; \
		exit 1; \
	fi
	$(CARGO) run -p flamebaze-console-bin -- admin reset-password $(USER)

# ── Code Quality ───────────────────────────────────────────────────
fmt: ## Format all Rust code
	$(CARGO) fmt --all

lint: ## Run fmt check + clippy
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --workspace -- -D warnings

test: ## Run all workspace tests
	$(CARGO) test --workspace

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
