# Slotcheck

Small offline Python 3.10+ project for a Noxlet operator trial. Find the first free meeting slot in a single working day. Times are integer minutes from midnight. Meetings and the working window are half-open intervals. Touching meetings do not overlap. The input may be unsorted, overlap or extend outside the working window.

The API is `first_free(start, end, duration, busy)`. Return the earliest start or `None`. Reject invalid windows, nonpositive durations and reversed or empty busy intervals with `ValueError`. All endpoints must be between 0 and 1440. Leave `busy` unchanged.

Operator decision: allow starts at any integer minute. Do not round to a grid. `busy` is a list or tuple of list/tuple pairs. Endpoints and duration must be exact Python integers, excluding booleans. Validate every pair before searching, even if an earlier gap is available.

Run from this directory without dependencies or a provider account:

```sh
python3 -B -m unittest -v
python3 -B -c 'from slotcheck import first_free; print(first_free(540, 600, 30, [(540, 547)]))'
```

The example returns `547` (09:07). The tests include 7,776 comparisons against a minute-by-minute search over a small window.

## Historical operator trial · 2026-12-27

This describes an earlier binary. For current team configuration, see [the YAML example](../team/noxlet.yaml).

The operator supplied the project brief, tests and a one-search mission using the `checked` workflow. Noxlet used OpenCode 2.5.1 with `niner/cx/gpt-6-luna`, lead mode and the no-tools profile. The mission asked about time granularity. An offline comment left the decision pending; the explicit answer selected any integer minute. After restart the analyst supplied a sorting and scanning algorithm. Review accepted it but noted unclear input validation.

The operator then queued a second reviewed task with precise input rules and requested Python source as evidence. The analyst supplied the function and a separate reviewer approved it without rework. The operator inspected and saved the source, verified it against the approved evidence, and ran the tests. The agents did not write files or execute tests.

The mission described its task as asking the question, not delivering the algorithm. Its one-search budget ended there. The second task required manual intake. `done` in this trial certifies an approved text result, not a tested project on disk.
