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
whole games. Over 300 bot games the hijackers win about 60%, in a median of
11 rounds.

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

## Commands

```bash
cargo test -p wnrpg-heist
# How games go, for tuning:
cargo test --release -p wnrpg-heist survey -- --ignored --nocapture
```
