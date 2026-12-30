# Loopback frame verification

Local branch based on `b121b64`, macOS. A fixture held an authenticated member attempt open. Sending the prefix and then the rest of a valid status frame 85 ms later produced `stale_attempt` five times in five trials. The added integration case detected a premature reply to the prefix (`peek` returned one byte) before the complete delegation command was sent.

The accepted stream now explicitly uses blocking mode with the remaining receive deadline. The listener remains nonblocking. An incomplete frame timed out without adding work, then a split delegation produced exactly one child. Existing forged-secret, changed-revision, lost-receipt and project-writer tests passed. Reviewed framing before transaction acquisition, post-read deadline, worker completion check, caller validation and response write bound. No automatic retry or persistent credentials.

`just check`: formatting and Clippy passed, 139 control-loop and 19 project tests passed, 45 OpenSpec items passed strict validation. No real agents or remote execution for this branch. The separate [macOS release job](https://github.com/akhmanov/noxlet/actions/runs/52517374462/job/162528330757) reported `stale_attempt` in a handoff, but did not capture transport timing. Twelve isolated reruns of that recovery case passed locally on the original release revision. The split-frame issue is independently reproducible; causation of the hosted failure is unknown.

## 0.3.0 candidate

The emulated Alpine x86-64 run on `1faea71` returned `EINTR` from the test's `peek` before the second fragment. An interrupted read supplies neither bytes nor a definitive timeout. `1261e0f` retries the test probe within its original 85 ms observation window and interrupted server reads within the original 100 ms frame deadline. The server still rejects incomplete, late or oversized frames. Only the test interruption was observed directly. The focused case passed in the full macOS candidate suite.
