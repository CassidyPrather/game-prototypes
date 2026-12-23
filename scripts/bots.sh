#!/usr/bin/env bash
# Plays the games with bots: idle, random and careful players compared, each
# rule switched off in turn, and a difficulty table for puzzle games. What it
# checks and how a new game joins: crates/bots/src/lib.rs.
#
#   ./scripts/bots.sh             every game that has bots
#   ./scripts/bots.sh windfall    only those named, by slug
#
# Fails if any game has a flag it does not own up to.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

SLUGS=("$@")
if [ $# -eq 0 ]; then
    for manifest in games/*/Cargo.toml; do
        SLUGS+=("$(basename "$(dirname "$manifest")")")
    done
fi

status=0
missing=()
for slug in "${SLUGS[@]}"; do
    example="${slug//-/_}_bots"
    if [ ! -e "games/${slug}/examples/${example}.rs" ]; then
        missing+=("$slug")
        continue
    fi
    echo "== ${slug}"
    cargo run --quiet --profile bots -p "$slug" --example "$example" || status=1
    echo
done
[ ${#missing[@]} -eq 0 ] || echo "no bots, so nothing is known about: ${missing[*]}"
exit "$status"
