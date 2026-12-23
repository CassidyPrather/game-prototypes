# Starting a new game

How to make a game worth playing is in [SKILL.md](../SKILL.md#making-or-repairing-a-game). This page is how to wire one in, once it has passed stage 2 there.

**Small** games live here, and most games start small. They fit the shared shape (macroquad, wasm, rules in a pure library), stay a small download, and need no URL, releases or collaborators of their own. **Big** games get their own repository when any of that stops being true. A small game can grow into a big one without leaving: Space Trucking is a prototype here and a bigger game in its own repository, and the two do not track each other.

## Add a small game

The compiler catches a missed match arm, and tests check that the menu and the page reach every game.

1. **A crate,** `games/<slug>/`. The slug is the game's address, so it never changes once published. Copy `Cargo.toml` and `src/main.rs` from the closest game, or from Windfall. The workspace and the web build pick up anything in `games/`.
   - `src/lib.rs` is the library half: pure and deterministic. See the code rules in SKILL.md.
   - `src/frontend.rs` is the private macroquad half. It has a `Game` with an async `load`, implementing `game_shell::Game`'s `update` and `draw`, and a free function `emblem` that draws the menu's card without loading anything. The menu also asks for `leave` if anything loops, `wants_escape` if the game uses Escape, and `back_spot` if the HUD holds the top-left corner.
   - `examples/<slug>_bots.rs` implements `bots::Trial` or `bots::Puzzle`. Copy Lantern Line's or Windfall's.
   - `cargo run -p <slug>` plays it.
2. **The page:** a row in the `GAMES` table in `web/index.html`. Without it, `?game=<slug>` opens the menu.
3. **The menu:** the crate in the root `Cargo.toml`, a `GameId` variant in `src/shell.rs`, appended to `GameId::ALL`, and an arm in each match in `src/games.rs`. `delisted` leaves it reachable only by its link.
4. **Docs:** `docs/<GAME>.md` (rules, knobs, code, what must stay true), a line in the README's list, and a `CREDITS.md` row for every asset.
5. **The checks CI runs,** listed in SKILL.md.
6. **The games page,** <https://wirenook.net/games/>, once it is deployed: a line in `content/games.md` in the [site's repository](https://github.com/CassidyPrather/cassidyprather.github.io), and an 800x600 screenshot named for the slug.

If a game breaks a code rule, say which and why in its doc.

## Start a big game from a copy

GitHub will not fork a repository into its own account, so start from a plain copy. Create the empty repository on GitHub and push to it.

```bash
git clone --depth 1 https://github.com/CassidyPrather/game-prototypes my-game
cd my-game
rm -rf .git && git init -b main
```

Then delete quickly. What you copied is reference, not something to maintain.

### Rename

1. `Cargo.toml`: the package name, the `[lib]` name (snake_case), the `[[bin]]` name, `description`, `repository`, `keywords`, and the dependencies.
2. Wherever the binary name is hard-coded:
   - `web/index.html`: the `.wasm` passed to `load()`, and the `GAMES` table, which can go
   - `scripts/build-web.sh`: `BINS=`
   - `.github/workflows/ci-cd.yml`: the wasm name in the size-budget step, the web zip's name, and `BIN=` in the package step
   - `.vscode/launch.json`
   - `scripts/cloud-setup.sh` and `docs/CLOUD_SETUP.md`: the raw URL
3. `MAX_WASM_BYTES` in the CI workflow: set it for the new game, and drop `MAX_GAME_WASM_BYTES`.

### Gut

Delete:

- every crate in `games/` but the closest one, and `crates/wnrpg-*` ([copy the cooking module out](COOKING.md) first if you want it);
- in the one you keep, everything but the shape;
- the root package and `src/`, unless the new game wants a menu;
- `docs/`, apart from `GETTING_STARTED.md`, `DEPLOYING.md`, `CLOUD_SETUP.md` and this page;
- the `CREDITS.md` rows of assets that are gone;
- Space Trucking's duties in `web/index.html` (the mirrors, `#pretty-please`, the consent card), and `web/quad-storage.js` and `web/sapp_jsutils.js`.

Keep:

- `crates/bots`, and `crates/game-shell`, `crates/pcm` and `crates/git-version` if they suit;
- `web/gl.js` and `web/audio.js`, in the order `web/index.html` documents;
- the scripts, the CI workflow, the lint table in `Cargo.toml`, `.githooks/`, `LICENSE`.

If the game is not macroquad (Extraction is Bevy), keep only the CI shape, the lints and the code rules that still apply.

Replace the README and SKILL.md with the game's own. Keep every section of SKILL.md that is not about this repository.
