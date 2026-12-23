# Submarine heist: where the art comes from

Everything is code: people are signed-distance shapes turned into meshes, the ship is carved from its deck plan, and a printer turns light and ids into ink. No image models, no downloaded art.

## What the game loads

Two scripts write straight into `assets/submarine/`. Neither needs Blender.

```bash
pip install numpy scipy scikit-image fast-simplification opencv-python-headless moderngl pyoxipng
cd art/submarine
```

| To get | Run | Takes, on four cores |
| --- | --- | --- |
| the hull, an anglerfish round the same rooms | `python3 vessel.py` | 5 s |
| everybody's sheets and faces | `xvfb-run -a python3 atlas.py` | 4 min |
| one person's | `xvfb-run -a python3 atlas.py medic` | 1 min |
| the three drawings on the cover | `xvfb-run -a python3 atlas.py --cover` | 1 min |
| a look at some poses and faces, without writing assets | `xvfb-run -a python3 atlas.py --look /tmp/look 'medic:idle,grab' 'medic!glad'` | seconds |

| File | Holds |
| --- | --- |
| `vessel.py` | the outside of the ship, and its paints in all seven palettes. The rooms in `ship.bin` are left as they are, but for the lever in weapons that lights the lure. The lantern on the end of it is a chunk of its own, so the game can take it away |
| `crew.py` | the six people: bodies, clothes, tools, poses |
| `atlas.py` | their drawings: ink, light, and how far each pixel is from a line |
| `letters/font.py` | the alphabet as two fonts you can type in, and `specimen.png`. The letters themselves are in the game, in `src/frontend/letters.txt` |

**Keep the outlines apart.** Each person is one shape before they are anything else: wedge, bell, stick, barrel, lollipop, brick. If a change makes two of them alike as shadows, it is the wrong change.

## The first round

The rest is what came before: the ship's rooms, the reference screens in `docs/submarine/reference/`, and the placeholder cast. It works in `proto/`, which isn't committed. **Baking the hull or the cast with it doesn't change the game.**

### Set up

```bash
pip install bpy numpy opencv-python scikit-image OpenEXR
cd art/submarine
mkdir -p render prev cache proto
```

`bpy` is Blender as a Python module. It needs about 4 GB of memory. Run one render at a time.

### Make things

| To get | Run | Takes, on two cores |
| --- | --- | --- |
| a character sheet, into `proto/kit/cast/` | `python3 bake.py breaker` | 7 min |
| the ship mesh, `proto/kit/ship.bin` | `python3 export.py` | 25 s |
| the palettes, `proto/kit/palettes.json` | `python3 palexport.py` | seconds |
| an animated shot, as EXR frames in `render/` | `python3 anim.py breach` | 4 min |
| the same, small and rough, in `prev/` | `PREV=1 python3 anim.py breach` | 1 min |
| those frames, printed in a palette | `python3 sheets.py tideh proto/art breach` | seconds |
| the reference screens, `proto/index.html` | `python3 sheets.py tideh proto/art`, `python3 stills.py tideh proto/art`, then `python3 mkproto.py` | 5 min, once every shot is rendered |

To slim a sheet before committing it: `python3 slim.py in.png out.png`.

The first run of anything with people in it is slower, because their meshes are cached as they're built.

### Change things

| File | Holds |
| --- | --- |
| `deck.py` | the deck plan. Run it to check it against the brief's placement rules |
| `cast.py` | people: proportions, clothes, hair, props, poses |
| `faces.py` | expressions |
| `sub.py` | the ship and its furniture |
| `anim.py` | shots: who, where, pose by pose, and the camera |
| `bake.py` | which clips each person's sheet has |
| `pal.py` | palettes, and the printer used for still pictures |
| `proto.py` | the reference screens |

**To add a person:** give them an entry in `CAST` in `cast.py`, then bake. **To add a pose:** one line in `POSES`. Poses blend, so most animation is `mix(a, b, t)`.

**To add a palette:** copy one at the bottom of `pal.py`, then run `palexport.py`. Ship paint is `set_`, costumes are `cast_`. Don't use one ink in both.

`s1.py`, `s4.py`, `s5.py` and `p4.py` are from the first round of mockups. They stay because later files take their paint names from them.
