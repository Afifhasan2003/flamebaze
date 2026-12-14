# Functions Gateway API Compatibility Checklist

Tracks implementation status for `firebase-js-sdk` (`firebase/functions`) compatibility in `flamebaze-functions-gateway` (default port `5001`).

> **Current Audit Status:** Scaffold stage. Only `GET /healthz` is implemented; callable and HTTP trigger dispatch to `workers/node-runner` are not wired up yet.

All endpoints below are based on the public Firebase Cloud Functions HTTP/Callable protocol specifications and written from scratch under clean-room principles.

---

## Service & Health

| Status | Method | Path | `firebase/functions` SDK / Purpose | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [x] | `GET` | `/healthz` | Liveness / readiness probe | Returns `200 OK` |

---

## Callable Functions (`httpsCallable` / `httpsCallableFromURL`)

| Status | Method | Path | `firebase/functions` SDK Behavior | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | `POST` | `/{projectId}/{region}/{functionName}` | `httpsCallable(functions, 'name')(data)` (emulator / `connectFunctionsEmulator`) | Standard emulator callable invocation path |
| [ ] | `POST` | `/v1/projects/{project}/locations/{region}/functions/{name}:call` | `httpsCallable` (Cloud Functions v1 REST path) | Alternate hosted-style callable path |
| [ ] | `POST` | Request/Response Envelope | `{ "data": ... }` -> `{ "result": ... }` | JSON request body with `data` wrapper; JSON response with `result` wrapper (including `Long` / special value encoding if applicable) |
| [ ] | `POST` | Standard Callable Error Format | `{ "error": { "status": "...", "message": "...", "details": ... } }` | Maps `HttpsError` codes (`INVALID_ARGUMENT`, `UNAUTHENTICATED`, `PERMISSION_DENIED`, `NOT_FOUND`, `INTERNAL`, etc.) to HTTP status codes |
| [ ] | Header Forwarding | `Authorization: Bearer <idToken>` | Auth context injection (`request.auth`) | Forward & verify Flamebaze Auth JWT `idToken` into worker invocation context |
| [ ] | Header Forwarding | `X-Firebase-AppCheck` | App Check token forwarding (`request.app`) | Forward App Check header to worker context when present |
| [ ] | Header Forwarding | `Firebase-Instance-ID-Token` | Instance ID / FCM token forwarding (`request.instanceIdToken`) | Optional header forwarded to callable context |

---

## HTTP Trigger Functions (`onRequest`)

| Status | Method | Path | `firebase/functions` / HTTP Client Behavior | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | `GET` | `/{projectId}/{region}/{functionName}` | HTTP `GET` trigger | Pass query string, headers, and path suffix (`/{projectId}/{region}/{functionName}/...`) |
| [ ] | `POST` | `/{projectId}/{region}/{functionName}` | HTTP `POST` trigger | Forward raw/JSON/multipart body and `Content-Type` |
| [ ] | `PUT` | `/{projectId}/{region}/{functionName}` | HTTP `PUT` trigger | Forward request body and headers |
| [ ] | `PATCH` | `/{projectId}/{region}/{functionName}` | HTTP `PATCH` trigger | Forward request body and headers |
| [ ] | `DELETE` | `/{projectId}/{region}/{functionName}` | HTTP `DELETE` trigger | Forward request and headers |
| [ ] | `OPTIONS` | `/{projectId}/{region}/{functionName}` | CORS preflight | Handle browser preflight headers for `connectFunctionsEmulator` |

---

## Supporting Gateway & Worker Requirements

| Status | Area | Notes |
| :---: | :--- | :--- |
| [ ] | `node-runner` Worker Dispatch | IPC / local HTTP bridge between `flamebaze-functions-gateway` and `workers/node-runner` |
| [ ] | Multi-Project / Region Isolation | Route & isolate function bundles by `{projectId}` and `{region}` |
| [ ] | Timeout & Concurrency Limits | Enforce per-function timeout and `QuotaPolicy` execution limits |

---

## Summary

- **Implemented:** 1 (`GET /healthz`)
- **Planned:** Callable envelope/error/auth forwarding (`/{projectId}/{region}/{functionName}` & `:call`) and HTTP triggers (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `OPTIONS`)
