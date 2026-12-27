default:
    @just --list

# Prefer an isolated rustup installation when this checkout has one.
local := justfile_directory() / '.tools'
isolated := path_exists(local / 'cargo/bin/cargo')
export PATH := if isolated == 'true' { local / 'cargo/bin' + ':' + env('PATH') } else { env('PATH') }
export CARGO_HOME := if isolated == 'true' { local / 'cargo' } else { env('CARGO_HOME', home_directory() / '.cargo') }
export RUSTUP_HOME := if isolated == 'true' { local / 'rustup' } else { env('RUSTUP_HOME', home_directory() / '.rustup') }

run *args:
    cargo run --locked -- {{args}}

test:
    cargo test --locked --all-targets

lint:
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets -- -D warnings

spec:
    openspec validate --all --strict --no-interactive

check: lint test spec
