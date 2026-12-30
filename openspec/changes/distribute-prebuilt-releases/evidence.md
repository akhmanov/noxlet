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

## 0.2.0 publication

The operator approved `4ecce3d523a3a4ed0192902488a45071ef25d7d5` conditional on a successful [candidate matrix](https://github.com/akhmanov/noxlet/actions/runs/52517374462) and archive verification. Several macOS jobs did not acquire a runner. One reported `stale_attempt` in a fixture handoff; the same test passed in 12 local runs from the pinned source. Only failed jobs were retried, with no change to the candidate. The final matrix passed, all three candidate archive pairs were checked and the annotated tag was pushed on that exact commit.

The [tag workflow](https://github.com/akhmanov/noxlet/actions/runs/52538079105) passed on all platforms and published [v0.2.0](https://github.com/akhmanov/noxlet/releases/tag/v0.2.0) on 2026-12-29. Verified the latest stable release, tag commit and published notes. Downloaded all six files, checked GitHub digests, sidecars, archive members, license, third-party notices and the install guide against the release revision. All six matched the candidate byte for byte. `scripts/check-package.sh` passed on the downloaded Apple Silicon archive. The Homebrew refresh is separate.

| Target | Published archive SHA-256 |
| --- | --- |
| Apple Silicon | `a690b68c2da2489ea4cc9d146a7c96de60cfb65c306c69d66d64da805aacd919` |
| Linux x86-64 musl | `653b7c1cc67b1282ae701917f502173c6ba013295e9fd5168c9a0f485df19ee2` |
| Linux ARM64 musl | `2ab6873d9df28b593bdceab59682213c641d7c8db0428e869c8944ae2e97ad88` |

## 0.3.0 local candidate

Source `1261e0ff41e146e50b65268243d1b611bd0f8158`, schema 20, 2026-12-30. These are local builds, not hosted release digests. Apple Silicon: `CARGO_NET_OFFLINE=true just package`, `sh scripts/check-package.sh`, ad hoc `codesign --verify`, embedded guide and install-text comparison passed. The executable printed 0.3.0 and SHA-256 `d90712e31c071b28f46a77acd5674e63de3b29128b70fb848ae6e77425b25747`. No Developer ID signature or notarization.

Rehearsed the explicit 19 → 20 upgrade using the published 0.2.0 Apple Silicon archive checked against the digest above. The new reader refused the stopped old queue without changing it. The upgrade preserved an unanswered approval and event history, launched no worker and was byte-idempotent on repeat. The old reader refused schema 20. Answered the old approval, delegated a separate workspace assignment to a fixture, answered its question and confirmed five generations. Restoring the stopped backup with the previous executable reproduced the original tasks, questions, log and database hash. A second fixture refused upgrade while active and retained a failed writer hold across upgrade until stopped inspection.

Built the same tracked tree in Alpine 3.24 containers with an init process, native ARM64 and emulated x86-64. Both ran `cargo test --locked --all-targets` (165 + 23 passed), `python3 scripts/package.py` and `sh scripts/check-package.sh`. Rechecked each sidecar, archive contents, install guide, musl notices, executable digest and embedded guide in clean network-disabled containers. An earlier ARM64 package installation hit a transient GCC extraction error. The initial x86-64 test interruption is recorded [here](../read-fragmented-member-requests/evidence.md#030-candidate). Hosted native builds and publication remain pending.

| Local 0.3.0 archive | SHA-256 |
| --- | --- |
| Apple Silicon | `ef70100fc5c64a0ed07206459051af3fe3095dee44d6678042025084b5f8fc1e` |
| Linux ARM64 musl | `ea0ed41659c9af69ff6575e32ae99f0837b00a012c8b469e8e55e7b8d42ddfe5` |
| Linux x86-64 musl | `41405e0f0a5ffc9af3053bc7109f984707657291c1da92d5f7739083fc16f914` |
