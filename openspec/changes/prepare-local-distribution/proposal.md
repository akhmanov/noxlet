## Why

Operators should be able to try a verified Noxlet binary without installing a Rust toolchain. Before publishing anything, maintainers need a way to build, inspect, install and replace a local candidate on each supported target.

## What Changes

- Apply the operator-selected MIT license to Noxlet's own code and preserve separate third-party notices.
- Build versioned native archives and SHA-256 checksums from locked sources for Apple Silicon and Linux musl ARM64 and x86_64.
- Verify local installation outside the checkout, replacement, rollback and offline queue operation. Document versioning and remaining release decisions.

## Capabilities

### New Capabilities

- `local-distribution`: prepare and verify local binary candidates without publishing them.

### Modified Capabilities

None.

## Impact

Package metadata, license, local packaging recipe and documentation. No release tag, registry upload, automatic download, signing credentials or runtime changes.
