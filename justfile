# Everything CI runs, in CI's order, so a red build is reproducible locally.
# No `msrv`: the floor (Cargo.toml) equals the pinned toolchain, so the
# pinned jobs already check it. Add it back once the pin moves past 1.100.
ci: fmt clippy test docs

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

# Once per clone: the pre-commit hook checks formatting.
hooks:
    git config core.hooksPath .githooks
    @echo "core.hooksPath -> .githooks (pre-commit: cargo fmt --all --check)"

# Format in place, which is what the pre-commit hook tells you to run.
fmt-fix:
    cargo fmt --all
