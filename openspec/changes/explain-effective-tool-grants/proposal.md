## Why

An operator can see project tools marked OK before the project has any execution grant. With a saved grant masked by shell settings, `doctor` instead suggests saving the same grant again. Neither diagnosis explains how to reach a valid launch.

## What Changes

- Report project tool permission only with effective project trust and a tool-enabled profile.
- Identify overriding shell settings before suggesting a persistent change. Preserve offline diagnostics and startup behavior.

## Capabilities

### New Capabilities

- `effective-tool-diagnostics`: distinguish project trust from selection of a tool profile.

### Modified Capabilities

None archived.

## Impact

`doctor` and the diagnostic output after setup, including the meaning of JSON `project_tools`. No change to grants, stored settings, adapter selection or launch policy.
