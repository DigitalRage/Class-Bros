#!/usr/bin/env bash
set -euo pipefail
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
mkdir -p ../assets/wasm
cp target/wasm32-unknown-unknown/release/class_bros_iso_engine.wasm ../assets/wasm/iso_engine.wasm
echo "Built ../assets/wasm/iso_engine.wasm"
