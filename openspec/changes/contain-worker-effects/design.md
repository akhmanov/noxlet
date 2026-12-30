## Context

Base b73de91 has separate working directories and stopped inspection. Its delivery and task paths disagree about admission. A timeout previously began only after durable acknowledgement.

## Goals / Non-Goals

Enforce the existing process and inspection boundaries, preserve receipt replay and independent work, and report committed facts. No sandbox, semantic matching of paraphrased requests, model-generated dashboard or hosting.

## Decisions

1. Spawn a dedicated Unix process group. Start monitoring immediately before SQLite acknowledgement, with one monotonic deadline. Kill remaining group members and check disappearance on abnormal or incomplete termination. Preserve uncertain ownership on failure; never signal an inherited group after restart.
2. Derive holds from acknowledged failed writer attempts and operator dispositions. Recheck inside serialized claim and on member submission. Preserve queued reservations and let unrelated destinations run. Keep an explicit stopped path to inspect without retry or release of a closed grant. Preserve historical errors and refuse identical autonomous replay after inspection.
3. Use task lineage, not thread membership, for addressed operator deliveries. Expose the distinction in receipts and accounting. Closed grants cannot be reopened by a message. Validate the existing database before acknowledging a repeated upgrade.
4. Read observations in a short SQLite snapshot, then render. Refresh independently of the supervisor. Keep JSON stream records independent and terminal control codes out of pipes. Update the trial guide to keep company identity and operator state outside the candidate.

## Risks / Trade-offs

Processes leaving the group, external services and content identity still require human inspection. A grant does not imply publication rights. Local holds within one queue cannot coordinate another queue. Use a single controller per workspace. Old schema 19 upgrades must preserve history. Live trials and release publication require separate authority.
