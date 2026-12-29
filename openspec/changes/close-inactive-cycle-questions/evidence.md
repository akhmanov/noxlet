# Closed questions verification

Base `a46653e`, local development branch. A scripted worker asked d1 and a separate task in the same discussion required d2. Before the fix, cancelling the series still produced `pending_decisions: 2` and `operator_required: true`, although the grant prohibited answering d1. The paused control was already answerable.

Verified both explicit cancellation and expiry by adjusting the deadline in stopped disposable SQLite state. Status and the pending list retained only d2; d1 showed the original question and comment, state `closed`, no answer prompt. Late answers and comments returned `cycle_closed` without additional events. An earlier report still listed d1 and the final one did not. Restart produced no additional launch. A paused series accepted an offline comment and answer, preserved after cancellation.

Reviewed grant membership by root rather than thread, transactional refusal, preserved resolved/superseded states and terminal snapshot handling. No schema or admission change. `just check` passed on macOS: formatting, Clippy, 141 control-loop and 19 project tests, 46 strict OpenSpec validations. No live models, real-time expiry wait or Linux run for this local change.
