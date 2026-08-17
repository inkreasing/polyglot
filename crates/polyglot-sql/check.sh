echo "old solver"
cargo +nightly clean --workspace -p polyglot-sql
# cargo clean
cargo +nightly check
echo "new solver"
cargo +nightly clean --workspace -p polyglot-sql
# cargo clean
RUSTFLAGS="-Znext-solver=globally" cargo +nightly check
