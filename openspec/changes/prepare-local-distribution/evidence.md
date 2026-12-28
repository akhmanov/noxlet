# Local binary rehearsal · 2026-12-28

Base `ac806e0`, branch `change/prepare-local-distribution`. The operator selected MIT for Noxlet. `Cargo.toml` still reports `0.1.0-dev` and disables registry publication. No tag or public artifact was created. Development artifacts are local in `target/dist/` and are intentionally not part of the checkout history.

## Packaging checks

- `just package` on Apple Silicon and `python3 scripts/package.py` in disposable Alpine 3.24.4 builders use the compiler's native host triple. Alpine Rust actually reports `*-alpine-linux-musl`, not `*-unknown-linux-musl`. An unsupported triple was refused. The first macOS binary contained absolute Cargo source paths. Rebuilt with path remapping and checked the archive contents for local paths. Repackaging the same Apple Silicon build produced the same digest. This does not establish bit-for-bit reproducibility across environments.
- The archive allowlist is `noxlet`, `LICENSE`, `INSTALL.md` and `THIRD-PARTY.txt` under one versioned directory. The notice collector uses Cargo's build messages, including build tools. Checked SQLite attribution, inherited granit-parser notices, WHATWG and Unicode terms, standard library notices and musl copyright on Linux. A missing crate license and a mismatched executable version each failed the packaging check. The separate `ponytail` skill and all project state are outside the archive.
- `sh scripts/check-package.sh` verifies the checksum and member list before extraction, checks the executable version, installs under a temporary unprivileged prefix and queues `t1` for `author`. An altered archive fails verification. Replacing and restoring a local copy preserves that task and stopped state. A renamed archive with a different version was also rejected. No worker or provider was required.

## Platform observations

- Apple Silicon: Rust 1.101.0, `aarch64-apple-darwin`. `otool -L` listed only system libiconv and libSystem. `codesign --verify` passed for the linker's ad hoc signature; no Developer ID signature or notarization. Ran the installation guide in a disposable home with spaces in its path. Built the previous `307beb6` source separately, queued one task, replaced the executable with the packaged build, queued another, then restored the earlier executable. Both tasks remained visible after rollback on schema 16. This is not a migration between released versions.
- Linux ARM64: Alpine Rust 1.96.1, `aarch64-alpine-linux-musl`, static PIE. Ran the delivered archive in a separate Alpine runtime container as UID 65534 without networking, a toolchain or mounted project state. Installation, corruption rejection, replacement and rollback passed.
- Linux x86-64: Alpine Rust 1.96.1, `x86_64-alpine-linux-musl`, static PIE, emulated on Apple Silicon. `RUST_TEST_THREADS=2 cargo test --locked --all-targets` passed 82 control-loop and 13 project tests. The packaged binary passed the same checks as ARM64 in a separate unprivileged Alpine runtime without networking. This is not a native x86-64 hardware run.

## Local artifact inventory

| Target | Archive bytes | SHA-256 |
| --- | ---: | --- |
| `aarch64-apple-darwin` | 2,814,395 | `7fcb52be9c4534c3c98d28aa47c5bc242708a6d4aa9c61e65d68de43fa889bbb` |
| `aarch64-alpine-linux-musl` | 3,116,009 | `9cb30114e19bfbcb69996ede230a71f39fc66c9af36988fab22eaac834a8382b` |
| `x86_64-alpine-linux-musl` | 3,172,888 | `f24248a58a617041bb6e19891d6c580a271e6e9a36b9a493134c4b3381fbe922` |

## Repository checks

`just check` on macOS passed formatting, Clippy, 82 control-loop tests, 13 project tests and 23 strict OpenSpec validations. Verified 66 local documentation links. Release gates remain: the roadmap checkpoints, agreement on a public host, notice and signature review and acceptance of the exact candidate by the operator.
