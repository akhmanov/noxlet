## ADDED Requirements

### Requirement: Durable operator questions
Noxlet SHALL preserve worker questions independently of the requesting process and permit a single effective human answer while the supervisor is stopped.

#### Scenario: Work around a question
- **WHEN** task A asks a question and task B is independently eligible with one worker slot
- **THEN** A releases capacity, the question appears in `decisions` and B can complete before A is answered

#### Scenario: Competing answers
- **WHEN** two terminals submit distinct answers to the same pending decision in JSON mode while stopped
- **THEN** one answer and one `decision.resolved` event commit together, the loser exits 1 with `decision_conflict` on stderr, and restarting schedules only newly eligible work

#### Scenario: Changed task scope
- **WHEN** an answered task has changed its protected inputs before execution
- **THEN** the old answer remains visible in history and a new decision is required for the changed scope

### Requirement: Resumable committed stream
Noxlet SHALL expose ordered durable events through `events --follow` and a decision-only stream through `decisions subscribe`, using an exclusive project-local sequence cursor.

#### Scenario: Disconnect between events
- **WHEN** a consumer disconnects after processing sequence N and reconnects with `--after N --json`
- **THEN** the stream emits all matching committed events after N in sequence order and continues with live events as one JSON object per line without terminal decoration

#### Scenario: Offline answer
- **WHEN** the supervisor is down and an operator resolves a pending decision in another terminal
- **THEN** the active decision subscription receives the resolution without waiting for the supervisor to restart

#### Scenario: Unavailable cursor
- **WHEN** the requested cursor is invalid or outside the available history
- **THEN** the command reports an error instead of silently resuming at the latest event
