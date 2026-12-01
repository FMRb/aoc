#!/usr/bin/env bash
# Usage: ./new-day.sh <day>   — creates src/bin/day<N>.rs and empty data files
set -euo pipefail
cd "$(dirname "$0")"
day="${1:?usage: $0 <day>}"
bin="src/bin/day${day}.rs"
if [[ -e "$bin" ]]; then echo "$bin already exists"; exit 1; fi
mkdir -p src/bin data
sed "s/__DAY__/${day}/" template.rs > "$bin"
touch "data/${day}.input" "data/${day}.example"
echo "Created $bin, data/${day}.input, data/${day}.example"
echo "Run: cargo run --bin day${day}   Test: cargo test --bin day${day}"
