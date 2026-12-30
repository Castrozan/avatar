set -eu
find . -type f -exec touch {} +
cp Cargo.lock replay/spoken-lines/Cargo.lock
built="$REPLAY_CACHE/$(basename "$PWD")"
CARGO_TARGET_DIR="$built" cargo build --offline --quiet --manifest-path replay/spoken-lines/Cargo.toml
cp "$built/debug/spoken-lines" spoken-lines
