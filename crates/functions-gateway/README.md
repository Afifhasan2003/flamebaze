# flamebaze-functions-gateway

Firebase-compatible functions-gateway service for Flamebaze.

## Default Port
Runs on port `5001` by default. Configurable via `config.toml` or `FLAMEBAZE_FUNCTIONS_PORT`.

## Endpoints
- `GET /healthz` - Health check probe returning 200 OK.
