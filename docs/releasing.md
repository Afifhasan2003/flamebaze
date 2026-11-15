# Release Process

Flamebase publishes multi-architecture static Linux binaries and multi-arch Docker container images on each git tag matching `v*`.

---

## Release Steps
1. Update `CHANGELOG.md` with release notes.
2. Bump version in `Cargo.toml`.
3. Commit and tag:
   ```bash
   git commit -am "chore: release v0.1.0"
   git tag v0.1.0
   git push origin main --tags
   ```

## Release Artifacts
GitHub Actions automatically builds:
- `flamebase-auth-x86_64-linux.tar.gz` & `flamebase-auth-aarch64-linux.tar.gz`
- `flamebase-firestore-x86_64-linux.tar.gz` & `flamebase-firestore-aarch64-linux.tar.gz`
- `flamebase-storage-x86_64-linux.tar.gz` & `flamebase-storage-aarch64-linux.tar.gz`
- `flamebase-functions-x86_64-linux.tar.gz` & `flamebase-functions-aarch64-linux.tar.gz`
- `flamebase-console-x86_64-linux.tar.gz` & `flamebase-console-aarch64-linux.tar.gz`
- `SHA256SUMS` checksum verification file
- Docker images pushed to `ghcr.io/flamebase/flamebase-<service>:<tag>`
