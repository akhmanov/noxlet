## Context

GitHub hosts the source. Development Actions artifacts expire, so they cannot be stable formula URLs.

## Goals / Non-Goals

**Goals:** A fully qualified one-command install and repeatable functional test on Apple Silicon.

**Non-goals:** A stable formula, Homebrew core submission, binary bottles or replacement of a manually installed executable.

## Decisions

Keep the formula in the approved public tap. Reference the `main` branch explicitly. Use Homebrew's Rust build dependency and locked Cargo installation helper. On a clean runner, use the public tap name to install, then operate an offline queue in a temporary home. Document the HEAD upgrade flag.

## Risks / Trade-offs

HEAD moves; record what was tested and identify it as a development build. Source compilation takes longer than a bottle. Inspect `PATH` when a separate installation already exists.
