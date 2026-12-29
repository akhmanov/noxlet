# Prebuilt release verification

Base `263e624` is already tagged and published as [v0.1.0](https://github.com/akhmanov/noxlet/releases/tag/v0.1.0). Used the existing assets instead of issuing an earlier prerelease. No tag or published release was changed.

- Downloaded all three v0.1.0 archives and sidecars. `shasum -a 256 -c` verified all three. Apple Silicon: 2,932,528 bytes, `scripts/check-package.sh` passed including offline intake, corruption rejection and rollback. Linux: verified the version and embedded guide in network-disabled Alpine containers on ARM64 and emulated x86-64.
- The old Homebrew formula resolved only HEAD and required Rust. Local Homebrew loaded the new stable URL and digest with no formula dependencies; HEAD still points at `main` and selects Rust. The [tap workflow](https://github.com/akhmanov/homebrew-tap/actions/runs/52362469105) exercises installation and the offline test on hosted machines.
- The tap refresh script verified public Release API digests and sidecars. A simulated older formula upgraded to the exact pinned formula; an identical version was a no-op. Missing assets, bad digests, changed same-version hashes, downgrades and prereleases were rejected. Scheduled updates use only the tap repository's token and require all installation jobs to pass.
- `actionlint` 1.7.12 passed on both workflows. Exercised the release shell step with a stubbed publish command, real stable assets and a renamed prerelease set: six files selected, prerelease flags only for the suffix, missing and damaged archives refused. Actual tag publication and an automatic version-bump commit remain untested until a new release is approved.
- `just check` passed on macOS: format, Clippy, 91 control-loop and 19 project tests and 30 strict OpenSpec validations. No model calls or changes to the operator's installed executables.

## 0.2.0 release candidate

Working tree on `8be3c9e`, 2026-12-29. `just check` passed with 150 Rust tests and 41 strict OpenSpec validations. `just package` produced a local Apple Silicon archive (SHA-256 `6e288743fad0f8b874a70b2ef00c5f27c57650a98135d2cbbac40b9c8f4abe26`). `scripts/check-package.sh`, `codesign --verify` (ad hoc), version and bundled notice checks passed. Hosted builds have their own digests. No Developer ID signature or notarization.

Verified the published 0.1.0 Apple Silicon archive against its sidecar. In a disposable project its starter created a queued task on schema 16. The 0.2.0 archive refused the old database with `unsupported_schema` and refused the old starter's text-only outbound permissions with `invalid_config`. Updated the packaged upgrade instructions and repeated the rehearsal. After removing that permissions line and switching to a fresh home, validation, doctor and offline intake succeeded. Restoring the original YAML, binary and home returned the original queue and the database hash was unchanged.
