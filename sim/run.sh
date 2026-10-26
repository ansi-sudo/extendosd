#!/bin/sh
cd "$(dirname "$0")" || exit 1
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/extendosd-sim-target}"
export CARGO_TARGET_DIR
exec cargo run "$@"
