# Starting a new game

This page replaces Cassidy's old `game-template` repository. There is no
template anymore. A new game either moves in here as one more prototype, or
starts as its own repository from a copy of this one, which it then guts.
Either way there is one copy of the shared code to keep up to date, and it is
this one.

## Small or big?

**Small** games live here. Most ideas start small, and it's the default:

- it fits the shared shape: macroquad, wasm, and a sim that is a pure
  library;
- it doesn't need a URL, release cadence or collaborators of its own;
- it stays a small download (CI's `MAX_GAME_WASM_BYTES` will tell you).

**Big** games get their own repository when any of that stops being true.
For example, Extraction is a Bevy + OpenXR VR game, and nothing about it fits
a carousel in a browser tab. A small game can grow into a big one, and it
doesn't have to leave when it does. Space Trucking has both: a prototype
here, and its own repository where the bigger game carries on. The two copies
don't track each other.

Either way, give the game a **reflection**: a blog post on wirenook.net about
what it was trying to do and what came of it. See
[the README](../README.md#reflections) for where those live.

## A small game: add a prototype

The tests check that the menu and the page can reach every entry, and the
compiler catches any match arm you miss.

1. **A crate**, `games/<slug>/`. The slug is the game's name in URLs
   (`?game=<slug>`, and its reflection's address on wirenook.net), so it never
   changes once published. Copy the `Cargo.toml` and `src/main.rs` of a game
   close to yours, Windfall's if nothing is, and change the names. The
   workspace picks up anything in `games/`, and so does the web build.
   - **The library half** is `src/lib.rs` and the modules it declares. Pure
     and deterministic, no macroquad. The shape every prototype here keeps: a
     seed and an input struct go in, the sim advances in fixed ticks (or one
     command per advance, if the game is turn-based), and drawable state plus
     `Cue`s come out. A `Cue` says what happened and how hard, never what it
     should sound like. Sounds are recorded samples under `assets/<game>/`
     with a `CREDITS.md` row (as Windfall's are), or synthesised in a
     `synth.rs` or `sfx.rs` next to the sim, rendered with `crates/pcm`.
   - **The frontend half** is `src/frontend.rs` (and `src/frontend/`), a
     private module. It needs a `Game` with an async `load`, implementing
     `game_shell::Game`'s `update` and `draw`, plus three things only the menu
     asks for: `leave` if anything loops, `wants_escape` if the game uses
     Escape itself, and `back_spot` if its HUD holds the top-left corner (the
     menu's back button sits there when the window has no letterbox bar to put
     it in). It also needs a free function `emblem` that draws the game's card
     in the menu without loading anything.

   That is a whole game: `cargo run -p <slug>` plays it.
2. **The page**: a row in the `GAMES` table in `web/index.html`, its slug and
   its title. Without it, `?game=<slug>` opens the menu.
3. **The menu**: the crate in the root `Cargo.toml`, and a `GameId` variant in
   `src/shell.rs` with its name and slug, appended to `GameId::ALL` in the
   order the menu should show it. `delisted` keeps a game off the menu,
   reachable by its link alone.
4. **Two match arms** in `src/games.rs`: one in `load`, one in `emblem`.
5. **Docs**: `docs/<GAME>.md` (what it is, its rules and knobs, its
   commands), an entry in the README's list, a section in `SKILL.md`, and a
   `CREDITS.md` row for every asset at intake.
6. **The games page**, <https://wirenook.net/games/>, which is how players
   find it: a line in `content/games.md` in the
   [site's repository](https://github.com/CassidyPrather/cassidyprather.github.io),
   and an 800x600 screenshot named for the slug. Deploy the game first.
7. **Checks**, the same as CI runs:

   ```bash
   cargo fmt --all --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo clippy --target wasm32-unknown-unknown -- -D warnings
   cargo test
   ./scripts/build-web.sh
   ```

If a game needs to break one of the house rules in `SKILL.md`, it can; Space
Trucking and Amoeba both do. Write down which rule and why in its `SKILL.md`
section.

## A big game: copy this repo, then gut it

GitHub won't let you fork your own repository into the same account, and the
new game doesn't want this one's history anyway. Start from a plain copy:

```bash
git clone --depth 1 https://github.com/CassidyPrather/game-prototypes my-game
cd my-game
rm -rf .git && git init -b main
```

Then create the empty repository on GitHub and push to it. After that, treat
everything you copied as reference. The goal is to delete it quickly, not to
maintain it.

### Rename

1. `Cargo.toml`: `name` (kebab-case), the `[lib]` name (snake_case), the
   `[[bin]]` name (kebab-case), `description`, `repository`, `keywords`,
   and whatever dependencies the new game doesn't need.
2. Everywhere the binary name is hard-coded:
   - `web/index.html`: the `.wasm` filename passed to `load()`, and the
     `GAMES` table, which can go
   - `scripts/build-web.sh`: `BINS=`
   - `.github/workflows/ci-cd.yml`: the wasm filename in the size-budget
     step, the web zip's name, and `BIN=` in the package step
   - `.vscode/launch.json`: the `--bin`/`--package` arguments and names
   - `scripts/cloud-setup.sh` and `docs/CLOUD_SETUP.md`: the raw URL
3. `MAX_WASM_BYTES` in the CI workflow. It's sized for this whole
   collection, so set it for the new game, and drop `MAX_GAME_WASM_BYTES`.

### Gut

Delete everything that belongs to the other games:

- every crate in `games/` but the one closest to what you're making, and
  `crates/wnrpg-*` (copy the cooking module out first if you want it; see
  [COOKING.md](COOKING.md));
- in the one you keep, everything but the shape: its sim, its frontend, and
  its benches, examples and tests (keep one bench, rewritten against your own
  sim's hot path);
- `docs/`, apart from `GETTING_STARTED.md`, `DEPLOYING.md`,
  `CLOUD_SETUP.md` and whatever this page is still useful for;
- every `CREDITS.md` row for an asset that is gone;
- Space Trucking's duties in `web/index.html` (the reduced-motion and
  deep-night mirrors, the `#pretty-please` ceremony, the telemetry consent
  card) and its plugins `web/quad-storage.js` and `web/sapp_jsutils.js`.

The menu goes too, unless the new game wants a menu: the root package and
`src/`. What's left is a game that already runs on its own.

Keep these. They're not tied to any game:

- `crates/game-shell`, `crates/pcm` and `crates/git-version`, if a fixed
  design resolution, synthesised sound and a version string suit the game;
- `web/gl.js` and `web/audio.js`, and the order rules `web/index.html`
  documents for them;
- `scripts/build-web.sh`, `scripts/cloud-setup.sh`, the CI workflow, the
  workspace lint table in `Cargo.toml`, `.githooks/`, `LICENSE`.

If the game isn't macroquad at all (Extraction is Bevy), keep even less: the
CI shape, the lints, the house rules that still apply, and the doc
conventions. Read the prototypes here as reference rather than copying them.

### Rewrite the docs

Replace the README and `SKILL.md` with the new game's own. Copy the README's
**Taste** section across as it is: agents working on the new game need
wirenook.net just as much as agents here do.

## Machine setup

`scripts/cloud-setup.sh` sets up a fresh machine for any of this: Rust with
the wasm target, ALSA headers, `wasm-opt`, Blender and GIMP. It's written to
be a Claude Code cloud environment's setup script. See
[CLOUD_SETUP.md](CLOUD_SETUP.md).
