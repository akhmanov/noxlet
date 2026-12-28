## Why

Homebrew currently downloads more than 500 MB of build dependencies to compile a CLI available as a 3 MB release archive. Stable v0.1.0 already exists, so an earlier alpha would be a downgrade.

## What Changes

- Install verified GitHub release binaries through the existing tap. Keep Rust and compilation specific to `--HEAD`.
- Publish all three archives and matching checksums after successful version-tag builds. Mark prereleases separately.
- Refresh the tap automatically from stable releases, with a manual refresh option.

## Capabilities

### New Capabilities

- `prebuilt-distribution`: portable stable installs and release automation.

### Modified Capabilities

None archived.

## Impact

Two GitHub repositories, workflows, Homebrew formula and operator documentation. No runtime, schema, tag or current release changes.
