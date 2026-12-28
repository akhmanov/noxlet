## Context

The source install already works on macOS and Alpine ARM64. The operator selected MIT. `Cargo.toml` is the version authority and `publish = false` remains in effect.

## Goals / Non-Goals

**Goals:** Give a maintainer one native build command and an operator an inspectable archive that installs without an account or elevated rights. Test the actual bytes on the target architecture.

**Non-goals:** A remote installer, automatic updates, notarization, registry publication, a stable release or a claim of bit-for-bit reproducible compiler output.

## Decisions

1. Use a small standard-library Python packaging script in the build environment. Build the locked release binary for the compiler host. Read version and dependency paths from Cargo, check the executable version, and collect dependency notices from the exact selected crates. No packaging dependencies in the CLI.
2. Package only the executable, local install guide, Noxlet license and notices in one version-and-target directory. Use predictable names and normalized archive metadata. Write a matching SHA-256 file for each archive. Never archive a source tree, configuration, local state or worker home.
3. Use disposable Alpine containers for each Linux architecture and a separate clean runtime check. Build Apple Silicon locally. Verify checksums before extraction, offline init, routing, task inspection, replacement and rollback in an isolated prefix. Keep development versions explicit. Use a local archive first; a later release host is an operator decision.

## Risks / Trade-offs

Target support depends on the actual binary and system libraries, not just compilation. A local checksum detects corruption, not provenance. Fail packaging on unsupported hosts or missing crate notices. Verify a damaged copy is rejected. Do not start a provider or touch the overnight project's state.
