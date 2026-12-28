## Why

GitHub is now the primary host. The public README still assumes a sibling checkout, and local packaging can silently fall behind changes to CLI output.

## What Changes

- Document GitHub source and skill installation, and how to obtain verified candidate archives.
- Run checks on pull requests and main, and build tested native macOS and Linux archives on demand or on matching version tags.
- Verify packaged behavior through the stable JSON interface.

## Capabilities

### New Capabilities

- `github-builds`: repeatable public checks and downloadable build candidates.

### Modified Capabilities

None archived.

## Impact

GitHub Actions, packaging smoke checks and public documentation. No automatic release publication, signing, version change or provider calls.
