# Effective grant diagnostics

Base `9922dab`, macOS, disposable project, isolated HOME and fixture executable. `NOXLET_PROFILE=trusted` without trust produced both “Missing Project trust” and “OK Project tools”. JSON `project_tools` was true although `start --json` refused with `untrusted_project`. A saved project-tools grant masked by `NOXLET_PROFILE=no-tools` or `NOXLET_TRUSTED_PROJECT` instead recommended saving the same grant again.

`operator::doctor_explains_effective_project_tools_without_changing_trust` failed on the original JSON flag and passed after the change. It checks matching and mismatched paths, both profiles, invalid profile refusal, no state creation on the untrusted path, and the original saved grant after removing overrides. Reviewed `grant`, `tools_enabled`, `authorize` and `doctor` together: the read path now requires both permissions, while startup logic and saved state are unchanged.

Three targeted checks passed. The first `just check` timed out in a separate collaboration restart test during a concurrent isolated build. That test and the unchanged full suite passed on an independent rerun: formatting, Clippy, 138 control-loop tests, 19 project tests and 44 strict OpenSpec validations. The timing failure's cause is unconfirmed. No provider, interactive TTY or Linux run for this change.
