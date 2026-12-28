# Homebrew installation

Base `2882bb2`. Published the separate [tap](https://github.com/akhmanov/homebrew-tap) with the HEAD formula, offline test and clean Apple Silicon job. The formula uses `main` and a build-only Rust dependency, with no packaged model or credentials.

- Confirmed public Git access to tap commit `9c5b2e9`. Ruby syntax and actionlint passed. Local Homebrew 7 loaded the HEAD spec, source URL, `main` branch, Rust dependency and fetch block. Direct local assertion harness setup lacked minitest; it is not an installation test.
- [macOS installation run](https://github.com/akhmanov/homebrew-tap/actions/runs/52338568690) passed on Apple Silicon. `brew install --HEAD akhmanov/tap/noxlet` built `HEAD-ff4140e` in 67 seconds, `noxlet --version` reported `0.1.0-dev`, and `brew test --HEAD akhmanov/tap/noxlet` verified the embedded guide and a queued assignment for `writer` without a provider.
- `just check` on macOS: formatting, Clippy, 104 tests and 27 strict OpenSpec validations passed. Previous [Noxlet build](https://github.com/akhmanov/noxlet/actions/runs/52337282023) produced both Linux artifacts; independently downloaded the ARM64 and x86-64 archives and verified their SHA-256 files and four expected members.
