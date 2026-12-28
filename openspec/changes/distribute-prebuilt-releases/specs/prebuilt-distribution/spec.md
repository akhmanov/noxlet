## ADDED Requirements

### Requirement: Small Homebrew installation
The tap SHALL install the matching stable release binary without the Rust build dependency by default.

#### Scenario: Stable and development paths
- **WHEN** an operator selects the default formula on Apple Silicon or Linux ARM64 or x86-64
- **THEN** Homebrew verifies the matching binary and preserves notices while `--HEAD` retains a locked source build

### Requirement: Release and update boundaries
Automation SHALL publish only complete verified tag builds and advance the tap only to newer stable releases.

#### Scenario: Publication
- **WHEN** a matching version tag passes the platform matrix
- **THEN** publish its archives and checksums, marking a prerelease as such, without rewriting prior releases

#### Scenario: Incomplete or stale release
- **WHEN** an asset is missing or damaged or the latest stable version has not advanced
- **THEN** the tap does not replace the pinned version
