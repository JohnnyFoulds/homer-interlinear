#!/usr/bin/env bash
# One-command spike rebuild: sources -> build/spike.sqlite with word links imported (A8).
set -euo pipefail
cd "$(dirname "$0")/../.."
source /Volumes/Developer/rust/env.sh 2>/dev/null || true
cargo run -q --release -p spike --bin spike_build > build/reports/build-summary.json
cargo run -q --release -p spike --bin links -- export
for run in claude eflomal-union; do
  [ -d "build/links/$run" ] && cargo run -q --release -p spike --bin links -- import "${run%-union}" "build/links/$run"
done
echo "rebuilt build/spike.sqlite"
