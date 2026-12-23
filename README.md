# Game Prototypes

Cassidy's small game prototypes, in Rust and [macroquad](https://macroquad.rs/), compiled to wasm and deployed as a static page. Play them from <https://wirenook.net/games/>. Each link there downloads only the game it opens. A menu of all of them is at `wirenook.net/game-prototypes/`, which nothing on the site links to. Native desktop builds work too.

New games start here too: a small one as another prototype, a big one from a copy of this repository. See [docs/NEW_GAME.md](docs/NEW_GAME.md). [SKILL.md](SKILL.md) is the guide for the agents that make them.

## The menu

`cargo run`, or the page without a `?game=`, opens on a carousel of prototypes in [wirenook's style](https://wirenook.net/style/). Each window holds the game's own emblem and its name.

| Key | Action |
| --- | --- |
| Arrows, WASD, mouse wheel | Move along the carousel |
| Enter, or click the centre window | Start that prototype |
| Click a window peeking in at the side | Bring it to the centre |
| Escape | Leave a prototype for the menu (Amoeba first spends it closing its own panels) |
| The back arrow in a corner | The same, on a screen with no Escape key |

Leaving a prototype only pauses it. Leitmotif and Kitchen Garden are **delisted** (`GameId::delisted`): they open by direct link, or by pressing on past an end of the carousel five times in a row.

With `?game=<slug>` there is no menu behind the game, so there is no back arrow and Escape does not leave. The browser's back button does.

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

Each game gets a **reflection**: a post on wirenook.net about what it was trying to do and what came of it. The website owns them and this repository only links to them. When a new one is published, link it here and at the top of the game's doc.

| Game | Slug | Reflection |
| --- | --- | --- |
| Leitmotif | `leitmotif` | [Leitmotif](https://wirenook.net/blog/reflections/leitmotif/) |
| Sand Nomad | `sand-nomad` | [Sand Nomad](https://wirenook.net/blog/reflections/sand-nomad/) |
| Space Trucking | `space-trucking` | [Space Trucking](https://wirenook.net/blog/reflections/space-trucking/) |
| Kitchen Garden | `kitchen-garden` | [Kitchen Garden](https://wirenook.net/blog/reflections/kitchen-garden/) |
| Amoeba Roguelike Remastered | `amoeba` | [AmoebaRL](https://wirenook.net/blog/reflections/amoeba/) |
| Small Hours | `small-hours` | [Small Hours](https://wirenook.net/blog/reflections/small-hours/) |
| Windfall | `windfall` | [Windswept](https://wirenook.net/blog/reflections/windswept/) |
| Lantern Line | `lantern-line` | [Lantern Line](https://wirenook.net/blog/reflections/lantern-line/) |

## Working on it

A cargo workspace with one crate per prototype in `games/<slug>/`, so working on one never rebuilds another. `crates/` is what they share, `src/` is the menu, and `web/index.html` picks which wasm to load. In each game the rules are a pure, tested library, and a thin macroquad frontend draws them. [SKILL.md](SKILL.md) has the map, the commands and the code rules. Each game's own tools are in its doc.

You need [Rust](https://rustup.rs/), and on Linux ALSA's development files (`libasound2-dev` on Debian and Ubuntu, `alsa-lib-devel` on Fedora). Without them the link step fails with `unable to find library -lasound`. `./scripts/cloud-setup.sh` installs everything, with Blender and GIMP for making assets ([docs/CLOUD_SETUP.md](docs/CLOUD_SETUP.md)).

```bash
cargo run -p windfall             # play one prototype
cargo test -p windfall            # test it
./scripts/bots.sh windfall        # let bots play it, and say what does not matter
./scripts/build-web.sh windfall   # build it for the web, into dist/web/
git config core.hooksPath .githooks    # format before every commit
```

## License

AGPL-3.0-or-later. Third-party files are listed in [CREDITS.md](CREDITS.md).
