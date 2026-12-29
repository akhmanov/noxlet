## Context

The operator controls collection for each supervisor lifetime. A native tool event can cover several member operations or none. A resumed session still receives a complete launch argument.

## Goals / Non-Goals

Measure those boundaries independently. Preserve ordinary report output, queue ownership and acceptance gates. Do not retain prompts, raw arguments, model thoughts, tool results, caller credentials or untrusted tool names in measurements. Do not interpret cache reads as savings.

## Decisions

- Record queue entry on creation and requeue. Pin post-compaction component bytes and queue delay with launch acknowledgement. Track repeated inline task IDs across observed generations of the same receiving job. Count bytes, not semantic equivalence.
- Aggregate authenticated operations in memory by fixed command name. Commit counters with the existing observation and validated step details, not a transaction per read. Use only reported timings and allowlisted tool categories. Incomplete streams have unknown steps. Lost measurement never proves that work did not happen.
- Read selected measurements in one snapshot using the existing report authority: root only unless pinned and current project grants agree. Scope before filtering. Keep bulk details out of default output and event streams. No fallback from a refused member request.
- Prefer local columns to a parallel log with a second ownership model. Schema 18 refuses older state. No conversion, automatic recovery or replay to collect missing data.

## Risks / Trade-offs

Queue age includes stopped and prerequisite time; clocks can regress. Repeated IDs may represent changed results. Failed work and explicit retry effort are observable, semantic rework is not. Detailed reads can exceed the existing channel limit; narrow by job and generation. Verify refusal, incomplete coverage and crash rollback with local workers.
