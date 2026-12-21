# Ship in a Bottle

Three hijackers have chartered a submarine and are trying to take it somewhere
its crew thinks will kill them all. Then something outside starts trying to
kill them all anyway. You lay out a round as a comic page, and other people
ruin it.

The design is in [submarine/](submarine/): [HANDOFF.md](submarine/HANDOFF.md)
for what is settled, [RULES.md](submarine/RULES.md) for the rules and
[LOOK.md](submarine/LOOK.md) for the look. This page is what was built from
them, and where it differs.

## The rules, where they differ from RULES.md

The rules are `crates/wnrpg-heist`, pure and tested, with a bot that plays
whole games. Over 300 bot games the hijackers win 64%, in a median of 11
rounds. One game in ten runs past 21.

**Filled in**, where the page left a gap:

- Water is counted in halves of a level, so that a slowed leak and a half-speed
  pump mean something. An open hatch passes half a level a round from the
  fuller room to the emptier one.
- Waist-deep water stops the engine and the ballast pumps as well as the
  computers. With the engine under water, no course can be set.
- The course and the beacon each move at most one step a round, whoever works
  on them.
- A hijacker who holds a computer can turn one hatch for free with each
  action. The Splicer can do it to any hatch of the room they are in.
- A miss hits the next person along the line, or a machine near it, or the
  hull, which then leaks slowly. The odds card says which before you shoot.
- Somebody grabbed on their way through a tile you aimed Engage at is pinned
  without a roll. The roll was for the ambush.

**Changed**, because it played badly otherwise:

- Crew can only undo the course at the helm or at the engine, never from
  comms. It puts them where the hijackers are, and it gives the Medic, who
  starts below with the Engineer, a job there.
- Engaging somebody who is already held hurts them. Without it nobody could
  win a fight, only prolong one.
- Calling a friend who has already acted costs them their next action. It was
  free.
- The thing outside goes for light and for people. A dark, empty room is the
  last place it looks, so switching a lamp off is worth something. Its strikes
  get heavier, so that nobody can hold out for ever.
- Patch and Treat share a button called Mend, because seven buttons in fixed
  places did not leave room for nine actions.
- There is no cutting through walls. The ship's mesh has no holes to show for
  it.

`docs/submarine/deck.json` puts the stairs at (0,4) and (1,4), where the mesh
has the reactor. The rules use the stairs that are drawn.

## Playing it

Play it at <https://wirenook.net/game-prototypes/?game=ship-in-a-bottle>, or
run `cargo run -p ship-in-a-bottle` from the repository root, so that it can
find its assets. Everything works with one finger, or with the keyboard alone.

| Key | Action |
| --- | --- |
| `1` to `8` | Pick an action, or a choice when the page asks for one |
| Arrows | Step through an action's targets, or through the choices |
| Enter | Do it. With nothing picked, play the round. On the page, hurry |
| Tab | Next person |
| `Q` `W` `E` `T` `Y` `U` | Turn a hatch within reach, for whoever can do it free |
| Backspace | Undo |
| Drag, wheel, pinch | Turn the ship, and go closer |
| `M`, `R` | The whole ship; back to where you were |
| Escape | Close what is open, then the cover, which is also the pause |
| `P`, `O` | Next set of inks; printed or painted |
| `N`, `J` | Sound; motion |
| `F8` | Let the bot play, for as long as you like |

Inks, paint, sound and motion are remembered. Motion starts from the
browser's reduced-motion setting.

## How it is drawn

`printer.rs` prints one picture in four passes: what is there, how it is lit,
the ship in hatched inks with its outlines, then people and marks over it. A
round is a list of `Moment`s, and `shots.rs` turns each into a camera, poses
and marks. It tries 32 angles with two lenses for each, and keeps the one that
sees everybody who matters. `page.rs` lays the panels out and leaves out what
says nothing.

A shot is framed by how tall the people in it are, from their sheets. Marks are
printed before people, which is how a noise gets behind whoever made it.

The people are six outlines before they are anybody: a wedge, a bell, a stick,
a barrel, a lollipop and a brick. Their sheets hold distances to lines instead
of lines, so the same drawing is sharp in a map and across half a screen.
`art/submarine/` makes them and the hull, with no image models.

The hull is an anglerfish. Every porthole is lit by its own room's lamp, its
eyes by the weapon room's and its lantern by the engine room's, so the ship
shows from outside what is going on inside. Pictures taken in a room leave the
fins and teeth out, or they would show through a wall that is not drawn.
`deep.rs` draws what is out there with it, and `last.rs` the endings.

The planner pins the helm and the beacon. When one is out of the picture its
pin sits on the edge and points at it. Tapping a pin goes there.

In the planner, somebody behind a wall shows through it, hatched. On the page
they do not, so a panel has only the people it is about.

The mesh has no lamps, so the game draws its own where the rules have them.

Sounds are cut from CC0 recordings (see [CREDITS.md](../CREDITS.md)) by
`crates/wnrpg-sfx/src/recipes/submarine.rs`. A sound lands when its panel
does, and the hull goes quiet just before a big one.

## Commands

```bash
cargo run -p ship-in-a-bottle
cargo test -p wnrpg-heist -p ship-in-a-bottle
# How games go, for tuning:
cargo test --release -p wnrpg-heist survey -- --ignored --nocapture
# Rebake the sounds:
cargo run -p wnrpg-sfx submarine
./scripts/build-web.sh ship-in-a-bottle
```

To look at a screen without playing up to it, build with the `script` feature.
`SHIP_SEED` picks the voyage, `SHIP_ROUNDS` has the bot play that many rounds
of it first, and `SHIP_SCRIPT` is what to press (see `script.rs`):

`SHIP_END` set to `arrived`, `overrun` or `sunk` goes straight to that ending.

```bash
SHIP_SEED=8 SHIP_ROUNDS=4 SHIP_SCRIPT="wait 1; key f8; wait 8; shot page.png; quit" \
    cargo run --release -p ship-in-a-bottle --features script
```
