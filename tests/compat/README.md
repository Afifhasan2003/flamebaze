# Flamebaze Firebase Compatibility Test Suite

This directory will contain end-to-end compatibility test suites executing unmodified `firebase-js-sdk` (v10+) and `@google-cloud/*` client libraries directly against Flamebaze services.

## Architecture

```
+--------------------------------------------------------+
|          Test Runner (Jest / Vitest / Playwright)       |
+---------------------------+----------------------------+
                            |
           [Unmodified Official Firebase SDKs]
                            |
       +--------------------+--------------------+
       |                    |                    |
       v                    v                    v
  http://localhost:9099  http://localhost:8080  http://localhost:9199
  (flamebaze-auth)             (flamebaze-flamestore)       (flamebaze-storage)
```

## Guiding Principles
1. **Zero Client Modification**: Tests MUST import official `firebase/app`, `firebase/auth`, `firebase/firestore`, etc. from npm. No patched or fork libraries allowed.
2. **Standard Emulator Hooks**: Connections are configured exclusively via `connectAuthEmulator()`, `connectFirestoreEmulator()`, and `connectStorageEmulator()`.
3. **Spec Coverage**: Each module validates authentication flows, CRUD operations, realtime snapshot subscriptions, query filters, transaction isolation, and file upload resumability.
