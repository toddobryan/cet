# Everything CI runs, in CI's order, so a red build is reproducible locally.
ci: fmt clippy test docs msrv

fmt:
    cargo fmt --all --check

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# nextest (`cargo install cargo-nextest --locked`) skips doctests, so they
# run separately.
test:
    cargo nextest run --workspace
    cargo test --doc --workspace

docs:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items

# The floor Cargo.toml claims. `check`, not `test`: dev-dependencies are ours,
# not a dependent's.
msrv:
    cargo +1.90 check -p cet -p cet-macros

# Once per clone: the pre-commit hook checks formatting.
hooks:
    git config core.hooksPath .githooks
    @echo "core.hooksPath -> .githooks (pre-commit: cargo fmt --all --check)"

# Format in place, which is what the pre-commit hook tells you to run.
fmt-fix:
    cargo fmt --all
