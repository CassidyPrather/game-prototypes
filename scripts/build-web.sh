#!/usr/bin/env bash
# Assembles the static site into dist/web/: the menu's wasm, holding every
# prototype, and one wasm per prototype for ?game=<slug>.
# CI runs this same script, so it stays the single source of truth for layout.
#
#   ./scripts/build-web.sh             everything
#   ./scripts/build-web.sh windfall    only those named, by slug; the menu is
#                                      game-prototypes
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

OUT="dist/web"

# Each package's one binary has the package's name, and a prototype's is its
# slug, which is also its directory in games/.
if [ $# -gt 0 ]; then
    BINS=("$@")
else
    BINS=(game-prototypes)
    for manifest in games/*/Cargo.toml; do
        BINS+=("$(basename "$(dirname "$manifest")")")
    done
fi

cargo build --release --target wasm32-unknown-unknown "${BINS[@]/#/--package=}"

rm -rf "$OUT"
mkdir -p "$OUT"
cp web/* "$OUT/"
for bin in "${BINS[@]}"; do
    cp "target/wasm32-unknown-unknown/release/${bin}.wasm" "$OUT/"
done
# Lantern Line fetches its baked sounds at runtime rather than compiling
# them in, so they sit beside the page at the same path as in the repo.
mkdir -p "$OUT/assets/wnrpg"
cp -r assets/wnrpg/sfx "$OUT/assets/wnrpg/"
# Ship in a Bottle fetches everything: the ship, the cast, the inks, the fonts
# and the sounds. Only what it is made from stays behind.
mkdir -p "$OUT/assets/submarine"
cp -r assets/submarine/{ship.json,ship.bin,palettes.json,cast,fonts,sfx} "$OUT/assets/submarine/"

# Cache-bust every asset reference with the commit hash. The filenames never
# change across deploys, so without this a browser (and Pages' ~10 minute
# cache) happily keeps serving last week's game after a deploy; with it,
# every deploy is a fresh URL and a plain reload gets the new build.
STAMP=$(git rev-parse --short HEAD 2>/dev/null || date +%s)
sed -i.bak \
    -e "s|src=\"gl.js\"|src=\"gl.js?v=${STAMP}\"|" \
    -e "s|src=\"audio.js\"|src=\"audio.js?v=${STAMP}\"|" \
    -e "s|src=\"sapp_jsutils.js\"|src=\"sapp_jsutils.js?v=${STAMP}\"|" \
    -e "s|src=\"quad-storage.js\"|src=\"quad-storage.js?v=${STAMP}\"|" \
    -e "s|const STAMP = \"dev\"|const STAMP = \"${STAMP}\"|" \
    "$OUT/index.html"
rm -f "$OUT/index.html.bak"
[ "$(grep -c "${STAMP}" "$OUT/index.html")" -eq 5 ] || {
    echo "cache-bust stamp failed to apply; index.html references changed?" >&2
    exit 1
}

# rustc's wasm32-unknown-unknown baseline emits these six post-MVP features
# (`rustc --print cfg --target wasm32-unknown-unknown` lists them). wasm-opt
# only enables them by default in newer binaryen, and refuses to validate its
# input without them — so name them explicitly and work with any version.
WASM_FEATURES=(
    --enable-bulk-memory
    --enable-multivalue
    --enable-mutable-globals
    --enable-nontrapping-float-to-int
    --enable-reference-types
    --enable-sign-ext
)

if ! command -v wasm-opt >/dev/null 2>&1; then
    # binaryen provides wasm-opt; CI always runs it, so this only costs you locally
    echo "wasm-opt not found; shipping unoptimized wasm"
fi
for bin in "${BINS[@]}"; do
    wasm="${OUT}/${bin}.wasm"
    before=$(wc -c <"$wasm")
    if command -v wasm-opt >/dev/null 2>&1; then
        wasm-opt -Oz --strip-debug --strip-producers "${WASM_FEATURES[@]}" "$wasm" -o "$wasm"
    fi
    echo "${bin}.wasm: ${before} -> $(wc -c <"$wasm") bytes"
done

echo "Bundle ready in ${OUT}/"
echo "Serve locally: python3 -m http.server --directory ${OUT} 8080"
echo "The menu is at /, and one prototype at /?game=<slug>"
