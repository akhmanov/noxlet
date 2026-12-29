## Why

An active member can receive `stale_attempt` before its complete command reaches the supervisor. Five of five local split-frame reads failed on macOS despite the second fragment being sent within the intended read window. This can break an otherwise valid handoff.

## What Changes

Keep the listener nonblocking and make each accepted connection honor its bounded read and write timeouts. Preserve authentication, maximum frame size, one request per connection and generation fencing. Do not retry commands.

## Capabilities

### New Capabilities

- `bounded-member-frames`: receive complete authenticated requests within the existing deadline.

### Modified Capabilities

None archived.

## Impact

Local member channel and worker fixtures. No public syntax, grant or schema change.
