echo "old solver"
cargo +nightly clean --workspace -p polyglot-sql
# cargo clean
time rustc +nightly --crate-type=lib --edition=2018 src/lib.rs
cargo +nightly check
echo "new solver"
cargo +nightly clean --workspace -p polyglot-sql
# cargo clean
time rustc +nightly --crate-type=lib --edition=2018 -Znext-solver=globally src/lib.rs
RUSTFLAGS="-Znext-solver=globally" cargo +nightly check
