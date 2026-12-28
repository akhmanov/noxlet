## 1. Prepare

- [x] 1.1 Apply MIT to Noxlet code, define version and distribution policy and preserve third-party terms.
- [x] 1.2 Build a local archive and checksum from locked inputs, rejecting inconsistent versions and missing notices.

## 2. Verify

- [x] 2.1 Build for Apple Silicon and Linux musl ARM64 and x86_64, and inspect actual runtime dependencies.
- [x] 2.2 Verify delivered archives, corruption rejection, unprivileged installation, offline intake, replacement and rollback.
- [x] 2.3 Update documentation and OpenSpec evidence, run `just check` and review outstanding publication gates.
