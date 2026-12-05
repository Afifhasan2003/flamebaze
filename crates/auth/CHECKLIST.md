# `flamebaze-auth` — Firebase JS SDK Endpoint Checklist

Tracks REST endpoints in `crates/auth` for compatibility with the official `firebase/auth` JS SDK (`connectAuthEmulator` and Identity Toolkit v1 / Secure Token v1).

> Both `/v1/:action` and `/identitytoolkit.googleapis.com/v1/:action` are mounted in [`crates/auth/src/lib.rs`](src/lib.rs).

---

## Health & Project Config

| Status | Method | Endpoint | Firebase JS SDK / Purpose | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [x] | `GET` | `/healthz` | Service health check | Returns `200 OK` |
| [ ] | `GET` | `/identitytoolkit.googleapis.com/v1/projects/{projectId}/config` | Project auth config & enabled providers | Tracked in #42 |

---

## Email / Password & Account Management

| Status | Method | Endpoint | Firebase JS SDK / Purpose | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:signUp` | `createUserWithEmailAndPassword` | Requires `email` + `password` |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:signInWithPassword` | `signInWithEmailAndPassword` | |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:lookup` | `reload` / `getIdTokenResult` / user lookup | |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:update` | `updateProfile`, `updateEmail`, `updatePassword` | |
| [ ] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:update` (`deleteProvider`) | `unlink(providerId)` | Tracked in #42 |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:delete` | `deleteUser` | |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:sendOobCode` | `sendPasswordResetEmail`, `sendEmailVerification` | Stores OOB code in SQLite (`PASSWORD_RESET`, `VERIFY_EMAIL`) |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:resetPassword` | `confirmPasswordReset`, `verifyPasswordResetCode` | |

---

## OAuth / Federated Identity (Google)

| Status | Method | Endpoint | Firebase JS SDK / Purpose | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:createAuthUri` | `fetchSignInMethodsForEmail` / OAuth URI generation | |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:signInWithIdp` | `signInWithPopup`, `signInWithCredential` (Google) | Verifies Google ID token (`google_oauth.rs`) |
| [x] | `GET` | `/__/auth/handler` | OAuth redirect callback handler | Also mounted at `/v1/oauth/google/callback` |

---

## Tokens & Sessions

| Status | Method | Endpoint | Firebase JS SDK / Purpose | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [x] | `POST` | `/securetoken.googleapis.com/v1/token` | `getIdToken(true)` (`grant_type=refresh_token`) | Also mounted at `/v1/token` |
| [x] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:revokeToken` | Token / session revocation | |
| [ ] | — | Custom Claims in ID Token JWT | `getIdTokenResult().claims` | Tracked in #42 |

---

## Mobile / Phone Authentication

| Status | Method | Endpoint | Firebase JS SDK / Purpose | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:sendVerificationCode` | `signInWithPhoneNumber` (send SMS OTP) | Tracked in #13 |
| [ ] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:signInWithPhoneNumber` | `ConfirmationResult.confirm(code)` | Tracked in #13 |
| [ ] | `POST` | Phone + Password sign-up / sign-in | Flamebaze phone+password mode | Tracked in #13 |

---

## Deferred / Future Endpoints

| Status | Method | Endpoint | Firebase JS SDK / Purpose | Notes |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:signUp` (anonymous) | `signInAnonymously` | Deferred |
| [ ] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:signInWithCustomToken` | `signInWithCustomToken` | Deferred |
| [ ] | `POST` | `/identitytoolkit.googleapis.com/v1/accounts:signInWithEmailLink` | `signInWithEmailLink` | Deferred |
| [ ] | — | SMTP / SMS delivery & dev OOB code inspector | Outbound verification emails & OTP inspection | Deferred |
