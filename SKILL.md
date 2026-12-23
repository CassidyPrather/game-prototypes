---
name: game-prototypes
description: Cassidy's small game prototypes behind one menu — Rust + macroquad, wasm, static deploy
---

# game-prototypes

Small game prototypes in Rust and macroquad, built to wasm and served as a static page. Each is its own crate, `games/<slug>/`, and is played alone at `?game=<slug>`. The root crate is a menu of them all. Code is AGPL-3.0-or-later.

Read `docs/<GAME>.md` before changing a game: its rules, where its code is, and what must stay true. It wins over this file where they differ. `docs/NEW_GAME.md` is how to wire a new one in, or start a big one elsewhere.

## Making or repairing a game

Spend Cassidy's time last. Only she can say whether she would start a game, whether she would play it again, and whether it looks and sounds right. Ask her those three things and nothing else. Decide the rest and write down what you decided.

If the point is a module or a framework, as with Kitchen Garden and Lantern Line, a test bench will do. A demo meant to be played goes through the stages like any other game.

Start `docs/<GAME>.md` with these lines, before any code:

- Her idea in her own words, if she had one, and how you read it. Leitmotif built something else.
- What the idea does that a plain switch could not. If the answer is nothing, it is decoration.
- The one game you are copying from, and the exact part.
- What the player wants, and what they see that makes them want it.
- What the player decides every ten seconds.
- What you cannot judge.

"Not like the last one" is not an answer to any of these. Past complaints say what to avoid, not what to aim at.

### Stages

1. **Want.** Build two to five first minutes on one page. Each offers a different thing to want, not one want in five dresses. Something happens that makes the player want it before any rule is explained, and the core is how they get it. *Ask: which would you keep playing? "None" is an answer.*
2. **Core.** Grow the one she picked into five minutes. Write the rules in the game's library, so bots can play them. *Ask: again, or no?*
3. **Look and sound.** Show one screen two or three ways, and ten seconds of its sound two or three ways. Aim each at a different named game, and label them only A, B and C. *Ask: tap one of each, or none.*
4. **Finish.** Polish, wire it in, and run the checks again after adding content. Open a pull request; merging it deploys. Ask nothing more.

Until stage 3, use flat shapes and no sound: plain, but tidy and readable. Cassidy's whole verdict on Kitchen Garden is that it looks awful and she has not played it.

A "no" means a different idea, not a patch: go back to stage 1. After two "none"s at stage 3, stop. It needs a person's art or a reference from her.

To repair a game, find the cause and start at its stage. Fix what the checks find without asking. If the core changes, ask stage 2's question again.

| She says | Cause | Stage |
| --- | --- | --- |
| "I don't care to figure that out" | Nothing to want. The puzzle may be sound | 1 |
| Choices don't matter, or one lazy plan wins | The core was never shown to be a game | 2 |
| Easy, then a wall | Difficulty was proven possible, not shaped | 2 |
| Overwhelming, or no idea what to do | Strangers are dropped in cold | 2 |
| Stunted look or sound | No target, and no judge but you | 3 |
| It fixes the last game and is dull | It was built from complaints | 1 |

### Before you ask

All of these, every time:

- From stage 2 on, `./scripts/bots.sh <slug>` is clean. Flags it prints as `known` count, unless Cassidy accepted them.
- **A stranger gets it.** Show a fresh agent only screenshots of the first minute, and nothing about the game. Ask what they want, what they can do, and what just happened. "Nothing" or a wrong answer sends you back. You wrote the rules, so it cannot be you. If you cannot start an agent, say in the ask that this was not done.
- You played it to the end by touch, at 412x860. Without a phone, Playwright's Chromium with `has_touch` and `is_mobile` does it: look at each screen before the next tap.
- It opens from one link or one file (`./scripts/pack-web.py`).
- You know of nothing wrong that you could fix.
- Each answer would change what you do next. Otherwise do not ask.

An ask fits on a phone without scrolling: the link, one sentence, the question, the answers as single words. Put any report behind a link. Only one message waits for her at a time, with at most three asks in it. If she stops partway, that is a no; note when she stopped. If she is asleep, busy or silent, leave the game parked. Do not ask again, polish it or publish it.

### What the checks can say

`./scripts/bots.sh` flags a goal that idling or random play reaches, a rule or choice that changes the result by less than 10%, a headline rule that most levels do not need, and any level past the lessons that random tinkering wins within 1,000 tries. Change or delete what it flags. To add a game, implement a trait from `crates/bots`.

- `GOAL` is what the screen tells the player. In an idle game, make it something waiting alone cannot get. `RULES` is everything the game teaches, and leaving one out hides it.
- The idle bot does the laziest thing that might work: waiting, or hiding in a corner.
- Hard is not good. For a puzzle, also count its solutions with its idea forbidden: if some are left, the level does not need the idea (Small Hours' `ideas.rs`). For an action, watch a bot that does its best each turn and never plans ahead.
- Give the bots everything a player may use, not only the least that wins. Spare help hides a shortcut.
- If a rule is inert, first check that the bot uses it. If a choice goes better at random, it is not a choice.
- It averages whole games. Where a choice comes up often, also replay one game with a single choice changed. Sand Nomad's payments pass the average, yet about two in three change almost nothing.
- A new game's `KNOWN` list is empty. Only Cassidy adds to it. The old games' lists are what was wrong on the day the checks arrived.
- Never set a score mark from a bot, then test that the bot earns it.

Clean output is not a good game. Small Hours' solver proved every night fair, and most were dull. No bot can tell that nobody would start a game. A stranger who wants nothing rules one out, but only Cassidy starting it and going on rules one in.

## Words and teaching

Every game may use words. "No text" is Space Trucking's rule, for its own reasons, and no other game inherits it. Keep to labels and short sentences. A story does not rescue a weak core.

Teach each rule at the moment it is first needed, one at a time, and let the player find it again later. Pages of rules before the first move do not count as teaching. Show only what the current decision needs.

## Taste

- Do not take taste from wirenook.net. It was tried and it was not enough: Small Hours came of it. Read a game's own reflection (linked in the README) before repairing that game.
- The shelf of good and bad examples: not made yet. Link it here.
- You cannot hear, and you judge your own pictures too kindly. Measure clipping, but never report that something sounds or looks good.
- Prefer recordings and image files to synthesis and shapes in code. Fetch them at runtime, as Lantern Line does its sounds (`build-web.sh` copies them beside the page), so the wasm budget is no reason to squeeze them.
- Do not reach for a pentatonic scale. The menu and four of the games use one, and they blur together.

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

The web build needs `rustup target add wasm32-unknown-unknown` (where rustup is blocked, Ubuntu's `libstd-rust-<version>-dev-wasm32` with the matching `rustc` and `cargo` works), and uses `wasm-opt` if it is on PATH. Native Linux builds need `libasound2-dev`. A push to `main` deploys. Each game's own tools are in its doc.

## Code rules

- **The library half is deterministic.** A seed and inputs go in, one fixed tick or one command at a time. State comes out for drawing, and `Cue`s for sound: what happened and how hard, never what it should sound like. It never reads a clock, macroquad or outside randomness. Anything that imports macroquad panics under `cargo test`, so logic worth testing lives here.
- **The picture comes from the rules.** Previews, forecasts and highlights call the rules' own functions, and drawing and hit-testing share one layout.
- **Draw through `ui::Frame`,** which is 800x600: on an upright phone a 30-unit button comes out 15 pixels wide. A game meant for phones needs an upright layout of its own, as Amoeba and Small Hours have. Lantern Line has its own `Viewport`. A game with a camera wraps a `Frame`.
- **An animation never holds up a press.**
- **Every asset gets a `CREDITS.md` line at intake:** source, author, license, URL. CC0 first.
- **CI enforces wasm budgets,** `MAX_GAME_WASM_BYTES` for each game and `MAX_WASM_BYTES` for the menu. If a change blows one, shrink it or raise the budget with a comment saying why.
- **Sound.** Browsers stay silent until a real press, so nothing may need to be heard before one. macroquad cannot change pitch, so each pitch is its own buffer. The browser reports a sound it cannot decode by never calling back, which hangs the loader on a black screen: test WAV headers, and skip a sample that fails, as Windfall does.
- **Load order in `web/index.html` matters.** It says why.
- The slug never changes once published. wirenook.net/games is the public list, kept in the site's repository, and has to agree with the menu.
