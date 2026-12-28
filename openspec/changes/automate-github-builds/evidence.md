# GitHub build verification

Base `cd812ba`, isolated macOS ARM64 worktree. The GitHub workflow uses a read-only token, pinned actions and no worker credentials. The only publication step is Actions artifact upload for non-PR runs.

- Reproduced `scripts/check-package.sh` exit 1 at the obsolete `Workers: 0` check on an otherwise working Apple Silicon archive. Replaced human-output matching with JSON checks. `just package` and `sh scripts/check-package.sh` passed on the updated archive, including the guide, queued work, corruption rejection and rollback.
- `just check` passed: formatting, Clippy, 85 control-loop and 19 project tests and 26 strict OpenSpec validations. The workflow's pinned OpenSpec invocation also ran successfully. `actionlint` 1.7.12 accepted the workflow. Executed its version guard with `v0.1.0-dev` (accepted) and `v0.1.0` (refused).
- Installed `noxlet` from the public GitHub repository using locked Cargo and a disposable prefix. Skills CLI 1.12.2 installed just `noxlet` from `akhmanov/noxlet` with `--skill noxlet -a opencode -p` in a disposable project.
- Hosted evidence is attached to each [workflow run](https://github.com/akhmanov/noxlet/actions/workflows/build.yml). Local validation is not evidence of hosted success. No release tag, notarization or GitHub Release was produced.
