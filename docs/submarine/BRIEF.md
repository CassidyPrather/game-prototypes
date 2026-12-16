# Submarine heist: what the brief asks for

A checklist drawn from Cassidy's notes and two rounds of feedback. Where later feedback changed an earlier note, only the later one is here.

## The story

- Three hijackers, three crew. The numbers may change.
- The hijackers must redirect the submarine to a point on the ocean floor.
- The crew care most about staying alive. They want to send a distress beacon, and once it's out they stall.
- A few turns in, something fantastic outside attacks. It should strain resources until hijacking and surviving can't both be done at full effort.
- The puzzle is juggling everyone's incentives well enough to arrive.
- Slightly fantastic, grounded in modern technology, somewhere in the Pacific.
- Hijackers generally win fights. Crew are better at running the ship.

## The ship

- Square grid, two decks. Rooms from 2×4 to 4×6. Hatches take up a tile of their own.
- Hatches are open, locked or sealed, and working them is central.
- Two computers: course, distress, hatches, lights, ballast. Crew use them better than hijackers.
- Machines can be wrecked and repaired. So can the outer hull.
- Cover, and floors that cost extra to cross.
- You can shoot the lights out.
- `deck.json` already meets every placement rule in the brief. A script checked it.

## Playing it

- Two actions a turn, with no tick-by-tick movement.
- Something useful to do in place of waiting, given less emphasis than the rest.
- Aimed actions resolve before movement.
- Targets can be people or tiles. Some actions may take only one kind.
- Interruptions are fun, have rules of their own, and are always shown as a stagger.
- A hologram shows what the planned round might look like.
- Abilities are colour-coded, in fixed places, on number keys and the mouse.
- Needing a target moves the camera to the best-looking angle that still shows everything you might pick.
- Every change on screen has motion and a sound.

## How it looks

- 2.5D: a modelled ship, animated standing sprites for people, illustrated rather than pixel art.
- An animated comic book, with fluid camera moves and split cameras.
- Walls and floors in the way dissolve, get hidden, or show what's behind them as a coloured shape or outline.
- Between rounds, staged scenes of what happened, and visual-novel cut-ins.
- Dialogue in lojban, drawn in the rune alphabet, with voice pips.
- Desktop and phone, mouse and finger, as a web build.

## Still open in the brief

- Character designs, the setting's details, and a name. The code shouldn't assume any of them.
- Sound. Past projects struggled with it, and something about the approach has to change. LOOK.md proposes one.
