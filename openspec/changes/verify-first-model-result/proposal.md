## Why

After the offline walkthrough, `start` only acknowledges supervisor readiness. Copying the README's immediate `stop` interrupted an active local worker instead of returning a result. The operator also has to work out how to provision the isolated worker home.

## What Changes

- Ask the repository developer to reproduce the interruption with a fixture and correct the first-result instructions. Have the tester independently compare both versions.
- Demonstrate a single verifiable model result from a queued task with the existing CLI and an isolated provider configuration.

## Capabilities

### New Capabilities

- `first-model-result`: a documented route from offline intake to a verified result and shutdown.

### Modified Capabilities

None.

## Impact

README, CLI guidance and trial evidence. No new commands, credentials management or change to supervisor behavior.
