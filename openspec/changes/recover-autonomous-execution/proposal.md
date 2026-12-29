## Why

[L11](../bound-autonomous-cycles/evidence.md#recovery-ledger) stopped a returning manager on a review failure, then required an operator to link a verified replacement. The parent should be able to handle a safe failure within its grant while a monitor can distinguish that work from an operator hold.

## What Changes

- Add explicit recovery grants for delegated recipients. Allow one automatic retry for a narrowly identified transient failure on a text-only child, or one keyed replacement with explicit acceptance by the delegating member.
- Preserve failed generations, classify failures separately from their effects, expose links and responsibility, and escalate unsafe or exhausted recovery.
- Keep stopped operator controls, reconciliation, cooldown and all current limits authoritative.

## Capabilities

### New Capabilities

- `delegated-recovery`: an authorized parent can recover a failed check without reissuing completed work or granting itself more capacity.

### Modified Capabilities

None archived.

## Impact

Team configuration, CLI, member channel, supervisor transitions, cycle reports, company instructions and offline fault rehearsal. No new adapter, schema reset, remote effects or real launch allowance.
