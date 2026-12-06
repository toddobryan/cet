# Everything CI runs, in CI's order, so a red build is reproducible locally.
ci: fmt clippy test docs msrv

fmt:
    cargo fmt --all --check

# Both ways: code behind a feature can leave an import unused without it.
clippy:
    cargo clippy --workspace --all-targets -- -D warnings
    cargo clippy --workspace --all-targets --all-features -- -D warnings

# nextest (`cargo install cargo-nextest --locked`) skips doctests, so they
# run separately. `--all-features` throughout, for cet's `serde` feature.
test:
    cargo nextest run --workspace --all-features
    cargo test --doc --workspace --all-features

docs:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items --all-features

# The floor Cargo.toml claims. `check`, not `test`: dev-dependencies are ours,
# not a dependent's. Both ways: a dependent may or may not turn on `serde`.
msrv:
    cargo +1.90 check -p cet -p cet-macros
    cargo +1.90 check -p cet --features serde

# Once per clone: the pre-commit hook checks formatting.
hooks:
    git config core.hooksPath .githooks
    @echo "core.hooksPath -> .githooks (pre-commit: cargo fmt --all --check)"

# Format in place, which is what the pre-commit hook tells you to run.
fmt-fix:
    cargo fmt --all
