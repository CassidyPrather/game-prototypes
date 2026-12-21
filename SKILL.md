---
name: game-prototypes
description: Cassidy's small game prototypes behind one menu — Rust + macroquad, wasm, static deploy
---

# game-prototypes

A collection of small game prototypes behind a main menu. Rust + macroquad,
compiled to wasm, shipped as a static page. Native desktop builds also work.
Each prototype is its own crate in `games/<slug>/`, with a lib and a bin, and
is played on its own: wirenook.net/games links to `?game=<slug>`, which loads
only that crate's wasm. The root crate, `game-prototypes`, is the menu, which
links them all.
Code is AGPL-3.0-or-later. This repo replaced Cassidy's old game-template:
new small games move in here, and new big games start from a gutted copy
(`docs/NEW_GAME.md`).

There are eight prototypes. **Leitmotif**: a journey home whose rules are
set by its music — the current motif decides how the world behaves, each
voice in the band drives a hazard, and holding the music holds everything it
drives. **Sand Nomad**: a hand-made trading circuit of a dry ocean where
things gather *weight* as you grow attached to them; visit every waystone
and come home having carried as little as you can (a travelling salesman's
problem with a hold full of feelings), bartering on a scale with traders
who never mention the weight of what they hand over. **Space Trucking**: an
ambient, background-playable game of hauling cargo across the solar system and
bartering it cargo-for-cargo; it keeps its own save and the ship flies on in
real time while you are away. **Kitchen Garden**: one day of cooking from a garden
for whoever comes to the hatch — the demo of **the cooking module**
(`games/kitchen-garden/src/cooking/`), a std-only, copy-pasteable set of foods, processes (physical,
heat, time), recipes and a station state machine, meant to be lifted whole
into other games. **Amoeba Roguelike Remastered**: a remaster of Cassidy's
2021 7DRL entry — you are the amoeba, engulfing a city's defenders, growing
organelles from them, and breaking gates to escape; turn-based, CP437, phone
friendly. **Small Hours**: keep one fire lit through one night — shades walk
to the nearest light, nobody can hurt them, and a keeper can only be nearer
than the fire; when the hearth goes out the night is lived again beside the
keeper you just were. Turn-based, eight hand-made nights, each with a proven
par. **Windfall**: place vanes so a tree's falling leaves land in the
baskets of their colours — every garden easy to win, the marks for few
pieces and little wind (the Opus Magnum lesson); flip vanes turn after each
leaf; eleven gardens with proven pars; the first prototype with recorded
CC0 samples instead of synthesis. **Lantern Line**: wnrpg's pilot (see below), a night shift on an
overgrown tram line. Three crew, a tram, moths, scrappers and briar plan at
once; everything resolves together tick by tick under rigid collision and
stagger rules; the goal is whatever the player keeps doing, done better.
**Ship in a Bottle**: three hijackers against a submarine's crew, and all of
them against something outside (see below); plan two actions each with every
odd on show, then the round is drawn as a page of comic panels.
None but Amoeba, Lantern Line, Ship in a Bottle and Sand Nomad's title and how to play has any
text, only icons and key caps (the menu
names its cards, and Space Trucking prints a version string in a corner);
Amoeba is a roguelike, and its message log is the game.

## Taste: read wirenook.net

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

## Repo Map

In every crate the library half is pure and tested; the frontend half is
macroquad and mostly is not.

- `games/<slug>/` — one crate per prototype. `src/lib.rs` is its library
  half and `src/frontend.rs` (with `src/frontend/`) its private macroquad
  half, which exports only `Game` and `emblem`; `src/main.rs` runs it alone.
  Benches, examples and tests sit beside it. One game never depends on
  another.
- `crates/game-shell/` — what every prototype shares, and all it needs to run
  alone: the `Game` trait, `play` (the standalone loop), `ui`, `iris` (the
  way in), and `back` (where the menu's back button goes).
- `crates/pcm/` — samples to WAV bytes, and the offline `Mixer` the sound
  tests measure headroom with.
- `crates/git-version/` — the `git describe` version string. Everything that
  depends on it rebuilds after every commit, so only the menu and Space
  Trucking do.
- `src/lib.rs` — the menu crate's library root.
- `src/shell.rs` — the menu's state: `GameId`, and where the pointer is.
  Unit-tested; adding a prototype starts with a variant here.
  `GameId::delisted` keeps one off the carousel, which stops at its ends,
  until a key is pressed against an end `MASHES` times in a row
  (`Menu::press`). `?game=` still opens it. `web/index.html` has its own
  table of slugs, which a test here checks. wirenook.net/games is the public
  list, kept in the site's repository (`content/games.md`), and has to agree.
- `src/shell/sfx.rs` — the menu's sounds (move, hover, bump, launch,
  back), synthesised in E major pentatonic with their gains, and tests that
  a player mashing the menu cannot clip.
- `src/main.rs` — the menu's loop. Menu, or the running prototype.
  Escape, or the back button `src/back.rs` draws over every prototype,
  leaves a prototype without unloading it. Only the menu does this: opened by
  its own link, a prototype has no back button and Escape is its own, because
  the browser's back button is the way out.
- `crates/game-shell/src/ui.rs` — the letterboxed 800x600 `Frame` and every drawing
  primitive, shared by the menu and the prototypes. Positions are pixels,
  sizes are frame units.
- `src/menu.rs` — the menu screen in wirenook's dress (wirenook.net/style):
  a carousel of striped windows, sparkles, tick rulers, an iris into and
  out of each prototype. Its `Screen` holds only presentation — springs and
  timers eased toward what `shell::Menu` says.
- `src/sounds.rs` — bakes `shell::sfx` and plays it once the player has
  pressed something (see the autoplay rule below).
- `crates/game-shell/src/lib.rs` — the `Game` trait (`update`, `draw`,
  `leave`, called when the player escapes to the menu — Sand Nomad's wind and Space
  Trucking's ambient loops stop there, since nothing else would — and
  `wants_escape`, which lets a prototype keep Escape while it has something
  of its own open; and `back_spot`, where the back button goes when it has to
  sit on the frame). The last three are only asked by the menu.
- `src/games.rs` — the two matches that wire a prototype into the menu:
  `load` and `emblem`. The full checklist for a new one is
  `docs/NEW_GAME.md`.
- `ui` also has `Frame::image`, for a prototype that paints into its
  own low-resolution texture and hands it to the frame whole.

### Leitmotif

- `games/leitmotif/src/song.rs` — the score and the sequencer. Motifs (key, tempo, drum
  patterns, bass and lead notes, pad chords), the song form (`SONG`), and
  `Sequencer`, which emits `Event`s as it is advanced by sim ticks. Pure,
  unit-tested, holds no clock of its own. Also lists every pitch and chord
  used, for the frontend to bake.
- `games/leitmotif/src/sim.rs` — the world. Pure, deterministic, no macroquad. Turns song
  events into behaviour (kicks move stompers, snares slam gates, hats turn
  spinners, bass raises walls, lead drops strikes, the pad charges the
  fermata; the motif sets the rules and the stompers' telegraphed moves)
  and forwards them, plus the game's own events, as `Cue`s. Unbounded:
  walls repeat on a grid, stompers respawn near the player. Most work
  belongs here or in `song`.
- `games/leitmotif/src/mix.rs` — what a cue sounds like. The cue-to-voice-and-gain policy
  the frontend plays through, and an offline `Mixer` whose tests render the
  whole song and fail if the sum nears full scale. Tune `MASTER` here.
- `games/leitmotif/src/synth.rs` — procedural instruments as WAV bytes. Pure, unit-tested;
  the toy ships no audio assets.
- `games/leitmotif/src/frontend.rs` — thin macroquad frontend. Camera, draw calls,
  the icon HUD, input, and the emblem the menu shows.
- `games/leitmotif/src/frontend/audio.rs` — the other half of the frontend: bakes one
  buffer per `mix::Voice` and plays `sim::Cue`s through `mix::voice_for`.
- `web/index.html`, `web/gl.js`, `web/audio.js` — the static shell, the
  vendored miniquad loader, and the vendored quad-snd audio plugin. Zero
  external requests.
- `scripts/build-web.sh` — wasm build → `dist/web/`, the menu and every
  prototype, or only the slugs it is given.
- `.github/workflows/ci-cd.yml` — lint, test, audit, size-budgeted web bundle,
  Pages deploy, release artifacts.
- `games/leitmotif/benches/` — criterion bench over the sim and the
  sequencer. Unit tests live beside the code.

### Sand Nomad

Design, rules and knobs: `docs/SAND_NOMAD.md`.

- `games/sand-nomad/src/journey.rs` — the rules as a deterministic state machine.
  Commands (`arrange`, `offer`, `ask`, `deal`, `appraise`, `give`, `burn`,
  `renew`, `fill`, `set_sail`) and `advance` while sailing; `Cue`s out, one
  command's worth at a time. Time passes only in watches: sailing, and the
  few actions that cost it. Its `tests.rs` has a bot that walks the circuit;
  it is the balance check — keep it walking the whole circuit, beating the
  careless route, and landing on two marks of three.
- `games/sand-nomad/src/grid.rs` — the hold: packing, neighbours, the daily
  fondness rule (like feeds like, opposites quarrel), waking things wandering.
- `games/sand-nomad/src/barter.rs` — each culture's `Taste`; the scale; faces.
  Traders never count the weight of what *they* give (`give`), only of what
  they receive (`receive`). That asymmetry is what makes appraisal worth its
  watch; keep it.
- `games/sand-nomad/src/world.rs` — the hand-made basin: terrain rows, places,
  waystones, every rug. Nothing is rolled at runtime.
- `games/sand-nomad/src/history.rs` — the era's events, pure functions of the day.
- `games/sand-nomad/src/art.rs` — all pixel art as palette-character rows, 16 px
  grid; tested for shape and palette. `games/sand-nomad/src/sfx.rs` — every sound,
  synthesised, headroom-tested. No music, by request.
- `games/sand-nomad/src/frontend.rs` — pointer handling (click, drag, drop, turn) and
  cue reactions; `layout` holds every rectangle drawing and hit-testing
  share. `paint.rs` is a 400x300 render target (sample count 0: WebGL 1 has
  no multisample resolve) laid over the frame with `Frame::image`; textures
  are keyed by a hash of the sprite's rows, not its address, because a
  `const` may be copied wherever it is used. `draw.rs` draws everything.
- `games/sand-nomad/src/frontend/front.rs` — the title (Continue, New game,
  How to play) and the how-to-play pages. The only words in the game are
  here, and every page acts its idea out (`front/pictures.rs`). If a rule
  changes, change the page that teaches it.
- `games/sand-nomad/src/journey/save.rs` — the voyage as text, saved after
  every command and watch. New state on `Journey` has to be added here, with
  a new number in `HEADER`.

### Space Trucking

Rules, privacy, multiplayer and the flight recorder: `docs/SPACE_TRUCKING.md`.
Design intent, lore and the stay-on-target checklist (`DESIGN_REVIEW.md`,
which runs at the end of every work stage there): `docs/space-trucking/`.
It arrived from its own repository whole, and keeps the conventions it grew
there, so this section is the map of where each landed.

- `games/space-trucking/src/sim.rs` and `games/space-trucking/src/sim/` — the simulation.
  Pure, deterministic, no macroquad. Most work belongs here.
  - `sim.rs` — `Sim`, `InputFrame`, `Cue`, `advance`, `fast_forward`.
  - `layout.rs` — shared console geometry, used for both hit-tests and
    rendering so they cannot disagree.
  - `map.rs` — points of interest, their orbits, and intercept travel.
    Positions are pure functions of the tick; nothing is stored.
  - `cargo.rs` — cargo kinds, pieces, and placement rules.
  - `barter.rs` — valuation and trade resolution.
  - `event.rs` / `rats.rs` / `encounter.rs` — the events, as siblings
    with a uniform hook shape (on_depart/on_dock/travel_tick/on_press +
    own save lines and cues); a new event should copy the shape, not
    invent a framework. `encounter.rs` holds both the travel encounters
    (derelict/gas station/casino/meteors/whale) and the ad drone.
  - `save.rs` — `STV4` serialization.
- `games/space-trucking/src/net.rs` and `net/` — deterministic lockstep
  multiplayer per `docs/space-trucking/NETWORKING.md`: protocol messages,
  helm/client session state machines, the guild server (idempotent
  max-merge delivery counters), and the seeded flaky-network harness the
  tests run on. Pure and macroquad-free like `sim`; transports are a later
  adapter. `games/space-trucking/examples/space_trucking_convoy.rs` runs six clients in one
  command.
- `games/space-trucking/src/replay.rs` — the flight recorder's tape format.
  `telemetry.rs` — the opt-in play-statistics aggregator
  (`docs/space-trucking/TELEMETRY.md`). `synth.rs` — procedural sound
  effects as WAV bytes, unit-tested; it ships no audio assets.
- `games/space-trucking/src/frontend.rs` — the macroquad loop: gathers an
  `InputFrame`, advances the sim, owns the save slot, the black box, the
  telemetry buffer and the one piece of text (the version string). Also
  `replay_session`, which its `main.rs` runs for `--replay <file>`.
  `View` is the sim's world on the shell's `Frame`; the world is the same
  800x600 box, and a test says so.
  - `render.rs` (the console, into a crunched low-res target), `audio.rs`
    (cues to playback, plus the four ambient loops), `juice.rs`
    (cosmetic motion), `tutor.rs` (the idle onboarding ghost),
    `palette.rs` (every colour, by role), `storage.rs` (quad-storage),
    `emblem.rs` (the menu's mark).
- Leaving for the menu stops updates, not time: `stall_catch_up` replays the
  wall-clock gap on return, and `Game::leave` silences the loops and saves.
- `web/sapp_jsutils.js`, `web/quad-storage.js` — vendored plugins for the
  save slot (load order is load-bearing; `index.html` documents it). Its
  page also owns the reduced-motion and deep-night mirrors, the
  `#pretty-please` developer ceremony, and the telemetry consent card, which
  waits for the game to raise `space-trucking/consent-wanted` (the menu is
  not play) before it asks.
- `games/space-trucking/tests/space_trucking_perf.rs` — CI-enforced release-mode ceilings
  (`docs/space-trucking/BUDGETS.md`); `games/space-trucking/benches/space_trucking_bench.rs`.

### The cooking module and Kitchen Garden

The module's guide (copying it out, the station's states, bills, how to
extend): `docs/COOKING.md`. The demo's rules and knobs:
`docs/KITCHEN_GARDEN.md`.

- `games/kitchen-garden/src/cooking.rs`, `games/kitchen-garden/src/cooking/` — **the reusable part.** `food` (one flat
  enum, stages and groups), `process` (three kinds: physical is worked,
  heat is ticked and burns, time is ticked and waits), `recipe` (the
  `RECIPES` table and multiset lookups), `station` (the state machine:
  Idle → Working → Ready, events drained), `stock`, `bill` (cost from the
  ground up). It must stay std-only and refer to itself only through
  `super::` — `the_module_can_be_copied_out_whole` enforces it. Its tests
  keep the recipe table well-formed; run them after any recipe change.
- `games/kitchen-garden/src/day.rs` — the demo's rules as a deterministic state
  machine around seven `Station`s: places, the garden, hen, cow, well,
  woodpile and hearth fuel, pantry, market, compost, customers. Food moves
  only through `move_food`, which checks both ends first. Its `tests.rs` has
  the balance bot (first mark, not the third) and a monkey test.
- `games/kitchen-garden/src/prices.rs` — prices and patience derived from
  `cooking::bill`; keep them derived, never hand-set per dish.
- `games/kitchen-garden/src/sfx.rs` — sounds in one G major pentatonic, two loops,
  headroom-tested like Sand Nomad's.
- `games/kitchen-garden/src/frontend.rs` — pointer (drag, hold-to-work, click) and
  cue reactions; `layout` is the one source of rectangles. `pen.rs` is soft
  vector shapes in frame units plus the palette, `icons.rs` draws every
  `Food`/`Process`/`Kind`, `draw.rs` the scene, `fx.rs` cosmetic particles,
  `audio.rs` the bank and loops.

### Amoeba

Overview, history, and what changed in the move: `docs/AMOEBA.md`. The spec
the remaster was built from: `docs/amoeba/PORT_SPEC.md`; departures from it
are marked `DELIBERATE CHANGE` in the code. It arrived from its own
repository (CassidyPrather/amoeba_rl) whole and keeps the conventions it grew
there.

- `games/amoeba/src/sim.rs` and `games/amoeba/src/sim/` — the whole game. Pure,
  deterministic, turn-based: one `Command` per `advance`, and `view()`
  resolves a `RenderView` down to a glyph and two colours per cell. `actors`,
  `ai`, `combat`, `organelles`, `player`, `schedule` (who acts when),
  `mapgen/` (the classic cavern and the warren), `effect` (ordered news for
  the animations), `log`. The ignored whole-playthrough bots in `sim.rs` are
  the balance check.
- `games/amoeba/src/synth.rs` — every sound, as WAV bytes.
- `games/amoeba/src/frontend.rs` — the old standalone loop as a `Game`, and the
  emblem. Draws across the **whole window**, not the shared `Frame`: the
  layout fits portrait phones and grows an on-screen pad for thumbs, and a
  letterbox would undo that. `wants_escape` is true while the examine cursor,
  the organelle list or the settings panel is out, since Escape is the
  game's own back key.
  - `render.rs` (layout and drawing), `hud.rs` (sidebar, status, log),
    `anim.rs` (effects as overlays; the one place besides audio that reads a
    clock), `input.rs` (keys, mouse, touch and the pad into `Command`s),
    `settings.rs` (the player's own toggles), `audio.rs`, `tileset.rs` (the
    CP437 atlas in `assets/amoeba/`).
- An animation never stands between a keypress and a turn: a command
  arriving mid-animation cuts it short and runs next frame.

### Small Hours

Rules, the nights, why it is like this and what is not known:
`docs/SMALL_HOURS.md`.

- `games/small-hours/src/night.rs` — the rules. `World` is one moment and
  `World::advance` one hour, given a `Step` per keeper; `nearest_light` and
  `creep` are the whole of what a shade does. `Watch` is the night lived
  once per keeper: tapes of steps, `step`, `undo`, `again`, `restart`,
  `marks`. Turn-based, so there is no `InputFrame` and no timestep: one
  `Step` in, `Cue`s out. Nothing is rolled anywhere.
- `games/small-hours/src/nights.rs` — the eight maps. Its tests are the balance
  check: every night kept at par with all three marks, none under par, none
  by standing still. Change a map or a rule and run them.
- `games/small-hours/src/solve.rs` — exhaustive search over what `n` keepers do
  together, which is what proves a par. `luck` plays at random, as a rough
  measure of how forgiving a night is.
  `games/small-hours/examples/small_hours_lab.rs` is the same search as a tool for designing
  nights.
- `games/small-hours/src/sfx.rs` — every sound, C sharp minor pentatonic,
  headroom-tested. No music.
- `games/small-hours/src/frontend.rs` — keys and pointer into `Step`s, cue
  reactions, and the timers the drawing needs; `layout` is the one source of
  positions. `draw.rs` paints through a small `Pen` over the shared `Frame`.
  The ground is tinted by `tile_targets`, which calls the same
  `nearest_light` the shades use, so the picture cannot disagree with the
  rule; keep it that way. `audio.rs` is the bank and two loops.
- A press is never held up by an animation: `spend` runs the hour at once
  and the drawing catches up.
- It keeps the no-text rule, draws only through `Frame`, and touches no
  storage: marks last as long as the tab does.

### Windfall

Rules, marks, why it is like this and what is not known:
`docs/WINDFALL.md`.

- `games/windfall/src/garden.rs` — the rules. `Level` (hand-made, all `const`),
  `Plan` (the player's pieces, fixed ones excluded), `Run` (`step` is one
  tick; leaves move in drop order; `Cue`s out), `Marks`. A run only reads
  the cells its leaves cross, which `Run::deciding_cells` exposes and the
  solver relies on; keep that true if a new piece reads anything else.
- `games/windfall/src/levels.rs` — the eleven gardens. Its tests are the balance
  check: pieces pars proven minimal, wind pars the least found within one
  piece of par (the last garden's proofs are `--ignored`; run them in
  release), and no garden past the lessons won by random placement. Change
  a garden or a rule and run them, then `games/windfall/examples/windfall_lab.rs`.
- `games/windfall/src/solve.rs` — `fewest`, `gentlest`, `luck`.
- `games/windfall/src/sound.rs` — the `Sample` per cue and its gain.
- `games/windfall/src/frontend.rs` — input, playback (a tick every 0.34 s, or
  0.085 s fast), cue reactions; `layout` is the one source of positions.
  While building, `Preview` runs the plan to the end after every change so
  `draw` can show each leaf's trail; keep the trails drawn from the rules,
  never re-derived. `draw.rs` is the cut-paper look (palette at the top,
  every shape a `paper` cut-out with a shadow); `audio.rs` embeds the
  samples and loops the ambience.
- It keeps the no-text rule, draws only through `Frame`, and touches no
  storage.
- Its sounds are CC0 recordings embedded from `assets/windfall/` (sources
  and processing in `SOURCES.md` there, a row in `CREDITS.md`). They are Ogg
  Vorbis, decoded by the browser on the web; a sample that fails to decode
  is left silent rather than stopping the load. They cost ~200 KB of the
  wasm budget, which was raised for them.
### wnrpg and Lantern Line

The framework, its architecture and where it is going (networked tables, a
GM seat, hot-loaded assets, content packs, auth): `docs/WNRPG.md`. The
pilot's rules, foresight on and off, aspirations and knobs:
`docs/LANTERN_LINE.md`. The framework and the pilot's rules and frontend live
in `crates/`. Use `-p` to stay fast: `cargo run -p lantern-line`,
`cargo test -p wnrpg-lantern`.

- `crates/wnrpg-core/`: std-only and pure.
  - `hex` (axial coordinates), `grid` (`Grid` and `Hexagon`), `fov` (sight
    over heights), `motion` (simultaneous moves and pushes), `plan` (tick
    plans, budgets, `PhaseOrder`), `rng`.
  - `host`: `Authority`, `Host`, `Link` and `LocalLink`. Fog of war is
    enforced here: a seat only ever receives its own `View` and the events
    it witnessed.
- `crates/wnrpg-lantern/`: the pilot's rules. `map` (the board, drawn as
  text), `token`, `action` (`offered` is the one source of what anyone may
  do), `run` (the round and the night's turn), `brain` (NPC minds and
  forecasts), `story` (aspirations), `event`. The balance check is
  `tests.rs`'s purposeful bot.
- `crates/wnrpg-client/`: `kit` is reusable (canvas, iso camera, pixel
  helpers, wirenook chrome, crisp text, sound bank). `lantern` is the
  frontend; its `draft.rs` (plans in progress) and `choices.rs` (what a
  click can mean) are pure and tested. `games/lantern-line/` is the
  adapter that makes it a `Game`, and the binary.
- `crates/wnrpg-sfx/`: recipes layering CC0 samples
  (`assets/wnrpg/sfx-src/`) into `assets/wnrpg/sfx/*.wav`.
  `cargo run -p wnrpg-sfx wnrpg` rebakes them. Ship in a Bottle's recipes
  are beside them.

House rules it breaks, on purpose, as Amoeba and Space Trucking do:

- **Words on screen, sparingly**, in monogram (a CC0 pixel face, drawn into
  the canvas). Names live in hover cards and menus; notes
  are a few words in a terse game voice ("Click to walk."); what a thing
  *does* is a looping demo (`lantern/demo.rs`), not a sentence. Statuses
  are icon chips (`lantern/status.rs`). Controls are icons with hover
  labels. Keep strings ASCII: monogram has no curly quotes or dashes.
- **Sounds from recordings, fetched at runtime** from `assets/wnrpg/sfx/`,
  which `scripts/build-web.sh` copies beside the page.
- **Its own `Viewport`** instead of `ui::Frame`. It letterboxes to the same
  800×600 box.

Its own rules:

- The client holds only its seat's `View` and goes through the `Link`
  even in single-player. Never reach into the `Run` from the frontend
  except for GM eye.
- What is drawn as a plan, a forecast or an action comes from the same
  functions the rules use (`offered`, `brain::*_forecast`), so the
  picture cannot disagree with the rule.
- Every beat has a sound (`lantern/sfx.rs`) and a visible effect
  (`lantern/stage.rs`).
- Cells a seat has never seen are blanked in its `View`. Filter anything
  drawn or said about a cell by `view.knows` all the same.
- Soft rule: sight is normally at least as long as a walk, and where it is
  not there is something worth doing anyway (step in blind, Look out).
- A note has to earn its place: nothing that is obvious the first time it
  happens gets one.

### Ship in a Bottle

What was built, how it differs from its design, and how to film it without
touching it: `docs/SHIP_IN_A_BOTTLE.md`. The design itself, which settles
arguments: `docs/submarine/` (`RULES.md`, `LOOK.md`).

- `crates/wnrpg-heist/`: the rules, pure. `deck` (the ship as tiles), `act`
  (what anyone may do, and `foresee`), `odds` (every number, with its
  reasons), `round` (a round as a list of `Moment`s, stopping to `ask`),
  `tide` (water, lamps and what is outside), `brain` (the crew), `bot`,
  `words` (every sentence that depends on the state).
- `games/ship-in-a-bottle/src/frontend/`: `plan` and `board` (laying out a
  round), `page` (playing it), `shots` (a `Moment` as a camera, poses and
  marks), `deep` (what is in the water), `talk` (between rounds), `last`
  (the endings), `front` (the cover and the pause),
  `printer` and `shaders` (the four passes), `kit` (drawing), `sound`.
- `crates/gl-bridge/`: the one crate that may say `unsafe`, so that the
  printer can use miniquad under macroquad. Keep it that small.

House rules it breaks, on purpose:

- **Words on screen**: names, odds and their reasons, and stamped outcomes.
  The rule is that the player sees every number before committing. Speech is
  only ever runes.
- **Its own layout, filling the window**, instead of `ui::Frame`: three of
  them, for a desktop and for a phone both ways up.
- **Everything fetched at runtime** from `assets/submarine/`, sounds
  included, which are cut from recordings and never synthesised.

Its own rules:

- Odds shown are odds rolled: both come from `odds::odds`. A test holds this.
- No roll ends in nothing happening. A test holds this too.
- There is one thing the rules do that nothing on screen may hint at before
  it happens. `docs/submarine/RULES.md` says what, and
  `nothing_gives_the_death_away` checks the words. Keep it out of tips and
  release notes as well.

## Commands

```bash
cargo build                                                   # build
cargo run -p windfall                                         # run one prototype, by slug (the fast loop)
cargo run                                                     # run the menu, with all of them
cargo clippy --all-targets --all-features -- -D warnings      # lint
cargo clippy --target wasm32-unknown-unknown -- -D warnings   # lint, wasm
cargo fmt                                                     # format
cargo test                                                    # test
cargo test -p leitmotif mix:: -- --nocapture                         # audio headroom report
cargo test -p sand-nomad journey -- --nocapture           # the bot's circuit, burden, deals
cargo test -p kitchen-garden cooking                                 # the reusable cooking module
cargo test -p kitchen-garden day -- --nocapture           # Kitchen Garden's bot, coins per seed
BOT_TRACE=1 cargo test -p sand-nomad a_bot_can -- --nocapture         # ...and its hold at every stop
./scripts/build-web.sh                                        # wasm -> dist/web/, the menu and every prototype
./scripts/build-web.sh windfall                               # ...or just the ones named, at /?game=windfall
python3 -m http.server --directory dist/web 8080              # serve it
cargo bench -p leitmotif --bench sim_bench -- --quick                      # bench
cargo bench -p space-trucking --bench space_trucking_bench -- --quick           # ...and Space Trucking's
cargo test --release -p space-trucking --test space_trucking_perf -- --ignored  # Space Trucking's perf budgets
cargo run -p space-trucking --example space_trucking_convoy                      # six-client lockstep convoy
cargo run -p space-trucking -- --replay <tape>                                  # play a Space Trucking black box
cargo test --release -p amoeba -- --ignored                # Amoeba's whole-playthrough bots
cargo bench -p amoeba --bench amoeba_bench -- --quick                   # ...and Amoeba's bench
cargo test -p small-hours                                  # Small Hours' rules, pars and sounds
cargo run --release -p small-hours --example small_hours_lab                 # ...each night's par and a way to keep it
cargo test -p windfall                                     # Windfall's rules and pars
cargo test --release -p windfall -- --ignored              # ...and its slow proofs
cargo run --release -p windfall --example windfall_lab                    # ...each garden's par and the plans
cargo run -p lantern-line                                     # Lantern Line alone, from the repo root
cargo test -p wnrpg-core -p wnrpg-lantern -p wnrpg-client     # wnrpg's framework, rules, client logic
BOT_TRACE=1 cargo test -p wnrpg-lantern purposeful -- --nocapture  # ...and its balance bot's nights
cargo run -p wnrpg-sfx wnrpg                                  # rebake Lantern Line's sounds
cargo run -p ship-in-a-bottle                                 # Ship in a Bottle alone, from the repo root
cargo test -p wnrpg-heist -p ship-in-a-bottle                 # its rules, and what can be tested of its page
cargo run -p wnrpg-sfx submarine                              # rebake its sounds
cargo audit                                                   # audit
./scripts/cloud-setup.sh                                      # provision a fresh machine (docs/CLOUD_SETUP.md)
```

The web build needs `rustup target add wasm32-unknown-unknown`, and uses
`wasm-opt` from binaryen when it is on PATH.

## The Determinism Contract

The sim advances on a fixed 60 Hz timestep via an accumulator with a frame-dt
clamp, seeded through `fastrand`, and receives input only as an `InputFrame`
struct — so a given seed plus a given input sequence always produces the same
run, and rendering interpolates between the last two states using an alpha.

The sequencer is part of that contract. It is advanced by the sim, one tick
at a time, and never reads a clock; the music is as replayable as the world.
The fermata (holding Space) stops the sequencer and everything it drives
while the player keeps moving; it is gated by the sim's pool, which only
refills under the pad. Skipping a section lands on the next bar.

Do not read wall-clock time, macroquad state, or randomness from inside
`games/leitmotif/src/sim.rs` or its `song.rs`. If the frontend needs to tell the sim
something, it goes in `InputFrame`.

Space Trucking keeps the same contract with its own `InputFrame`: pointer
edges plus the toggles, splitmix RNG streams derived from the seed, and
`Cue`s that say what happened and how hard in `0..=1`, never what it should
sound like. `fast_forward` (warp and offline catch-up) suppresses cues. Do
not read wall-clock time, macroquad state or randomness from inside
`games/space-trucking/src/`; the frontend's `fresh_seed` and the `night` bit are
how the outside world gets in.

The sim has two output channels, and sound uses the second one exactly the way
rendering uses the first: the getters (`player`, `stompers`, `walls`,
`strikes`, `walls`, `spin`, `gates`, `music`) for what to draw, `Sim::cues()` for what to play. A `Cue`
says what happened and how hard, never what it should sound like. Cues live
for one `advance()` and are cleared by the next.

The rule that makes the prototype honest: the sim and the audio consume the
*same* note events. If a layer is not arranged, or the music is held, it
emits nothing, so it neither sounds nor acts. Keep it that way — never let
the world react to a note the player cannot hear, or play one the world
ignores. Every hazard is telegraphed by something audible: the note that
drops a strike, the snare that slams the gates, the riser before a dash.

The mix is measured, not hoped for. Gains live in Leitmotif's `mix.rs`, never in
`audio.rs`, so the tests that render the song offline see the same numbers
the speakers do. Add a voice or raise a gain and run the mix tests; if the
song's peak goes over the headroom, lower `MASTER` or the voice, do not
raise the headroom. Keep the game's own sounds few and in key: bells on the
motif's home note, or unpitched noise. Nothing that clashes with the band.

Difficulty is tested too. `holding_right_and_weaving_does_not_get_you_home`
is the floor and `a_careful_player_can_still_get_home` the ceiling; the
ignored `trace_the_careful_bot` prints where the bot goes and what it dies
of, for tuning.

The wider rule: any module that imports macroquad is untestable — macroquad's
globals panic under `cargo test` (a thread assert), they do not fail politely.
Logic you want tested must live macroquad-free like `sim`, `song` and
`synth` do; frontend modules get verified by playouts or eyeballs.

## House Rules

Every asset gets a `CREDITS.md` line at intake — source, author, license, URL.
CC0 first.

CI enforces hard wasm size budgets: `MAX_GAME_WASM_BYTES` for each
prototype's own file, which is what a player downloads, and `MAX_WASM_BYTES`
for the menu's, which holds them all. If a change blows one, shrink the change or retune the budget deliberately, with a comment saying
why.

Audio is on: macroquad's `audio` feature plus quad-snd's `audio.js` plugin in
`web/`, which must load after `gl.js` and before `load()` runs. A recorded
sample is an asset like any other: it gets a `CREDITS.md` line at intake.
macroquad gives you volume and looping and no pitch control, so every pitch
an instrument plays is its own buffer. In Leitmotif, `mix::all_voices` is the
list, built from the song; add a note to a score and it bakes automatically,
and the tests check that nothing plays unbaked.

**Onboard the player.** An earlier version of this guide asked for none; that
is revoked. A game with rules a player cannot guess needs a way to learn
them: a short how to play before the first game, or notes as things come up.
Keep it to one idea at a time, acted out rather than explained, skippable,
and easy to find again.

No text in the HUD (Amoeba, Lantern Line and Ship in a Bottle excepted, see above). A title and
a how to play may use words, few of them. If the HUD needs to say something, say it with a shape
the world already uses, a colour, or a key cap with one character on it.
Sand Nomad keeps to this with runes, emotes, tally marks and a burden jar. The
menu bends this once, for the names on its cards, because a shelf of unnamed
pictures stops being a menu; everything else there is drawn.

Drawing goes through `ui::Frame`, never straight to macroquad, so every
prototype letterboxes the same way. Amoeba is the exception, for its phone
layout; do not make it the precedent. A prototype that needs a camera wraps a
`Frame` rather than replacing it, as Leitmotif's `View` does.

Browsers keep the audio context suspended until a real gesture. `audio.js`
handles the resume, and the sim waits on the title screen for a first press
before the song starts, so nothing tries to sound before it can.

Two independent decoders read every sound's bytes — `audrey` natively and
the browser's `decodeAudioData` on the web — and the web one reports failure
by never calling back, which hangs macroquad's loader on a black screen. That
is why each `synth.rs` has header tests, and why Windfall's loader leaves out
a sample that fails to decode rather than waiting on it.

Space Trucking brought house rules of its own, which stand:

- Cargo is conserved: a piece the player owns never vanishes or changes
  hands except through four ceremonies — the accept lever, the Guild's hangar
  steal on docking (`Cue::Delivered`), ???'s three-for-one exchange
  (`Cue::Exchange`), and the outboard net's sweep (`Cue::Jettison`). The
  casino only ever transmutes a wagered piece, never destroys it. No drag can
  destroy anything. The ownership rule lives in exactly one place
  (`cargo::player_owned`), the drop matrix consumes it in `Sim::resolve_drop`,
  and the renderer's affordances come from `Sim::drop_targets()` — never
  restate any of them. The drag-monkey tests in `games/space-trucking/src/sim.rs`
  feed thousands of arbitrary input frames (solo and six-player) and fail the
  moment any interaction loses a piece outside those doors.
- Aesthetics are directed: `docs/space-trucking/ART_DIRECTION.md` holds the
  conceit (a worn instrument panel; screens vs metal), and all of its colour
  lives in `games/space-trucking/src/frontend/palette.rs` — a purity test fails the
  build on any raw colour constructor in its other frontend files. Follow the
  file or amend it in the same change.
- Its save string is versioned (magic `STV4`), hand-rolled in
  `games/space-trucking/src/sim/save.rs`, with no compatibility guarantees before
  1.0. Bump the magic on any breaking change; an old or corrupt save fails
  safe into a fresh game, never a panic.
- Telemetry is opt-in and local, and the consent card's wording in
  `web/index.html` must stay aligned with `docs/space-trucking/TELEMETRY.md`.
  Nothing identifying, nothing transmitted. Native builds never collect.
- Its ambient loops wait for the first press and start at zero volume, so
  nothing arrives mid-note when the browser wakes the audio context.
- The shared `web/index.html` carries Space Trucking's shell duties (the
  mirrors, the ceremony, the consent card); the game is the only reader of
  the `space-trucking/*` storage keys, and the other prototypes touch no
  storage.

See `docs/GETTING_STARTED.md` for framework and asset-source links.
