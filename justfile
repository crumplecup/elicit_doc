default:
    just --list

# Compile with all feature combinations enabled.
check:
    cargo check --all-features

compile:
    cargo build

fmt:
    cargo fmt --all

clippy:
    cargo clippy --all-features -- -D warnings

doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps

lint: fmt clippy doc
    @echo "lint passed"

test:
    cargo test --all-features

check-all: lint test
    @echo "all checks passed"

# Full pipeline — all stages, writes CSVs to verif/coverage/
run *ARGS:
    cargo run -- run {{ARGS}}

# Regenerate only shadow reports
run-shadows *ARGS:
    cargo run -- run --only shadows {{ARGS}}

# Regenerate only impl coverage reports
run-impls *ARGS:
    cargo run -- run --only impls {{ARGS}}

# Pipeline stages (local cache in verif/cache/; snapshots in verif/snapshots/)
stage-build *ARGS:
    cargo run -- build {{ARGS}}

inventory *ARGS:
    cargo run -- inventory {{ARGS}}

extract *ARGS:
    cargo run -- extract {{ARGS}}

assess *ARGS:
    cargo run -- assess {{ARGS}}

report *ARGS:
    cargo run -- report {{ARGS}}

summarize *ARGS:
    cargo run -- summarize {{ARGS}}
