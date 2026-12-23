# Submarine heist: look, camera, motion, sound

`reference/index.html` shows the screens. `reference/live.html` shows the ship, drawn live, from the hull and the cast it was designed with, which are kept in `reference/kit/`. The game's own have changed since: see [SHIP_IN_A_BOTTLE.md](../SHIP_IN_A_BOTTLE.md). This page explains the rules behind them.

## The palette rule

**The ship and the people never share inks.**

| | The ship | People |
| --- | --- | --- |
| Colour | muted: every ink is pulled a fifth to two fifths of the way to one quiet tone | full strength |
| Lines | thin, in a soft tone | heavy, in the darkest ink |
| Edge | none | a light rim outside the line |
| Fire colours (orange, red) | never | hijackers; red is harm |

Other rules that hold in every palette:

- Every colour on screen is one of the palette's inks. Tone between them comes from hatching, or from paint if the palette asks for it.
- Hijackers wear the fire side of the palette and crew the sea side. Shapes tell them apart too, so colour is never the only clue.
- Brightness means light. Darkness means a lamp is out. Blue-green that moves is water.
- The interface uses the same inks: paper, ink, one highlight, and fire for "this is your chance of success".

**Test it with a greyscale screenshot and a squint.** The people should still come first.

### Seven palettes

`palettes.json` holds them all. The first is the lead. Cassidy hasn't chosen.

| Id | Name | Idea |
| --- | --- | --- |
| `tideh` | Brass and tide, half painted | the follow camera's colours and light, with hatching over half of it |
| `tide` | Brass and tide, hatched | the same inks, printed only |
| `tidep` | Brass and tide, painted | closest to the original follow camera |
| `fire` | Cold water | the ship all in blues, so the only warm things are people |
| `night` | Night shift | violet dark, for a game that lives in lamplight |
| `nook` | Wirenook's own | the website's dress |
| `five` | Five inks | the strictest: ink, blue, aqua, sand, coral, plus skin |

`P` should flip between them at any time, in every screen, without a reload. `paint` is the mix between printed (0) and painted (1). Expose that on a second key too.

Format: `ship[key]` is `[deep, shade, base, high]`. `cast[ink]` is `[deep, shade, base]`. Ship colours in the file are already muted.

## The printer

Four passes, all in `live.html`, all WebGL 1.

1. **What's there.** Draw the ship into a texture: view normal, paint key, which way the surface faces, room.
2. **How far, how lit.** Draw it again: depth in 16 bits, light level on a log scale, and how much of the light is cool.
3. **Print.** For every pixel, split light into four tones of its paint. Between two tones, cross-hatch. Hatching angles depend on which way the surface faces, so floors, side walls and end walls each have their own. Then add lines wherever depth, normal or paint jumps.
4. **People.** Draw each as a standing sprite. Compare depth by hand. If something is in front, draw them as a hatched shape in their side's colour.

Two details that matter:

- Lamps light only their own room. The mesh knows each vertex's room, so this is one comparison and needs no shadows.
- The line between wall and wainscot is worked out in the shader from height. Don't bake it into vertices.

In macroquad, use a `Material` per pass and two render targets. If drawing the ship twice is too slow on phones, cut the far rooms first, then the resolution of passes 1 and 2.

### People

Each sheet cell holds numbers, not colours:

| Channel | Holds |
| --- | --- |
| R | costume ink, 0 for none, else 1 + its index in `costume` |
| G | light on the figure. Above .46 is lit, above .17 is shade, below is deep |
| B | distance to the edge of the nearest drawn line. Above a half is inside it |
| A | distance to the edge of the outline, likewise |

- B and A are distances, so the shader cuts both lines at whatever size the figure is. The same sheet works at 60 pixels tall and at 800.
- R is a number, not a colour. The shader reads the four nearest pixels and takes a vote. Don't let the sampler blend it, and don't premultiply.
- Cells are trimmed and packed. `cells` says where each is and how far it was cut.
- Faces have a sheet of their own, `<name>-face`, at three times the detail.
- Columns run in the order of `yaws`. Yaw 0 faces the camera. Mirror for 225, 270 and 315.
- `foot` is where the sole sits in the cell.
- Animate at 8 to 10 drawings a second. Holding a drawing longer looks better than adding more.

## The camera

The big panel is a live view of the ship, and the player can always move it.

- **Drag** turns. **Wheel or pinch** pulls in and out. Double-click or `R` goes back to the suggested angle.
- **Picking an action moves the camera** to the best angle for that choice, in about a third of a second, easing out. Score candidate angles by: every valid target visible, faces toward us, nobody's head cut off, the room's far wall behind them. Take the best.
- If the player has turned the camera themselves in the last few seconds, don't take it from them.
- **Whatever is in the way dissolves**, in an ellipse around whoever you're with, with a dotted edge: the hull, near walls, ceilings. Never floors, unless they're above.
- **Pulled all the way back**, the near side of the ship is gone and both decks show. Tap a room to go there. This is the map.

## The page

A round is one page. It is drawn panel by panel.

**Laying it out**

- Two or three rows. Reading order is always left to right, then down.
- A roll that mattered, or a thing that went wrong, gets a bigger panel. Walking gets the smallest, or shares one.
- Slant the gutters between panels in a row. Keep rows straight.
- At most eight panels. Merge dull ones first.
- An interruption's panel lands crooked, over its neighbours, and the page waits.

**Bringing panels in**

| Entrance | Use | Time |
| --- | --- | --- |
| Slam: from 1.5× and 5° to flat, with a small overshoot | hits, grabs, doors | .42 s |
| Slide from the right | running, arriving | .42 s |
| Drop from above | noticing, water | .42 s |
| Tilt in from the side | something going wrong | .6 s |

- The picture inside starts to move about .3 s after its panel lands.
- One panel starts at a time. The next starts when the last one's key pose has landed, usually 1.1 to 1.5 s later.
- A whole round should run 7 to 10 s. Space skips to the next panel. Holding it skips to the end. There is no speed setting.

**Inside a panel**

- Act on threes: a wind-up held long, one or two fast drawings, an impact held, then a settle. The reference holds Breaker's wind-up for 330 ms and the strike for 70.
- The camera pushes in through the wind-up and kicks on the impact.
- After it has played, a panel holds still. Only water, screens and lamps keep moving.

**Shots**

| Action | Shot |
| --- | --- |
| Breach | low, from the hinge side, tilted 10° |
| Noticing | close on the face, turning to us |
| Using a computer | past the screen, lit by it |
| Running | low and ahead of them, coming at us |
| Patching | from inside the leak |
| Grab | level, both in frame, tilted the other way to the panel before |
| Shooting a lamp | from under the lamp, the shooter small in the hatch |
| Order | over the target's shoulder, then the target's face |
| The thing outside | wide, the ship small. Let the eye open slowly |

Before using a shot, check that the subject isn't hidden and the camera isn't in a wall. If it is, try the mirror image, then a wider lens, then the next shot on the list.

**Marks on top**

- Sound effects are runes, big and tilted, one or two per page. They go behind the people, so they can be as big as the noise.
- Speech is runes in balloons, at most one per panel.
- The roll goes in a corner of its panel. It is a gauge now, not a bar.
- Outcomes are stamped in plain words only when the picture can't say it: "Going nowhere", "Lights out!". How loudly depends on what was at stake: see [SHIP_IN_A_BOTTLE.md](../SHIP_IN_A_BOTTLE.md).

## Between rounds

Cut to two faces or fewer, large, with the room behind them flattened to two tones. Runes in balloons, a pip per syllable, pitched by who is speaking. Three lines at most, skippable from the first frame.

## Interface

- Type: Dela Gothic One for names, numbers and shouting. Zen Kaku Gothic New for everything else. Both are under the SIL Open Font License.
- Panels have square corners and a 4-pixel line in the darkest ink. Only speech is round.
- Action buttons: a circle for moving, a diamond for force, a square for machines, a speech bubble for Order, a small plain one for Focus. Each has its own colour.
- The order of the buttons never changes. Order's place is there even when it's empty.
- Odds are a bar split at the chance of success. Under it are two short lines: what you get, and what you get instead. Then the reasons.
- Per person, always visible: their face and both actions, each with its odds.
- Touch targets are at least 44 pixels. On a phone everything you tap is in the lower half.

## Sound

Sound has been the weak part of past games here. The proposal is to stop scoring events and **score the page** instead.

- A panel landing is the beat: one paper-and-wood hit, pitched down a step for each panel in the round. The page has a rhythm before anything else plays.
- Each panel gets **one** sound, on its key pose. Cut everything else.
- Leave a gap of silence before an impact. 120 ms is enough.
- One constant bed: the hull. It creaks more, and lower, with every flooded room. That replaces the hull meter, in a way you feel.
- Each person has a pip voice: one short recorded sound, three pitches.
- Build them from recordings with the `wnrpg-sfx` recipe baker. Don't synthesise.
- No music until the thing outside arrives. Then one held note.

Every sound needs a matching picture, so the game can be played muted.

## Motion off

With reduced motion, panels appear in place and hold their key pose. Nothing shakes, and water doesn't move.
