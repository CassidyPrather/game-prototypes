# wnrpg

A framework for hex tactics in which everyone plans at once, built so that
odd ideas are cheap to try. The working name is "wirenook-rpg". Its first
game is the pilot, [Lantern Line](LANTERN_LINE.md), which lives in the
menu like every other prototype here.

Things this has to become, and which shaped what is here now:

1. **A toybox** for single-player experiments.
2. **A table** for friends playing something TTRPG-like over the network:
   one seat each, every seat seeing only what it should, and a GM seat that
   can change the world while the game is running.
3. **A host** for licensed content that each GM brings for themselves.

Only (1) is built. This page describes what exists, then (under
[Where it goes next](#where-it-goes-next)) how (2) and (3) fit onto it.

## The crates

wnrpg lives in `crates/` as members of this repository's cargo workspace.
That is the answer to "don't rebuild all this junk": changing wnrpg never
rebuilds the other prototypes, changing them never rebuilds wnrpg, and
every crate shares one `target/` and one `Cargo.lock`.

| Crate | What | Depends on |
| --- | --- | --- |
| `wnrpg-core` | the framework: hexes, grids, sight, simultaneous resolution, plans, rng, the host/seat seam | std only |
| `wnrpg-lantern` | the pilot's rules | core |
| `wnrpg-client` | the macroquad client: the reusable `kit` and the pilot's frontend | core, lantern, macroquad |
| `wnrpg-sfx` | the sound baker (a tool, not shipped) | lewton, hound |

The pilot is the `lantern-line` crate, `games/lantern-line/`: a 50-line
adapter from `wnrpg-client` to the `Game` trait every prototype implements,
which both its own binary and the menu's run.

Incremental debug builds measured on the development container:

| You change | You build | Takes |
| --- | --- | --- |
| a client file | `cargo run -p lantern-line` (the pilot alone) | ~0.8 s |
| a rules file | `cargo test -p wnrpg-lantern` | ~0.5 s |
| a client file | the whole menu | ~2 s |
| another prototype | `cargo run -p lantern-line` | nothing to do |

The wnrpg crates are built at `opt-level = "z"` in release, because they
are the heaviest code here: they took the menu's wasm, which holds every
prototype, from ~2.10 MB to ~2.59 MB.

## Core ideas

**Pure rules, thin client.** As everywhere in this repository, the rules
are a deterministic library with no macroquad, no clock and no ambient
randomness: a seed and orders go in, state and events come out. They are
tested headless. That includes whole nights played by bots, a check that
fog never leaks, conservation of crates, and replay determinism.

**Simultaneous plans, rigid resolution.** A turn is a short row of ticks,
and each token's [`Plan`](../crates/wnrpg-core/src/plan.rs) puts a move, an
action or a wait in each tick. A tick runs in [`PhaseOrder`]s:

- `SIMULTANEOUS` (what the pilot uses): everyone acts, then everyone moves.
- `UTOPIA`: player actions, NPC actions, player moves, NPC moves. This is
  Cassidy's Lancer house-rule order, there for the TTRPG mode.

[`motion`](../crates/wnrpg-core/src/motion.rs) resolves a phase's moves or
shoves all at once:

1. **Walls.**
2. **Heavies**, which ram rather than stop.
3. **Clashes**: same cell, everyone stops.
4. **Swaps**: forbidden.
5. **Blocks**, cascading.

A ring of movers succeeds, and so does a line following its leader. Games
add their own rules on top. The pilot adds staggers, engagement and watch.

**The seat is the unit of knowledge.** [`host`](../crates/wnrpg-core/src/host.rs)
defines `Authority` (the rules as a server sees them), `Host` (collects
orders and resolves when every seat has sent them) and `Link` (how a client
reaches a host). Every seat gets only its own `View` and only the events it
*witnessed*; anything out of sight but loud enough arrives as `Heard`.

Single-player is a `LocalLink`: the host runs in the browser tab. Nothing
in the client knows that. A networked client would hold exactly the same
data, so fog of war is enforced by construction, not by trust. That includes the
board itself: cells the seat has never seen are blanked in its `View`, so
no tooltip or menu can leak them.
`Host::edit` is the door the GM will use.

**Forecasts and intents are different things.** Forecasts are physics:
rails, growth, fire. Anyone who knows the board can work them out, so they
are always shown. Intents are minds, telegraphed one round out at most, and
only when the game says so. The pilot's foresight switch is an experiment
in exactly that line.

## The client kit

Everything in `crates/wnrpg-client/src/kit/` is game-agnostic:

- **`canvas`**: a 400×300 pixel canvas laid over the shell's 800×600
  letterboxed frame, so every art pixel is the same size.
- **`iso`**: an isometric camera over a hex plane.
  - Pointy-top hexes on a tilted plane, stood up in height levels.
  - It turns by sixths, eased. A hexagon turned a sixth is the same
    hexagon, so every resting view is as legible as the first.
  - Ground and anything laid on it (rails, plans, forecasts) are projected
    world geometry and turn with the map.
  - Tokens and features are upright billboard sprites, so pixel art never
    has to be drawn six times.
  - Picking is tested at every turn.
- **`pixel`**: filled polygons, canvas-space patterns (dither, stripes)
  that line up from cell to cell, and sprites drawn as rows of palette
  characters, baked to textures on first use.
- **`chrome`**: wirenook's dress at pixel scale. Panels have striped glass,
  a double border (ice outside, violet inside), gems at the corners, one of
  which glints now and then, and a tick ruler along the top in the panel's
  accent colour. Buttons are bevelled key caps that pulse when they are the
  thing to press. There are four-pointed sparkles and hex pips. The colours
  are the press kit's, plus a night palette, all in `palette`.
- **`text`**: words drawn *into* the pixel canvas in monogram, a 5x7
  pixel face (CC0), at whole multiples of its own pixel: 1x for body, 2-3x
  for titles. A smooth face over chunky art never sits right, so this
  overrides the website's Atkinson Hyperlegible on purpose. Large text
  doubles the wrapped text on cards. monogram has no typographic
  punctuation, so strings stay ASCII.
- **`audio`**: a bank of WAVs fetched at runtime, which stays silent until
  the first press (the browser autoplay rule). They are all fetched at once
  and in the background, so the game starts without waiting for them.

### Sound

The repository's other games synthesise their sounds. wnrpg's are
**composed**:

- **Sources.** Recordings from six CC0 packs (Kenney, rubberduck,
  artisticdude; see `CREDITS.md`) are kept in `assets/wnrpg/sfx-src/`.
- **Recipes.** `crates/wnrpg-sfx/src/recipes.rs` describes each sound as
  layers:
  - a slice of a recording, retuned;
  - a struck bell or a plucked string in E major pentatonic, the menu's
    key, wherever a sound should *mean* something;
  - wind or a whistle.
  Each recipe also sets a filter, a small room and a target peak.
- **The baker.** `cargo run -p wnrpg-sfx` renders every recipe into
  `assets/wnrpg/sfx/` with plain arithmetic. The bake is byte-for-byte
  reproducible: it was checked by baking twice.

The baked files are committed, so building the game needs no tools. They
are fetched at runtime, not compiled in, so they don't count against the
wasm budget. `scripts/build-web.sh` copies them beside the page.

## House rules this breaks, and why

- **Text on screen, sparingly.** Pictures come first: rounds are pips,
  statuses are icon chips, steps are arrows, controls are icons. Words are
  for names (in hover cards and menus), the opening title, a few terse
  onboarding notes ("Click to walk."), the log, and the night's end. Where a sentence
  would explain what something does, a looping demo shows it instead (see
  `crates/wnrpg-client/src/lantern/demo.rs`).
- **Sounds from recordings, loaded at runtime.** See above. This was asked
  for in the brief, and it is the first step toward assets that arrive
  while a session is running.
- **Its own crates, outside `src/`, and its own `Viewport`** rather than
  `ui::Frame`. The frontend is a library `games/lantern-line` wraps,
  so it can later be a networked client. It letterboxes onto the
  same 800×600 frame, so it lines up with the shell.

## Where it goes next

This section is design, not code. It records how the parts of the brief
that come after the pilot fit onto what is here.

### Networked play (the table)

**The server.** Add a native `wnrpg-server` crate: tokio and axum with
WebSockets, one `Host<A>` per table. Persist each table by serialising its
`Authority`. Messages are the `ToHost` and `FromHost` enums that already
exist, serialised with serde. The core and the pilot will need `serde`
derives for that; the core is std-only today on purpose and can take
serde behind a feature.

**The client side.** The client needs a `Link` over a WebSocket. On the web
that means a small miniquad JS plugin, vendored the same way
`quad-storage.js` is: the published `quad-net` crate is old and reportedly
weak on binary frames. Natively, a `tungstenite` thread.

**Simultaneous turns** already work the network's way. The host waits for
every seat and then resolves. Reconnection just means asking for the view
again (`ToHost::Look`).

### The GM seat

**The view.** A GM is a seat whose view is the authority's whole state,
plus edit rights. "GM eye" in the pilot's settings is a preview of that
view.

**Edits** are messages: add a token, change a cell, set a value. The host
applies them between turns through `Host::edit` and sends every seat a
`Refreshed` view. Because the rules are data plus code, almost every edit
is a data edit.

**Abstract tokens** are a kind with a name, a free-text note, an icon and
a few GM-set numbers. They take part in movement, collision and sight like
anything else, and the rules treat them as inert unless the GM says
otherwise. They cover "something I can't describe quickly".

**The GM's interface should be HTML, not macroquad.** macroquad is an
immediate-mode canvas with no text fields, no lists, no file drops and no
accessibility tree. A GM console is mostly forms, search and libraries,
which a web page does natively. The recommendation is a separate DOM page
(plain TypeScript or a small framework) on the same server protocol, next
to the canvas client. Players keep the Rust canvas; the GM gets a real UI;
the protocol is the contract between them.

### Hot-loading

**What needs hot-loading** is almost all *data and assets*: token
definitions, effect parameters, map tiles, sprites, sounds. Rust and wasm
handle all of that at runtime. Textures and sounds load from bytes
(`Texture2D::from_rgba8`, `load_sound_from_bytes`), and definitions load
from RON or JSON with serde. So the plan is:

1. **Content as data.** Kinds, effects, maps and tables become versioned
   data files. The pilot's hand-made map is already text, and its kinds
   are already plain tables. That is the seam.
2. **A content-addressed asset store** on the server. The client asks for
   an asset by hash, shows a placeholder until it arrives, and swaps it in
   the moment it does.
3. **Generated assets on demand.** The GM asks for a token; a job on the
   server (a harness or an image API) makes it; the server stores the
   result and broadcasts its hash; every client swaps the placeholder for
   the real sprite. The token is usable from the first second as an
   abstract token.

**What Rust/wasm does not do is hot-reload *code*.** If rules ever need
to change mid-session beyond data, the escape hatch is an embedded
scripting language run **only on the server**, so clients never execute
code a GM pasted in. Rhai is pure Rust and sandboxable. It is not needed
yet: a data-driven effect vocabulary (damage, push, ignite, spawn, set
value) plus GM edits covers far more than it sounds like.

**Should the framework leave Rust?** Not for the rules or the play client.
They are where the testing and determinism pay for themselves, and they
already run unchanged in the browser. The one place the brief is right to
doubt Rust is the GM interface, and the recommendation above moves that to
HTML. Bevy would bring asset hot-reload but not code hot-reload, at a much
higher compile cost, and Godot's web export is the weakest part of Godot.
Neither changes the picture.

### Content packs and licences

Content you bought (Lancer's LCPs are the model) must be handled so that
its licence is respected by construction:

- **Never in the repository or the public bundle.** A pack is imported by
  the GM who owns it, into *their* server's private store. It is served
  only to players authenticated at *their* tables, the way Foundry handles
  purchased modules.
- **Provenance travels with the content.** Every imported pack records
  title, author, version, licence name and URL, and where it came from.
  Anything shown from a pack carries its attribution in the UI, and the GM
  can see which tables use which packs.
- **Adapters, not copies.** An importer maps a pack's format (an LCP is
  zipped JSON) onto wnrpg's data kinds when the GM imports it. The
  framework ships the adapter code; it never ships the content.
- **Per-pack switches** for what its licence allows. For example: may
  players see the full text, or only the GM?

Check each pack's own terms, and Massif's Lancer third-party licence,
before building an adapter. Community discussion suggests what may be
reused from first-party material is not settled, so ask Massif in writing
before importing their own books' content. This is a design for
respecting licences, not legal advice.

### Authentication and authorisation

There must be no open signups. The solid, low-maintenance shape for a VPS
and a group of friends:

**Identity** comes from a small provider you run behind Caddy (automatic
TLS), and the app trusts it. Two good fits:

- **Pocket ID.** Passkey-only OIDC. An admin creates users or sends
  expiring one-time or signup-token links; public signup can be left off.
- **Authelia**, with a file-based user list. There is no signup at all,
  and it works with Caddy's `forward_auth`.

**Authorisation stays in wnrpg.** The server maps each identity to its
roles: which tables, which seat, GM or player, and which packs it may see.
Checking a seat against the identity is exactly the `seat` argument
`Host::receive` already takes.

**If nothing should be on the public internet at all,** put the server on
a Tailscale tailnet and share the node with friends. That needs no auth
code, but every player has to install Tailscale.

## Commands

```bash
cargo run -p lantern-line                          # the pilot, native (run from the repo root)
cargo test -p wnrpg-core -p wnrpg-lantern -p wnrpg-client   # framework, rules, client logic
cargo run -p wnrpg-sfx                             # rebake the sounds from their recipes
./scripts/build-web.sh lantern-line                # the pilot, for the web
```

[`PhaseOrder`]: ../crates/wnrpg-core/src/plan.rs
