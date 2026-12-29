## Why

Stopped operator resolution can select a successful sibling while another linked check is queued. After resumption the linked check could run despite a recorded settlement. That would spend a launch and leave two incompatible chains of evidence.

## What Changes

- Refuse conflicting operator settlement while an explicitly linked replacement is outstanding. Keep the existing fallback for an unlinked failure or a failed substitute after inspection.
- Refuse stale autonomous dispatch after a recorded settlement, including persisted state from older builds.

## Capabilities

### New Capabilities

- `settlement-fence`: prevent redundant work after explicit settlement.

### Modified Capabilities

None archived.

## Impact

Stopped `cycle resolve`, queued recovery claims and their offline tests. No new action, permission, data migration or cancellation.
