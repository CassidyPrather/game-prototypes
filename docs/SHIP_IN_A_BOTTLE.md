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
whole games. A voyage starts one of five ways. Over 300 bot games of each, the
hijackers win 58% to 63%, in a median of 9 to 15 rounds. One game in ten runs
past 23 to 26.

| Start | What is different | Wins | Median rounds |
| --- | --- | --- | --- |
| Aboard | Two on the top deck, one below | 61% | 13 |
| Cargo | All three in the cargo hold, which leaks. The thing outside comes 2 rounds later | 61% | 13 |
| Cells | All three below, behind locked hatches. The Captain is in bed. It comes 3 rounds later | 63% | 14 |
| Apart | One in the engine room, one in the mess hall, one in weapons | 58% | 15 |
| Holed | A ballast tank is already flooding and two rooms are dark. It comes a round later | 63% | 9 |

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

**Added**: the lure. Nobody had a reason to go to weapons, so there is a lever
there now that lights the lantern on the end of the ship's lure.

- It is a 50% roll, +20 for an engineer and −30 for somebody who is held.
- Whatever is outside takes the lantern instead of striking a room, and then
  leaves the ship alone for 4 rounds, or 2 if the roll failed.
- There is one lantern. Shooting the lever puts it out for good.

It does not change how often the bot wins, but it is another way to: with the
lure, the time spent in weapons goes from 11 person-rounds in 300 games to
about 650, and in the cargo start to over 2,000.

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
- You cannot engage somebody you are already holding, and patching a leak that has
  been half patched holds it whatever the roll. Both could end in nothing
  happening.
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
eyes by the weapon room's. Its lantern lights when somebody lights the lure,
and is gone once it has been taken. So the ship shows from outside what is going
on inside. Pictures taken in a room leave the
fins and teeth out, or they would show through a wall that is not drawn.
`deep.rs` draws what is out there with it, and `last.rs` the endings.

The planner pins the helm, the beacon, and the lure once there is something to
feed. When one is out of the picture its
pin sits on the edge and points at it. Tapping a pin goes there.

In the view of the whole ship, room names keep off people. On a phone held
upright, only rooms with something going on in them are named. All of them can
still be tapped.

In the planner, somebody behind a wall shows through it, hatched. On the page
they do not, so a panel has only the people it is about.

The mesh has no lamps, so the game draws its own where the rules have them.

### How much to make of it

`stakes.rs` gives every moment a size: aside, plain, big or splash. What it
weighs is what was riding on it: whether it can win or lose the voyage, whether
somebody goes down, and how unlikely it was. A lamp switched off on an 85% roll
is a small panel with a small caption. The last step of the course is a splash.
Size decides how much of the page a panel gets, how it is lettered, how far the
camera pulls in, how big the gauge is and how loud it lands.

Words follow from it. An aside says nothing. A plain moment has a caption in a
corner. Only big ones and splashes are shouted, in letters set one by one, and
a splash gets a burst behind it. `words.rs` has the lines.

A roll is a pressure gauge (`dial.rs`). The coloured part of the face is the
chance, the needle lands on what was rolled, and the number under it is the
same one the card showed. A ribbon marks a near miss, a long shot that came off
and bad luck.

### Before a voyage

The cover is a magazine cover, with drawings of its own for the three on it.
The first time, `brief.rs` then shows how it goes in four panels. After that,
each voyage opens on the three of them, what they are for, and a line about how
they got aboard.

### The alphabet

`letters.txt` is the alphabet, drawn as strokes. The same strokes are the runes
in balloons, the ones behind a crash and the ones round the cover. The comment
at the top of it says how the shapes were chosen.
`art/submarine/letters/font.py` makes two installable fonts of them, and
`art/submarine/letters/specimen.png`, which shows them all.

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

`SHIP_OPENING`, 0 to 4, picks the start from the table above. Without it the
ship starts as Aboard.

`SHIP_END` set to `arrived`, `overrun` or `sunk` goes straight to that ending.

```bash
SHIP_SEED=8 SHIP_ROUNDS=4 SHIP_SCRIPT="wait 1; key f8; wait 8; shot page.png; quit" \
    cargo run --release -p ship-in-a-bottle --features script
```
