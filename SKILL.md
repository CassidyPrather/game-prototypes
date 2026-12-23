---
name: game-prototypes
description: Cassidy's small game prototypes behind one menu — Rust + macroquad, wasm, static deploy
---

# game-prototypes

Small game prototypes in Rust and macroquad, built to wasm and served as a static page. Each is its own crate, `games/<slug>/`, and is played alone at `?game=<slug>`. The root crate is a menu of them all. Code is AGPL-3.0-or-later.

Read `docs/<GAME>.md` before changing a game: its rules, where its code is, and what must stay true. It wins over this file where they differ. `docs/NEW_GAME.md` is how to wire a new one in, or start a big one elsewhere.

## Words and teaching

**Onboard the player.** An earlier version of this guide asked for none; that
is revoked. A game with rules a player cannot guess needs a way to learn
them: a short how to play before the first game, or notes as things come up.
Keep it to one idea at a time, acted out rather than explained, skippable,
and easy to find again.

No text in the HUD (Amoeba and Lantern Line excepted, see above). A title and
a how to play may use words, few of them. If the HUD needs to say something, say it with a shape
the world already uses, a colour, or a key cap with one character on it.
Sand Nomad keeps to this with runes, emotes, tally marks and a burden jar. The
menu bends this once, for the names on its cards, because a shelf of unnamed
pictures stops being a menu; everything else there is drawn.

## Taste

Cassidy's opinions are written down at https://wirenook.net, and that is
the source of truth for what these games should be like — not guesses from
this code, and not generic genre wisdom. Hundreds of reviews (games, board
games, books, visual novels), essays, and a style guide. Before settling a
question of taste — what would be fun, what would feel cheap, what it should
look like — read there, and cite the post you are leaning on.

- https://wirenook.net/llms.txt — the map, written for agents.
- https://wirenook.net/blog/index.json — every post's full text in one
  request. Reviews are gathered at https://wirenook.net/blog/tags/review/.
- For game design specifically: "Agency vs. Replayability" and "Rapid
  prototyping is cool" on the blog.
- https://wirenook.net/style/ — the visual style the menu wears.
- Or the site's source: CassidyPrather/cassidyprather.github.io,
  `content/blog/` (Markdown).

Each game also gets a **reflection** — a wirenook.net blog post on what it
was trying to do and what came of it, at
`https://wirenook.net/blog/reflections/<slug>/`. The website owns them; this
repo only links (the README's Reflections table). Once a game's reflection
exists, it is the best statement of that game's intent: read it before
changing the game's direction.

## Where things are

- `games/<slug>/`: `src/lib.rs` is the pure, tested library. `src/frontend.rs` is the private macroquad half and exports only `Game` and `emblem`. `src/main.rs` runs it alone. One game never depends on another.
- `crates/game-shell/`: the `Game` trait, `play` (the standalone loop), `ui` (the letterboxed 800x600 `Frame`: positions are pixels, sizes are frame units), `iris` and `back`.
- `crates/bots/`: the checks. `crates/pcm/`: samples to WAV bytes, and the offline `Mixer` for headroom tests. `crates/wnrpg-*`: the tactics framework under Lantern Line (`docs/WNRPG.md`).
- `crates/git-version/`: the version string. What depends on it rebuilds after every commit, so only the menu and Space Trucking do.
- `games/kitchen-garden/src/cooking/`: a reusable cooking module (`docs/COOKING.md`).
- `src/`: the menu. `shell.rs` is its state and `GameId`, `games.rs` the two matches that wire a game in, `shell/sfx.rs` its sounds. `GameId::delisted` hides a game until a key is pressed against an end `MASHES` times.
- `web/index.html`: picks the wasm, from its own table of slugs. A test checks the table.
- `CREDITS.md`, and `docs/`: `GETTING_STARTED.md` (frameworks and asset sources), `DEPLOYING.md`, `CLOUD_SETUP.md`.

## Commands

```bash
cargo run -p windfall                  # play one, by slug (Lantern Line: from the repo root)
cargo run                              # the menu, with all of them
cargo test -p windfall                 # test one
./scripts/bots.sh windfall             # play it with bots; no slug means every game
./scripts/build-web.sh windfall        # wasm -> dist/web/; no slug means everything
python3 -m http.server --directory dist/web 8080    # then /?game=windfall
./scripts/pack-web.py windfall         # ...or one file for a phone
# what CI runs
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy --workspace --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace --all-features
```

The web build needs `rustup target add wasm32-unknown-unknown`, and uses `wasm-opt` if it is on PATH. Native Linux builds need `libasound2-dev`. A push to `main` deploys. Each game's own tools are in its doc.

## Code rules

- **The library half is deterministic.** A seed and inputs go in, one fixed tick or one command at a time. State comes out for drawing, and `Cue`s for sound: what happened and how hard, never what it should sound like. It never reads a clock, macroquad or outside randomness. Anything that imports macroquad panics under `cargo test`, so logic worth testing lives here.
- **The picture comes from the rules.** Previews, forecasts and highlights call the rules' own functions, and drawing and hit-testing share one layout.
- **Draw through `ui::Frame`.** Amoeba (its phone layout) and Lantern Line (its own `Viewport`) do not. A game with a camera wraps a `Frame`.
- **An animation never holds up a press.**
- **Every asset gets a `CREDITS.md` line at intake:** source, author, license, URL. CC0 first.
- **CI enforces wasm budgets,** `MAX_GAME_WASM_BYTES` for each game and `MAX_WASM_BYTES` for the menu. If a change blows one, shrink it or raise the budget with a comment saying why.
- **Sound.** Browsers stay silent until a real press, so nothing may need to be heard before one. macroquad cannot change pitch, so each pitch is its own buffer. The browser reports a sound it cannot decode by never calling back, which hangs the loader on a black screen: test WAV headers, and skip a sample that fails, as Windfall does.
- **Load order in `web/index.html` matters.** It says why.
- The slug never changes once published. wirenook.net/games is the public list, kept in the site's repository, and has to agree with the menu.
