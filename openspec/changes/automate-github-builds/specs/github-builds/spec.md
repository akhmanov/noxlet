## ADDED Requirements

### Requirement: GitHub verification and candidate archives
GitHub Actions SHALL check pull requests and main with offline fixture workers and produce verified build candidates for supported targets.

#### Scenario: Check a pull request
- **WHEN** a pull request targets main
- **THEN** formatting, lint, specifications and native macOS and Linux tests run without worker credentials or release permissions

#### Scenario: Download a candidate
- **WHEN** a main push, manual run or matching version tag passes checks
- **THEN** the workflow provides Apple Silicon, Linux ARM64 and Linux x86-64 archives with SHA-256 files after package verification, without publishing a release

#### Scenario: Refuse inconsistent versions
- **WHEN** the pushed version tag differs from the package version
- **THEN** the workflow refuses to upload candidates

#### Scenario: Install from the public repository
- **WHEN** a new operator follows the README
- **THEN** source and operator skill installation are possible without a local checkout of Noxlet
