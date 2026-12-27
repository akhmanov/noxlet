## 1. Project entrypoint

- [x] 1.1 Establish a buildable Rust CLI with help/version, local agent workflows, architecture and repeatable checks.
- [x] 1.2 Initialize projects idempotently and discover the nearest root with isolated persistent state.
- [x] 1.3 Queue and inspect local work while stopped, including machine-readable success and error output.

## 2. Durable decisions and subscriptions

- [x] 2.1 Commit task transitions and sequenced events atomically; support filtered replay and live follow.
- [x] 2.2 Persist pending questions and accept one effective offline answer with revision checks and visible conflicts.

## 3. Execution

- [x] 3.1 Supervise a bounded local queue with a fixture worker, ownership fencing and observable outcomes.
- [x] 3.2 Support foreground and background lifecycle, pause, stop and reconciliation after interruption.
- [x] 3.3 Integrate an explicitly selected OpenCode route with validated outcomes, question handling and safe failure on exhaustion.

## 4. Acceptance

- [x] 4.1 Demonstrate the two-task offline-answer walkthrough and crash recovery on the final candidate.
- [x] 4.2 Review the delivered CLI, update availability docs and record actual adapter qualification and remaining gaps.
