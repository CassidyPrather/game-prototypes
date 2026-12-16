STATUS: READY

# Submarine heist: handoff

For the Claude session "ship-in-a-bottle", from Cassidy's design session, 15–16 December 2026.

Three hijackers have chartered a submarine and are trying to take it somewhere its crew thinks will kill them all. Then something outside starts trying to kill them all anyway. You plan a round, and it plays back as a comic page.

Build the playable demo in this repository. Cassidy is asleep, so make reasonable calls, keep going, and leave questions in the PR.

| Read | For |
| --- | --- |
| This page | what is settled, what is open, what to build in which order |
| [RULES.md](RULES.md) | the round, odds, Order, interruptions, water, light, the crew's minds |
| [LOOK.md](LOOK.md) | palettes, the printer, the camera, the comic page, motion, sound |
| [BRIEF.md](BRIEF.md) | what the original brief asks for, as a checklist |
| `reference/index.html` | the screens, working. Serve the folder and click through a round |
| `reference/live.html` | the ship, live in WebGL 1, with the shaders to port |

Serve them from the repository root with `python3 -m http.server`, then open `/docs/submarine/reference/`.

**Still arriving on this branch**, over the next hour or two: the character sheets in `assets/submarine/cast/`, and `reference/index.html` with its pictures. Start with the rules and the ship, which need neither, and fetch again when you get to people. This paragraph goes away when everything has landed.

## The idea in one line

**You lay out a comic page, and other people ruin it.** Planning fills panels. Playing the round draws them. An interruption is a panel going wrong, and you get to decide how it goes wrong.

When a choice isn't covered here, pick the one that makes that line more true.

## Settled by Cassidy

Don't reopen these.

- **The comic page is the direction** (very close to ideal already), and its panels must animate: they arrive one at a time, and their contents move.
- **Characters are large on screen.** That is why the follow camera beat the dollhouse and the chart table.
- **The follow camera's look is the fallback**: painted light, teal and cream and wood. If hatching and that look ever conflict, the follow camera wins.
- **Cross-hatching and comic stylisation**, if one strict palette covers the whole game.
- **The palette is not chosen yet.** She wants to compare several. Ship them all, with a key to flip between them during play. See LOOK.md.
- **People pop, the ship does not.** In an earlier test the walls and doors stole the show. The ship gets muted inks and thin soft lines. Full colour, heavy outlines and the light rim belong to people.
- **Actions can fail, and show their odds.** Lantern Line had too little chance in it.
- **Order** is a contextual action: for one action, command a crew member who is threatened enough, with odds that depend on the situation.
- **Being interrupted offers context-sensitive reactions**. It can be lopsided: enemies who get interrupted can just stagger.
- **A breach floods a room, slowly.** There is no hull meter.
- **Action buttons look different from each other**, and stay in the same place.
- **The runes stay.** Lojban in the Space Trucking alphabet, with voice pips.
- **Interface detail at the dollhouse's level**: who is doing what, with both actions visible per person.
- **No half, normal and double speed control.**
- **No Meshy, Tripo or similar.**
- **Her rule against diffusion stands by default.** The code-drawn look is good enough that she may never need it. Never use raw output from an image model as an asset.

### Words to keep out of the game

She read these and disliked them. The pattern is copy that explains the interface, or rules text written as prose.

- "Step in before anyone moves. If he tries to leave, he staggers."
- "2 steps"
- "Move: the deck tips toward you so you can tap a tile."
- "Medic, below", when the Medic is visibly below

Write what happens, in as few words as will do: "He's pinned this round". If a picture already says it, say nothing.

## Raised in review

Notes from a second reader, which shaped the design.

- Players may not follow the page at first. So panels arrive one at a time, in order, and planning groups them by person.
- The player controls the camera. Drag turns it, the wheel or a pinch pulls back.
- There is always a way to see everything. Pulling all the way back opens the whole ship from the side.
- It needs to feel like a submarine, beyond the background. Water, pressure and darkness are the things that build up over a game.
- Posing dolls and the chart should only support the rest. They are not in this version.
- The Sand Nomad motives are a detail for later. They are not in this version.
- Fog is only nice if you can see past it. Dark rooms stay visible, in dark inks. Nothing is blanked out.

## Proposed, not approved

These are the design session's calls. Change them if they play badly, and say so in the PR.

- The numbers in RULES.md.
- Who has which job, and the working names Breaker, Splicer and Medic.
- The lead palette, "Brass and tide, half painted".
- Focus adds 20 points to your next roll.
- The order a round resolves in.

## Build it in this order

Each step should leave something that runs.

1. **Rules.** A pure, tested crate beside `wnrpg-lantern`. `wnrpg-core` is hexes only, so this needs square cells and two decks. Put shared parts in core only if Lantern Line's tests still pass unchanged. Include a bot that plays whole games.
2. **The ship, drawn.** Port `live.html` to macroquad. Every shader in it is GLSL ES 1.00, for the WebGL that macroquad targets on the web.
3. **Planning.** Pick a person, pick an action, see odds, fill a panel. Number keys, mouse and touch. Include a hologram of the planned round.
4. **The page.** Play the round as panels, using the shot list in LOOK.md. Check that it reads without sound and without words.
5. **Interruptions and Order.**
6. **Water, lamps, and the thing outside.**
7. **Between rounds:** cut-ins with runes and pips.
8. **Phones**, portrait and landscape, then sound.

Stop and polish step 4 before moving on. It is what the demo is for.

### Check before you call it done

- A stranger can tell who did what in a round from the page alone.
- In a greyscale screenshot, the people are still the first thing you see.
- Every number that decides something is visible before you commit to it.
- No roll ends in "nothing happens".
- It can be played with one thumb on a 390-wide phone, and with a keyboard alone.
- `F8`, or similar, plays rounds with no one watching, and the bot finishes games both ways.
- The repository's own checks pass (`docs/NEW_GAME.md`, step 7).

## What is in the kit

Everything here was made by code in this project. Nothing was downloaded or generated by an image model.

| Where | What |
| --- | --- |
| `assets/submarine/ship.bin`, `ship.json` | the ship: both decks, every room furnished, 14 doors in three states. Each vertex knows its paint, room and part |
| `assets/submarine/cast/*.png`, `*.json` | six people, eight directions, walking, running, working, staggering and more. They store ink numbers, not colours |
| `assets/submarine/palettes.json` | seven palettes, ready to load |
| `docs/submarine/deck.json` | the deck plan as data: rooms, doors, ladders, stairs, computers |
| `art/submarine/` | the scripts that made all of it, and a README for running them |

The sheets and the mesh are placeholders good enough to ship a prototype on. Real character designs may replace them later, so keep the loader ignorant of who anyone is.

Any CC0 texture or recording you add needs a `CREDITS.md` row.

## Housekeeping

- Work on your own branch off this one, and open a PR to `main`. Don't merge it yourself.
- Use `submarine-heist` as a working slug and keep the game `delisted` until Cassidy names it. Slugs are permanent once published.
- Fetch assets at runtime, as wnrpg does with its sounds. The wasm budget for one game is 1.3 MB.
- This game breaks some house rules on purpose: words on screen, its own viewport, and sounds loaded at runtime. Record that in `SKILL.md`.

## Questions for Cassidy

Don't wait for these. Build the default and list them in the PR.

1. Which palette? Default: the lead, with the flip key.
2. Does the game need its own name and people now, or later? Default: later.
3. Are three hijackers and three crew right? Default: yes.
4. How dark should losing be? Default: the ship settles on the bottom, and the last panel stays open.
