# Game Prototypes

Cassidy's small game prototypes, behind one menu. Rust +
[macroquad](https://macroquad.rs/), compiled to wasm and deployed as a
static page, playable from <https://wirenook.net/games/>, which links straight
into each game. Each link downloads only the game it opens. The menu of all of
them is at `wirenook.net/game-prototypes/`, and nothing on the site links to
it. Native desktop builds work too.

This is also where Cassidy's new games start: a small one moves in here as
another prototype, and a big one starts as its own repository from a copy of
this one. [docs/NEW_GAME.md](docs/NEW_GAME.md) covers both.

Every prototype here keeps the same split: the simulation is a pure,
deterministic library that never mentions macroquad, so the interesting
half runs headless in `cargo test`, and the frontend is a thin shell that
turns input into a frame struct and state into shapes and sound.

## The menu

`cargo run`, or the page without a `?game=`, opens on a menu of prototypes, dressed in
[wirenook's style](https://wirenook.net/style/): a sky gradient, a wave field
of sparkles, tick rulers that follow the pointer, and one striped window per
prototype in a carousel. Each window is mostly the toy's own emblem, drawn
by the toy on a night-sky screen, because the prototypes are meant to read
without reading; the name is there so a shelf of them stays usable.

| Key | Action |
| --- | --- |
| Arrows, WASD, mouse wheel | Move along the carousel |
| Enter, or click the centre window | Start that prototype |
| Click a window peeking in at the side | Bring it to the centre |
| Escape | Leave a prototype for the menu (Amoeba first spends it closing its own panels) |
| The back arrow in a corner, tapped or clicked | Leave a prototype for the menu, on a screen with no Escape key |

Leitmotif, Kitchen Garden and Ship in a Bottle are **delisted** (`GameId::delisted`): the
carousel leaves them out, and they open by direct link. Pressing on past
either end of the carousel, five times in a row, lets them in at that end
until the page is reloaded. Only keys count, since a trackpad coasting to a
stop would do it by accident.

Moving, hovering, hitting the end of the shelf, starting and leaving each
have a short synthesised sound and a bit of motion; starting closes an iris
on the chosen window and opens it again on the prototype.

The back arrow is drawn over every prototype, for phones. It sits in the
letterbox bar beside the frame when the window leaves room for one, which a
phone nearly always does, and otherwise on a corner the prototype keeps
clear.

Leaving a prototype does not unload it, so coming back is a pause rather
than another wait on its sound bank. Starting a fresh run is the
prototype's own business; Leitmotif does it with `R`.

## One at a time

Each prototype is also a program of its own, and that is how wirenook.net
links to and embeds them. Open the page with `?game=<slug>` (the slugs are in
the table under [Reflections](#reflections)) and it downloads that
prototype's wasm and nothing else. There is no menu behind it, so there is no
back arrow and Escape does not leave: the browser's back button does.

`cargo run -p <slug>` is the same thing natively. It builds that prototype
and the little it shares with the others, which is the quick way to work on
one.

## The prototypes

- **[Leitmotif](docs/LEITMOTIF.md)** — a journey home whose rules are set by
  its music. Which motif is playing decides how the world behaves, and every
  voice in the band drives something that can hurt you.
- **[Sand Nomad](docs/SAND_NOMAD.md)** — a trading circuit of a dry ocean,
  where everything you grow attached to gathers weight and weighs on you.
  Visit every waystone and come home carrying as little as you can; barter
  on a scale with traders who never mention how heavy their goods are. It
  has a how to play, and keeps your voyage between visits.
- **[Space Trucking](docs/SPACE_TRUCKING.md)** — an ambient game of hauling
  cargo across the solar system, meant to be played in the background:
  launch, go do something else, come back to barter cargo for cargo. The
  ship keeps flying while the tab is closed.
- **[Kitchen Garden](docs/KITCHEN_GARDEN.md)** — one day of cooking from a
  garden for whoever comes to the hatch: grow, gather, chop, boil, bake and
  serve, with never quite enough time, wood, coins or hands. It is the demo
  of **[the cooking module](docs/COOKING.md)**, a std-only, copy-pasteable
  set of foods, processes, recipes and a cooking state machine, meant to be
  lifted into other games.
- **[Amoeba Roguelike Remastered](docs/AMOEBA.md)** — play as a giant,
  constantly evolving amoeba: engulf the humans defending their cities, grow
  organelles from their remains, and break the gates to escape. A Rust
  remaster of a 2021 7DRL entry, and the one prototype that is all text.
- **[Small Hours](docs/SMALL_HOURS.md)** — keep one fire lit through one
  night. Shades walk to the nearest light and you cannot hurt them, only be
  nearer than the fire. When that is not enough, the night runs backward
  and you live it again beside the keeper you just were. Turn-based, eight
  short nights.
- **[Windfall](docs/WINDFALL.md)** — blow a tree's leaves home with a few
  vanes, each into the basket of its colour. Every garden is easy to win;
  the marks are for winning with few pieces and little wind. A cut-paper
  autumn garden, eleven gardens, and the collection's first recorded
  (CC0) sounds.
- **[Lantern Line](docs/LANTERN_LINE.md)**: a night shift of lamplighters
  on an overgrown tram line. You plan with three crew while a tram, moths,
  scrappers and the briar each pursue their own ends, then every plan plays
  out at once, tick by tick. Last until dawn; past that, the night watches
  what you keep doing and asks for more of it. This is the pilot of
  **[wnrpg](docs/WNRPG.md)**, a framework for simultaneous-turn hex tactics
  that is meant to grow into a networked TTRPG table.
- **[Ship in a Bottle](docs/SHIP_IN_A_BOTTLE.md)**: three hijackers take a
  submarine from its crew while something outside takes it from all of them.
  You plan a round as panels of a comic page, and then the page is drawn,
  with whatever went wrong.

## Taste

Cassidy writes their opinions down at **[wirenook.net](https://wirenook.net/)**,
and that is the reference for what these games should be like. It covers
hundreds of reviews of games, board games, books and visual novels, essays
on design, and a style guide. When a question comes down to taste (what
would be fun, what would feel cheap, what it should look like), read there
before guessing, and say which post you leaned on.

- [wirenook.net/llms.txt](https://wirenook.net/llms.txt): the map, written
  for agents.
- [Reviews](https://wirenook.net/blog/tags/review/), mirrored from Steam,
  Goodreads and VNDB, plus board games.
- [The blog](https://wirenook.net/blog/), and every post's full text as JSON
  at [/blog/index.json](https://wirenook.net/blog/index.json). For game
  design, start with "Agency vs. Replayability" and "Rapid prototyping is
  cool".
- [The style guide](https://wirenook.net/style/), which the menu here is
  dressed in.
- The site's source,
  [CassidyPrather/cassidyprather.github.io](https://github.com/CassidyPrather/cassidyprather.github.io):
  every post is Markdown under `content/blog/`.

## Reflections

Every game here gets a **reflection**: a post on wirenook.net about what it
was trying to do and what came of it. The website is the source of truth.
This repository only links to reflections and never keeps copies. A game's
reflection lives at `https://wirenook.net/blog/reflections/<slug>/` and is
tagged so it also appears at
[/blog/tags/reflection/](https://wirenook.net/blog/tags/reflection/).

| Game | Slug | Reflection |
| --- | --- | --- |
| Leitmotif | `leitmotif` | [Leitmotif](https://wirenook.net/blog/reflections/leitmotif/) |
| Sand Nomad | `sand-nomad` | [Sand Nomad](https://wirenook.net/blog/reflections/sand-nomad/) |
| Space Trucking | `space-trucking` | [Space Trucking](https://wirenook.net/blog/reflections/space-trucking/) |
| Kitchen Garden | `kitchen-garden` | [Kitchen Garden](https://wirenook.net/blog/reflections/kitchen-garden/) |
| Amoeba Roguelike Remastered | `amoeba` | [AmoebaRL](https://wirenook.net/blog/reflections/amoeba/) |
| Small Hours | `small-hours` | [Small Hours](https://wirenook.net/blog/reflections/small-hours/) |
| Windfall | `windfall` | not yet written |
| Lantern Line | `lantern-line` | not yet written |
| Ship in a Bottle | `ship-in-a-bottle` | not yet written |

The slug is also the game's crate, `games/<slug>/`, and its `GameId::slug` in
`src/shell.rs`. When a new one is published, link it here and at the top of
the game's doc.

## How it is built

A cargo workspace, one crate per prototype, so that working on one never
rebuilds another.

- `games/<slug>/`: a prototype.
  - `src/lib.rs` and the modules it declares are its simulation: pure,
    deterministic, tested, and free of macroquad.
  - `src/frontend.rs` and `src/frontend/` are its macroquad half.
  - `src/main.rs` is the few lines that run it on its own.
  - Its benches, examples and integration tests sit beside `src/`.
  - `games/kitchen-garden/src/cooking/` is the reusable cooking module: foods,
    processes, recipes, stations, bills. Std only; copy it out whole.
- `crates/`: what they share.
  - `crates/game-shell/`: the `Game` trait a prototype implements, the loop
    that runs one alone, and the letterboxed 800x600 frame and drawing
    primitives they all use.
  - `crates/pcm/`: synthesised samples to WAV bytes, and the offline mixer
    that checks them for clipping.
  - `crates/git-version/`: the version string.
  - `crates/wnrpg-*`: wnrpg, the tactics framework, with Lantern Line's rules,
    frontend and sounds (see [docs/WNRPG.md](docs/WNRPG.md)).
- `src/`: the menu, which links every prototype into one binary.
  - `src/shell.rs`: its state, which prototype it points at, and
    `src/shell/sfx.rs`, its sounds. Both pure and tested.
  - `src/main.rs`: its loop, showing the menu or whichever prototype is
    running.
  - `src/menu.rs`, `src/back.rs` and `src/sounds.rs`: drawing it, the back
    button, and playing its sounds.
  - `src/games.rs`: the two matches that wire a prototype in, how to load it
    and how to draw its emblem.
- `web/index.html`: the page. It picks which wasm to load.

Adding a prototype is a crate in `games/`, a `GameId` variant, and an arm in
each match in `src/games.rs`. The whole checklist, and how to start a big game
somewhere else instead, is in [docs/NEW_GAME.md](docs/NEW_GAME.md).

## Development

Requires [Rust](https://rustup.rs/). Native builds on Linux also need ALSA's
development files (`libasound2-dev` on Debian/Ubuntu, `alsa-lib-devel` on
Fedora) — without them the link step fails with `unable to find library
-lasound`. The wasm build needs none of this; the browser handles audio.

Build: `cargo build`

Run one prototype (native): `cargo run -p <slug>`, such as
`cargo run -p windfall`

Run the menu, with all of them: `cargo run`

Lint: `cargo clippy --all-targets --all-features -- -D warnings`

Lint (wasm): `cargo clippy --target wasm32-unknown-unknown -- -D warnings`

Format: `cargo fmt`

Test: `cargo test`

Audio headroom report: `cargo test mix:: -- --nocapture` (and `sfx::` for the
menu's, Sand Nomad's, Kitchen Garden's and Small Hours' sounds)

Space Trucking's native-only command-line modes:
`cargo run -p space-trucking -- --dev` unlocks its fast-forward, and
`cargo run -p space-trucking -- --replay <file>` plays a flight-recorder tape
back (see [its doc](docs/SPACE_TRUCKING.md)).

Web build: `./scripts/build-web.sh`, or `./scripts/build-web.sh windfall` for
only the prototypes named (needs
`rustup target add wasm32-unknown-unknown`; uses `wasm-opt` from
[binaryen](https://github.com/WebAssembly/binaryen) if installed)

Serve the result: `python3 -m http.server --directory dist/web 8080`, then open
`/?game=<slug>`

### Advanced

Benchmark: `cargo bench -p leitmotif --bench sim_bench -- --quick` (and
`-p space-trucking --bench space_trucking_bench`,
`-p amoeba --bench amoeba_bench`)

Amoeba's whole-playthrough bots: `cargo test --release -p amoeba -- --ignored`

Rebake Lantern Line's sounds: `cargo run -p wnrpg-sfx wnrpg`, and Ship in a
Bottle's: `cargo run -p wnrpg-sfx submarine`. (Run either game itself from the
repository root, so it finds them.)

Small Hours' workbench, each night's par and a way to keep it:
`cargo run --release -p small-hours --example small_hours_lab`

Windfall's garden lab, each garden's par and the plans that reach it, and
its slow proofs:
`cargo run --release -p windfall --example windfall_lab`,
`cargo test --release -p windfall -- --ignored`

Space Trucking's performance budgets:
`cargo test --release -p space-trucking --test space_trucking_perf -- --ignored`

Security audit: `cargo audit` (requires `cargo install cargo-audit`)

Pre-commit hook: `git config core.hooksPath .githooks` (runs `cargo fmt`)

Machine setup: `./scripts/cloud-setup.sh` installs all of the above, plus
Blender and GIMP for making assets. It's written to be a Claude Code cloud
environment's setup script; see [docs/CLOUD_SETUP.md](docs/CLOUD_SETUP.md).

## License

AGPL-3.0-or-later. Third-party files are listed in [CREDITS.md](CREDITS.md).
