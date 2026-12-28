## Context

Use the frozen `0c80ba0` controller and the installed OpenCode 2.5.1 CLI. A Noxlet launch may involve multiple adapter steps. Reported token fields and cache counters are not an invoice.

## Goals / Non-Goals

**Goals:** Identify avoidable work for the current route. Use identical input where possible and verify the semantic result in every case.

**Non-goals:** A general benchmark service, paid cost forecasts, implicit role routing or changing runtime limits.

## Decisions

- Use one Sol route without explicit effort, sequential launches, a disposable fixture, separate worker home, and at most 18 model launches. Run an offline rehearsal first. Use a short deterministic extraction and a two-step derivation with verifiable intermediate and final answers.
- Count UTF-8 bytes at the CLI boundary, adapter step finishes, tool events, reported input/output/cache and wall time separately. Compare the same wrapped prompt against a minimal equivalent request, not just two unrelated usage totals. Capture no provider credentials, raw events, session IDs or private reasoning in retained results.
- Use published CLI flags, a temporary forwarding executable and fixture configuration. Keep native discovery separate from the Noxlet catalog. Compare tool availability to one actual read. Compare persistent reuse against a fresh second task, not a different first task.
- For predictable work compare a delegate-and-resume path against explicit operator dependencies. Require the same intermediate and final facts. Count operator submissions separately; do not call reduced operator involvement a free saving.

## Risks / Trade-offs

- Caches and model variation confound single samples. Report counters separately, label small differences and do not infer a price. Never silently substitute missing values or retry a failed case.
- Same-user execution is trusted. Use only a synthetic input file and isolated configuration, bound worker turns, stop the supervisor and clean temporary state. Stop live work on throttling or uncertain process exit.
