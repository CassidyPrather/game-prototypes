# Submarine heist: where the art comes from

Everything is code: people are signed-distance shapes turned into meshes, the ship is carved from its deck plan, Blender renders light and ids, and a printer turns those into ink. No image models, no downloaded art.

## Set up

```bash
pip install bpy numpy opencv-python scikit-image OpenEXR
cd art/submarine
mkdir -p render prev cache proto
```

`bpy` is Blender as a Python module. It needs about 4 GB of memory. Run one render at a time.

## Make things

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

## Change things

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
