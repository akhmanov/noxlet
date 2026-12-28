# YAML-only runtime verification

Working tree on `change/remove-legacy-runtime`, base `3e8548c` with preceding uncommitted changes. macOS, isolated temporary projects and local fixture processes only.

- `just check`: rustfmt, Clippy with warnings denied, 52 control-loop tests, 11 project tests and 11 strict OpenSpec validations passed. `git diff --check` passed.
- Offline smoke with `target/debug/noxlet`: initialized the starter team, inspected the coordinator and brief workflow, queued a handoff, added a goal, repeated initialization and inspected backlog and report. SQLite reported version 13 and no foreign key violations.
- The obsolete-command test initially accepted `init --legacy`. The current CLI rejects obsolete flags, commands, profiles and root markers. A nonempty version-zero database and versions 2 and 12 remained byte-identical across rejected `init`, `status` and `stop`. A future version was refused as well.

## Runtime review

Traced a fixed-workflow goal through planning, an offline-capable decision, prerequisite blocking, two ordered handoffs, assessment and usage reporting. An invalid higher-priority plan left no partial tasks. The reopened-cycle test rejected an in-flight stale plan. Tests also cover manual, supervised and autonomous modes, temporary assignments, scheduled wakeup, session reuse, competing answers, event replay, stale attempts, provisional success followed by process failure, cooldown and stopped recovery by exact generation or round.

Review reproduced and fixed three failures: a revoked member inheriting the grant of a same-named role, reopening a goal stranding an ambiguous generation, and separate members bypassing the shared role limit. The handoff test now waits for both tasks; independent work may finish while another task waits for input.

## Limits

Older supervisors require their original binary to stop. Older databases require a separate fresh state directory. No conversion was attempted. Live provider behavior, billing, Linux and the historical finance trial were not tested. No external model sessions were used for verification.
