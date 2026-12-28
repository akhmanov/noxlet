## Context

The main repository already tests and packages native archives. The separate tap has only a HEAD formula. The published v0.1.0 tag points to `263e624` and contains all six assets.

## Goals / Non-Goals

**Goals:** Stable installation without Rust, whole-set verification before publication, and automatic stable upgrades without cross-repository credentials.

**Non-goals:** A new version, rebuilding existing assets, signing, Homebrew core or changing the user's existing installations.

## Decisions

- Pin the formula to platform URLs and SHA-256 values, install the executable and notices, and scope the Rust dependency to HEAD. Require Apple Silicon for the prebuilt macOS package.
- Only a pushed version tag with successful checks and a complete verified matrix can publish. Use the publishing job's repository token and a draft-to-published upload. Reject overwrites. Mark version suffixes as prereleases.
- The tap reads GitHub's latest stable release daily or on demand. Check exact asset names and hashes, refuse downgrades and changed bytes for a pinned version, and commit only the formula with the tap's own token. Verify installs in CI.

## Risks / Trade-offs

The tap may trail publication until its next refresh. Homebrew checks integrity but this is not signing. Retain the old manual binary and explain PATH precedence and switching from HEAD.
