# Working on Noxlet

This is the standalone Noxlet repository. Answer in the user's language; write code, public docs and OpenSpec artifacts in English. Use concise, concrete handoffs. Never assume a host project, paid account, global skill or other repository is present.

## Start here

1. Inspect `git status --short --branch` and `openspec list --json`. Use the named change, otherwise the single matching active change. Ask if ambiguous. Preserve unrelated work. For a new outcome, propose a change before implementation.
2. Read its proposal, design, deltas and tasks. Use [PRODUCT.md](PRODUCT.md) for intent and vocabulary, [ROADMAP.md](ROADMAP.md) for sequencing and [ARCHITECTURE.md](ARCHITECTURE.md) for ownership and invariants. Verify [docs/cli.md](docs/cli.md) against the binary and tests.
3. Use the local `ponytail` skill for development. Prefer the smallest complete change and existing dependencies. Add a crate when the immediate behavior justifies it. Keep a single package until isolation has a measured benefit.
4. Do not accumulate backward compatibility. Replace obsolete behavior in the same change unless the operator explicitly requires compatibility. Follow the [compatibility policy](CONTRIBUTING.md#compatibility-policy).

## Execute

- Develop Noxlet with Noxlet when a slice permits. Start with an external coordinator and a pinned controlling binary, a separate `NOXLET_HOME` and an isolated candidate. Record the member, route, calls, interventions and independently verified outcome. Keep trial credentials and transcripts out of the repository. See [the trial plan](ROADMAP.md#first-team-trial).
- Follow [CONTRIBUTING.md](CONTRIBUTING.md) for branches and setup. OpenSpec is the development backlog. Do not equate the project's OpenSpec workflow with a requirement for Noxlet users.
- Use `openspec-propose`, `openspec-explore`, `openspec-continue-change`, `openspec-apply-change` and `openspec-archive-change` as appropriate. For an implementation request work through the agreed scope, updating task checkboxes as outcomes are demonstrated. Stop for unresolved product choices or a concrete blocker; continue independent work if possible.
- Read [TESTS.md](TESTS.md) before choosing checks. Reproduce failure before a fix. Use isolated temporary state and fixture workers. Never run real agents, spend provider credits, write outside the requested project, push, merge, publish or deploy without authorization. The future product's policies do not grant development permissions.
- Review against [REVIEW.md](REVIEW.md); use `noxlet-review` for runtime and CLI changes. Run `just check`, record evidence and gaps in the active change. Report what actually works. Archive only on request after acceptance.
