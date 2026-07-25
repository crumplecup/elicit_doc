# Cursor's sandbox intercepts execve so rustup shims see argv[0]="cursor" and
# break.  Point directly at the real toolchain binaries when available so that
# cargo and rustc are both the stable release — not the sandbox intercept.
# We also clear CARGO_TARGET_DIR so builds use the workspace target/ directory
# rather than the sandbox's shared cache (which may contain artifacts compiled
# by a different rustc and trigger "incompatible version" link errors).
cargo := if path_exists(home_directory() / ".rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/cargo") == "true" {
    home_directory() / ".rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/cargo"
} else {
    "cargo"
}

rustc := if path_exists(home_directory() / ".rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustc") == "true" {
    home_directory() / ".rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustc"
} else {
    "rustc"
}

export RUSTC := rustc
export CARGO_TARGET_DIR := justfile_directory() / "target"

default:
    just --list

# Compile with all feature combinations enabled.
check:
    {{cargo}} check --all-features

compile:
    {{cargo}} build

# Install release binary to ~/.cargo/bin for use from other repos
install:
    {{cargo}} build --release --bin elicit_doc
    install -Dm755 {{justfile_directory()}}/target/release/elicit_doc {{home_directory()}}/.cargo/bin/elicit_doc
    rm -rf {{home_directory()}}/.elicit_doc/_seeds
    cp -a {{justfile_directory()}}/seeds {{home_directory()}}/.elicit_doc/_seeds

fmt:
    {{cargo}} fmt --all

clippy:
    {{cargo}} clippy --all-features -- -D warnings

doc:
    RUSTDOCFLAGS="-D warnings" {{cargo}} doc --all-features --no-deps

lint: fmt clippy doc
    @echo "lint passed"

test:
    {{cargo}} test --all-features

check-all: lint test
    @echo "all checks passed"

# Full pipeline — all stages; artifacts land in ~/.elicit_doc/{project}/
run *ARGS:
    {{cargo}} run -- run {{ARGS}}

# Regenerate only shadow reports
run-shadows *ARGS:
    {{cargo}} run -- run --only shadows {{ARGS}}

# Regenerate only impl coverage reports
run-impls *ARGS:
    {{cargo}} run -- run --only impls {{ARGS}}

# Pipeline stages (local store under ~/.elicit_doc/{project}/)
stage-build *ARGS:
    {{cargo}} run -- build {{ARGS}}

inventory *ARGS:
    {{cargo}} run -- inventory {{ARGS}}

extract *ARGS:
    {{cargo}} run -- extract {{ARGS}}

assess *ARGS:
    {{cargo}} run -- assess {{ARGS}}

report *ARGS:
    {{cargo}} run -- report {{ARGS}}

summarize *ARGS:
    {{cargo}} run -- summarize {{ARGS}}

# View a report from the project store (stdout for piping)
view PATH:
    {{cargo}} run -- view {{PATH}}

# List artifact store contents (includes cache and JSON intermediates)
ls *ARGS:
    {{cargo}} run -- ls {{ARGS}}

# List actionable checklists and summaries only
reports *ARGS:
    {{cargo}} run -- reports {{ARGS}}

# Remove project artifact store (add --all to wipe every project)
clean *ARGS:
    {{cargo}} run -- clean {{ARGS}}

# Regenerate tracing instrument quality reports
quality-tracing *ARGS:
    {{cargo}} run -- quality tracing {{ARGS}}

# Apply #[instrument] from tracing-instrument.checklist.md
quality-tracing-apply *ARGS:
    {{cargo}} run -- quality tracing --apply {{ARGS}}

# Regenerate derive-pattern quality reports
quality-derives *ARGS:
    {{cargo}} run -- quality derives {{ARGS}}

# Regenerate panic-source quality reports
quality-panics *ARGS:
    {{cargo}} run -- quality panics {{ARGS}}

# Regenerate antipattern probe quality reports
quality-antipatterns *ARGS:
    {{cargo}} run -- quality antipatterns {{ARGS}}

# Regenerate allow-attribute quality reports
quality-allows *ARGS:
    {{cargo}} run -- quality allows {{ARGS}}

# Run every quality heuristic and write quality-report.md
quality-all *ARGS:
    {{cargo}} run -- quality all {{ARGS}}

# Regenerate modularity quality reports (large files and functions)
quality-modularity *ARGS:
    {{cargo}} run -- quality modularity {{ARGS}}

# Regenerate error-site intermediate inventory
quality-error-sites *ARGS:
    {{cargo}} run -- quality error-sites {{ARGS}}
