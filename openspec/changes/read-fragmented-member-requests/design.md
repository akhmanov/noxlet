## Context

The listener is nonblocking so a worker can finish without ever issuing a command. Accepted sockets may inherit that mode on macOS. A socket timeout does not block a nonblocking read: a gap can look like a stale attempt. The hosted release test also reported a stale attempt, but its transport timing was not captured.

## Goals / Non-Goals

Honor the existing 100 ms receive window and bound disconnected or silent clients. Do not relax caller validation or increase launch allowance. No automatic replay or new wire protocol.

## Decisions

Explicitly use blocking mode only on accepted sockets, with the remaining deadline as each read timeout. Avoid busy retries, asynchronous transport changes and sleeps in the supervisor. Read and authenticate before opening a database transaction. Keep the existing write bound.

## Risks / Trade-offs

Slow senders can occupy the monitor until the deadline. Check that the next valid call still works and that partial commands cannot create a child. Reuse existing stale-caller and lost-receipt scenarios.
