# Credits

Third-party and vendored assets. The project's own code is AGPL-3.0-or-later;
see [LICENSE](LICENSE). This file tracks everything that came from somewhere
else.

**The convention:** every asset gets a line here at intake — name, source URL,
author, license, date added. Art, audio, fonts, shaders, vendored js, all of
it. Thirty seconds now versus archaeology later.

| Asset | Source | Author | License | Added |
| --- | --- | --- | --- | --- |
| `web/gl.js` | miniquad's wasm loader, vendored from the miniquad 0.4.10 crate — <https://github.com/not-fl3/miniquad> | not-fl3 and contributors | MIT OR Apache-2.0 | 2026-07 |
| `assets/fonts/AtkinsonHyperlegible-Bold.ttf` | Atkinson Hyperlegible Bold 1.006, as served by the wirenook.net style guide — <https://www.brailleinstitute.org/freefont/>; licence text in `assets/fonts/OFL.txt` | Braille Institute of America (Elliott Scott, Megan Eiswerth, Linus Boman, Theodore Petrosky) | OFL-1.1 | 2026-09 |
| Sand Nomad's motive marks and emotes (`games/sand-nomad/src/art.rs`) | Redrawn as pixel art from Cassidy's motif package: the six motive suits (chalice, club, heart, spike, diamond, spade), their hexagon, the hex emotes and the anima ring | Cassidy Prather | The author's own designs, used in this project with permission | 2026-09 |
| `assets/amoeba/terminal12x12_gs_ro.png` | Amoeba's CP437 bitmap font, carried over from the original C# AmoebaRL, itself from libtcod's font collection — <https://github.com/libtcod/libtcod/blob/develop/data/fonts/terminal12x12_gs_ro.png> | libtcod contributors | CC0 / public domain (libtcod data fonts) | 2026-07 |
| `web/audio.js` | quad-snd's miniquad audio plugin, vendored unmodified from the quad-snd 0.2.8 crate (`js/audio.js`) — <https://github.com/not-fl3/quad-snd> | not-fl3 and contributors | MIT OR Apache-2.0 | 2026-07 |
| `web/sapp_jsutils.js` | sapp-jsutils' miniquad plugin, vendored unmodified from the sapp-jsutils 0.1.7 crate (`js/sapp_jsutils.js`) — <https://github.com/not-fl3/sapp-jsutils> | not-fl3 and contributors | MIT OR Apache-2.0 | 2026-08 |
| `web/quad-storage.js` | quad-storage's miniquad plugin, vendored unmodified from the upstream repo's `js/quad-storage.js` at the quad-storage 0.1.3 release commit (`3760b95`; the published crate ships no js) — <https://github.com/optozorax/quad-storage> | Ilya Sheprut (optozorax) | MIT OR Apache-2.0 | 2026-08 |
| `assets/windfall/*.ogg` | Windfall's twelve sounds: recordings from opengameart.org (dry-leaf rustles, bamboo swishes, impact blocks, metal and wood SFX, pop sounds, 100 CC0 SFX, bell dings, a kalimba, park ambiences), trimmed, filtered and re-encoded. Per-file source pages, original filenames and processing in `assets/windfall/SOURCES.md` — <https://opengameart.org/> | qubodup, StarNinjas, rubberduck, cogitollc, PWL, railkill, Thimras | CC0 | 2026-11 |
| `assets/fonts/monogram.ttf` | monogram, a 5x7 monospace pixel font, from its source repository — <https://datagoblin.itch.io/monogram>, <https://gitlab.com/datagoblin/monogram>; the repository's licence is kept beside it as `assets/fonts/monogram-LICENSE.txt` | Vinícius Menézio (datagoblin) | CC0 (as published on itch.io; the source repository is MIT) | 2026-12 |
| `assets/wnrpg/sfx-src/kenney-ui/` | "51 UI sound effects (buttons, switches and clicks)", 8 of its WAVs, readme kept beside them — <https://opengameart.org/content/51-ui-sound-effects-buttons-switches-and-clicks> | Kenney (Kenney Vleugels, kenney.nl) | CC0 | 2026-12 |
| `assets/wnrpg/sfx-src/rubberduck-100/` | "100 CC0 SFX", 17 of its Oggs — <https://opengameart.org/content/100-cc0-sfx> | rubberduck | CC0 | 2026-12 |
| `assets/wnrpg/sfx-src/rubberduck-rpg/` | "80 CC0 RPG SFX", 18 of its Oggs — <https://opengameart.org/content/80-cc0-rpg-sfx> | rubberduck | CC0 | 2026-12 |
| `assets/wnrpg/sfx-src/rubberduck-scifi/` | "50 CC0 Sci-Fi SFX", 3 of its Oggs — <https://opengameart.org/content/50-cc0-sci-fi-sfx> | rubberduck | CC0 | 2026-12 |
| `assets/wnrpg/sfx-src/rubberduck-water/` | "40 CC0 water / splash / slime SFX", 2 of its Oggs — <https://opengameart.org/content/40-cc0-water-splash-slime-sfx> | rubberduck | CC0 | 2026-12 |
| `assets/wnrpg/sfx-src/artisticdude-rpg/` | "RPG Sound Pack", 5 of its WAVs — <https://opengameart.org/content/rpg-sound-pack> | artisticdude | CC0 | 2026-12 |
| `assets/wnrpg/sfx-src/kenney-impact/` | "Impact Sounds", 24 of its Oggs — <https://kenney.nl/assets/impact-sounds> | Kenney (Kenney Vleugels, kenney.nl) | CC0 | 2026-12 |
| `assets/wnrpg/sfx-src/kenney-rpg/` | "RPG Audio", 3 of its Oggs — <https://kenney.nl/assets/rpg-audio> | Kenney (Kenney Vleugels, kenney.nl) | CC0 | 2026-12 |
| `assets/wnrpg/sfx/*.wav` | Lantern Line's sounds, baked by `crates/wnrpg-sfx` from the eight packs above (recipes in `crates/wnrpg-sfx/src/recipes.rs`) | Cassidy Prather, from the CC0 sources above | AGPL-3.0-or-later for the arrangement; the sources stay CC0 | 2026-12 |
| Lantern Line's pixel art (`crates/wnrpg-client/src/lantern/art.rs`) | Drawn as data for this project, in the palette of the wirenook.net press kit | Cassidy Prather | AGPL-3.0-or-later | 2026-12 |
| `docs/submarine/reference/fonts/dela.woff2` | Dela Gothic One, Latin subset, via Fontsource — <https://github.com/syakuzen/DelaGothic> | The Dela Gothic Project Authors (artakana) | OFL-1.1 | 2026-12 |
| `docs/submarine/reference/fonts/zen*.woff2` | Zen Kaku Gothic New 500, 700 and 900, Latin subset, via Fontsource — <https://github.com/googlefonts/zen-kakugothic> | The Zen Kaku Gothic Project Authors (Yoshimichi Ohira) | OFL-1.1 | 2026-12 |
| `assets/submarine/fonts/dela.ttf` | Dela Gothic One, Latin subset: the file above, unpacked from WOFF2 to TrueType and otherwise unchanged; licence text in `assets/submarine/fonts/OFL.txt` — <https://github.com/syakuzen/DelaGothic> | The Dela Gothic Project Authors (artakana) | OFL-1.1 | 2026-12 |
| `assets/submarine/fonts/zen*.ttf` | Zen Kaku Gothic New 500, 700 and 900, Latin subset: the files above, unpacked from WOFF2 to TrueType and otherwise unchanged; licence text beside them — <https://github.com/googlefonts/zen-kakugothic> | The Zen Kaku Gothic Project Authors (Yoshimichi Ohira) | OFL-1.1 | 2026-12 |
| `assets/submarine/sfx-src/kenney-impact/` | "Impact Sounds", 18 of its Oggs — <https://kenney.nl/assets/impact-sounds> | Kenney (Kenney Vleugels, kenney.nl) | CC0 | 2026-12 |
| `assets/submarine/sfx-src/kenney-rpg/` | "RPG Audio", 9 of its Oggs — <https://kenney.nl/assets/rpg-audio> | Kenney (Kenney Vleugels, kenney.nl) | CC0 | 2026-12 |
| `assets/submarine/sfx-src/kenney-scifi/` | "Sci-fi Sounds", 4 of its Oggs — <https://kenney.nl/assets/sci-fi-sounds> | Kenney (Kenney Vleugels, kenney.nl) | CC0 | 2026-12 |
| `assets/submarine/sfx-src/kenney-casino/` | "Casino Audio", 2 of its Oggs — <https://kenney.nl/assets/casino-audio> | Kenney (Kenney Vleugels, kenney.nl) | CC0 | 2026-12 |
| `assets/submarine/sfx/*.wav` | Ship in a Bottle's sounds, baked by `crates/wnrpg-sfx` from the four packs above and five of Lantern Line's (recipes in `crates/wnrpg-sfx/src/recipes/submarine.rs`) | Cassidy Prather, from the CC0 sources above | AGPL-3.0-or-later for the arrangement; the sources stay CC0 | 2026-12 |

The js files are copied verbatim so refreshing them after a `cargo update` is
a straight `cp` out of `~/.cargo/registry/src/*/<crate>/` — except
`web/quad-storage.js`, which the published crate omits, so it comes from the
upstream git repo at the tag-equivalent commit recorded in the crate's
`.cargo_vcs_info.json`. Upstream `audio.js` logs `"fix"` to the console on the
first click and builds one throwaway `AudioContext` while it is at it; that is
theirs, left alone deliberately. Upstream `quad-storage.js` registers plugin
version `"0.1.2"` while the quad-storage-sys 0.1.0 crate reports its version
as a packed integer (65536), so gl.js logs a harmless version-mismatch
`console.error` at startup; also theirs, also left alone. (`sapp_jsutils.js`
and `quad-storage.js` are Space Trucking's and Sand Nomad's, for their saves;
the other prototypes do not use them.)

Windfall and Lantern Line (wnrpg's pilot) are the exceptions to what
follows: their sounds come from the CC0 recordings credited above rather
than being synthesised, and the rows above cover them.

The other prototypes' sound effects need no credit line — `games/leitmotif/src/synth.rs`,
`src/shell/sfx.rs`, `games/sand-nomad/src/sfx.rs`, `games/space-trucking/src/synth.rs`,
`games/kitchen-garden/src/sfx.rs` and `games/amoeba/src/synth.rs` generate them from
arithmetic at startup, so those prototypes have no audio assets to track.
Sand Nomad's pixel art is
drawn by hand as data in `games/sand-nomad/src/art.rs`; the only borrowed part is
the motif designs credited above.
