## Context

`cycle.rs` stores the job, generation and state together and adds sequence, kind and time to reports. `Ui::cycle` renders both reports and live entries. On fa81eef2 plus r4 it drops unsettled generations and uses the same imperatives for both.

## Goals / Non-Goals

Let a returning reader identify repeat observations and check current need before acting. No reconstruction of missing history, new query, attempt counting, recovery recommendation or change in authority.

## Decisions

- Use existing stored report context at rendering time, including on cursor replay. Keep recorded facts even when another blocker takes precedence over a manager. Direct the reader to the matching live series rather than treating the most recent report as current.
- Render the job's recorded generation beside its state. A claim is distinct from acknowledgement; a queued job can retain a prior generation. Neither current task detail nor cumulative charges recover the recorded pair.
- JSON plus current show remains the script path. It cannot remove a misleading human instruction. Reads remain repeatable after interruption without writing events or changing reservations.

## Risks / Trade-offs

- A shared renderer could mute live instructions. Contrast settled replay with current recovering and held cases in isolated fixtures.
- A plausible wording can contradict state. Before freeze compare guide, rendered identity, stored JSON and live outcome, including a queued positive-generation neighbor. Stop if the baseline stale imperative cannot be demonstrated.
