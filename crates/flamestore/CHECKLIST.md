# Flamestore API Compatibility Checklist

Tracks implementation status for `firebase-js-sdk` (`firebase/firestore`) compatibility in `flamebaze-flamestore` (default port `8080`).

> **Current Audit Status:** Scaffold stage. Only `GET /healthz` and the abstract `Store` trait (`src/store.rs`) are implemented; no Firestore v1 REST or gRPC-Web endpoints are wired up yet.

All endpoints below are based on the public Firestore v1 REST/RPC API specification and written from scratch under clean-room principles.

Base path prefix for database operations:

```text
/v1/projects/{project}/databases/{db}
```

(Typically `{db}` is `(default)`.)

---

## Service & Health

| Status | Method / RPC | Path | SDK / Purpose | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [x] | `GET` | `/healthz` | Liveness / readiness probe | Returns `200 OK` |

---

## Document CRUD

| Status | Method / RPC | Path | `firebase/firestore` SDK API | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | `GET` | `/v1/projects/{project}/databases/{db}/documents/{documentPath}` | `getDoc(docRef)` | Fetch a single document; support `mask.fieldPaths`, `transaction`, `readTime` |
| [ ] | `GET` | `/v1/projects/{project}/databases/{db}/documents/{collectionPath}` | `getDocs(collectionRef)` | List collection documents; support `pageSize`, `pageToken`, `orderBy`, `showMissing`, `mask.fieldPaths` |
| [ ] | `POST` | `/v1/projects/{project}/databases/{db}/documents/{collectionPath}` | `addDoc(collectionRef, data)` / `setDoc(docRef, data)` | Create document; support optional `?documentId=<id>` query parameter (auto-generate ID when omitted) |
| [ ] | `PATCH` | `/v1/projects/{project}/databases/{db}/documents/{documentPath}` | `updateDoc(docRef, data)` / `setDoc(docRef, data, { merge: true })` | Update or upsert document; support `updateMask.fieldPaths` and `currentDocument` preconditions (`exists`, `updateTime`) |
| [ ] | `DELETE` | `/v1/projects/{project}/databases/{db}/documents/{documentPath}` | `deleteDoc(docRef)` | Delete document; support `currentDocument` preconditions (`exists`, `updateTime`) |

---

## Batch & Transactions

| Status | Method / RPC | Path | `firebase/firestore` SDK API | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | `POST` | `/v1/projects/{project}/databases/{db}/documents:batchGet` | `getDocs` / internal multi-doc read | Retrieve multiple documents by name in a single request; support `mask`, `transaction`, `readTime` |
| [ ] | `POST` | `/v1/projects/{project}/databases/{db}/documents:batchWrite` | `writeBatch(db)` (non-transactional) | Apply independent writes (`update`, `delete`, `transform`) with per-write status results |
| [ ] | `POST` | `/v1/projects/{project}/databases/{db}/documents:commit` | `writeBatch(db).commit()` / `runTransaction` commit | Atomically commit a list of writes; support `transaction` ID and `serverTimestamp` transforms |
| [ ] | `POST` | `/v1/projects/{project}/databases/{db}/documents:beginTransaction` | `runTransaction(db, updateFn)` | Start a read-write or read-only transaction and return a `transaction` token |
| [ ] | `POST` | `/v1/projects/{project}/databases/{db}/documents:rollback` | `runTransaction` abort / rollback | Roll back an active transaction |

---

## Queries & Aggregations

| Status | Method / RPC | Path | `firebase/firestore` SDK API | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | `POST` | `/v1/projects/{project}/databases/{db}/documents:runQuery` | `getDocs(query(...))` | Structured query support: `from` (including `allDescendants` collection group), `where` (field & composite filters: `==`, `!=`, `<`, `<=`, `>`, `>=`, `in`, `not-in`, `array-contains`, `array-contains-any`), `orderBy`, `limit`, `offset`, `select` projection, and cursors (`startAt`, `startAfter`, `endAt`, `endBefore`) |
| [ ] | `POST` | `/v1/projects/{project}/databases/{db}/documents:runAggregationQuery` | `getCountFromServer` / `getAggregateFromServer` | Aggregation operators: `count`, `sum`, `average` |

---

## Realtime Listeners

| Status | Method / RPC | Path | `firebase/firestore` SDK API | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | `POST` (streaming / gRPC-Web) | `/google.firestore.v1.Firestore/Listen` (`documents:listen`) | `onSnapshot(docRef \| query, callback)` | Bidirectional streaming target add/remove, initial snapshot delivery, incremental document change events, resume tokens, and heartbeat/keepalive |

---

## Supporting Platform Requirements (Cross-Cutting)

| Status | Area | Notes |
| :---: | :--- | :--- |
| [ ] | Storage Backend | Concrete implementation of `Store` trait (e.g., SQLite / embedded KV) persisted under `data_dir` |
| [ ] | Multi-Project / Database Isolation | Isolate documents, queries, and transactions by `{project}` and `{db}` |
| [ ] | Auth Token Verification | Validate Flamebaze Auth JWT `idToken` (`Authorization: Bearer ...`) for rules & access control |
| [ ] | Security Rules Evaluation | Evaluate project security rules via `flamebaze-rules` before read/write execution |
| [ ] | Firestore Error Format | Return standard Google RPC / Firestore error JSON payloads (`error.code`, `error.message`, `error.status`) |
| [ ] | CORS & Emulator Compatibility | Allow browser `firebase-js-sdk` calls via `connectFirestoreEmulator(db, host, port)` |

---

## Summary

- **Implemented:** 1 (`GET /healthz`)
- **Planned (Firestore v1 endpoints):** 13 (`GET` doc, `GET` list, `POST` create, `PATCH` update/upsert, `DELETE` doc, `batchGet`, `batchWrite`, `commit`, `beginTransaction`, `rollback`, `runQuery`, `runAggregationQuery`, `Listen`)
