# Release Process

Flamebaze publishes multi-architecture static Linux binaries and multi-arch Docker container images on each git tag matching `v*`.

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
- `flamebaze-auth-x86_64-linux.tar.gz` & `flamebaze-auth-aarch64-linux.tar.gz`
- `flamebaze-flamestore-x86_64-linux.tar.gz` & `flamebaze-flamestore-aarch64-linux.tar.gz`
- `flamebaze-storage-x86_64-linux.tar.gz` & `flamebaze-storage-aarch64-linux.tar.gz`
- `flamebaze-functions-x86_64-linux.tar.gz` & `flamebaze-functions-aarch64-linux.tar.gz`
- `flamebaze-console-x86_64-linux.tar.gz` & `flamebaze-console-aarch64-linux.tar.gz`
- `SHA256SUMS` checksum verification file
- Docker images pushed to `ghcr.io/flamebaze/flamebaze-<service>:<tag>`
