## Context

`scripts/package.py` already builds versioned archives for Apple Silicon and native Alpine musl on both Linux architectures. `scripts/check-package.sh` expects older human output. The public source and skill now have stable GitHub addresses.

## Goals / Non-Goals

**Goals:** Verify the checkout on pull requests and main, offer downloadable archives for main, manual and version-tag builds, and provide installation steps that work outside this repository.

**Non-goals:** A tag, a published GitHub Release, signing credentials, distribution through a package registry or changing the set of supported targets.

## Decisions

- Use one read-only workflow with pinned checkout and artifact actions. Run formatting, Clippy and strict OpenSpec checks once; run locked fixture tests on native macOS ARM64, Linux x86-64 and Linux ARM64. Use Alpine in Docker on the two native Ubuntu hosts to match the verified Rust triples and licenses.
- Build and smoke-test each archive on the same platform. Use JSON for state and queue assertions. Only upload non-PR candidates and fail on mismatched version tags. Keep the existing archive structure and checksum contract.
- Link to successful Actions runs and distinguish candidates from an accepted release. Use the hosted repository for Cargo and Skills CLI examples.

## Risks / Trade-offs

Hosted toolchains can change. Keep the lockfile, check actual binary versions, verify the installed executable and reject broken checksums. No paid workers, repository write token or publication step is needed.
