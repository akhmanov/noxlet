## 1. Reproduce and expose disposition

- [ ] 1.1 Add failing CLI cases for L12 acceptance, unaccepted substitutions and isolated member views in `tests/recovery/mod.rs`.
- [ ] 1.2 Join exact accepted generations to visible task rows and status totals in `src/store.rs`, `src/supervisor.rs` and `src/member.rs`. Render the subset and links in `src/ui.rs`.

## 2. Verify

- [ ] 2.1 Verify stopped operator settlement, mixed outcomes and scope using real SQLite fixtures. Update `docs/cli.md` and record `just check` results and gaps.
