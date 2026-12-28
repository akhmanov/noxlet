# Verification

Run `just check` for a final candidate. It checks formatting, Clippy, tests and strict OpenSpec validation. During development, run the shortest test that can disprove the changed guarantee. A clean bootstrap with no runtime tests is not evidence that the planned loop works.

`just test` defaults to four parallel scenarios to limit simultaneous process launches. Set `RUST_TEST_THREADS` to override this. Each race test still starts its own competing clients.

| Changed boundary | Verify with |
| --- | --- |
| Rule or transition | Table-driven Rust tests with explicit inputs, including refusal and limits. |
| SQLite, claims, schema refusal | Real temporary database with independent connections; reopen after rollback, race or interrupted write. Compare incompatible state before and after refusal. |
| CLI contract | Spawn the compiled binary in an isolated project with a fresh `NOXLET_HOME`. Assert stdout, stderr, exit, persisted effects and machine parsing. |
| Subscription | Commit during reconnect; replay after the last processed sequence. Include identical timestamps, filtered gaps and an offline writer. |
| Supervisor / adapter | Use a controllable local executable that can ask, fail, throttle, hang or exit after provisional success. Exercise process ownership and restart, not just parsing. |
| Policy / external effect | Denial and stale approval must prevent dispatch. Reconcile a lost acknowledgement with an external receipt before another attempt. |

Prefer ready signals, barriers and controlled time to sleeps. Bound all waits. Clean up children and owned paths even after failure. Tests must not read personal credentials, modify global skills or contact providers by default. Keep real OpenCode checks opt-in, using an isolated home and explicit model; record version and capability gaps. Never treat a skipped check as passing evidence.

Record command, outcome, relevant candidate revision or working diff and gaps in the owning change's `evidence.md`. Test executable behavior, not Markdown, prompts, filenames or the wording of instructions.
