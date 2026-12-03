# Lantern Line

wnrpg's pilot. You run the night shift on an overgrown tram line with three
lamplighters, on a floating hexagon of land, for nine rounds until dawn.
Everyone plans at once, and then the round plays out together, tick by
tick. The night has no objective. It notices what you keep doing and asks
you for more of it.

Play it from the menu, or open it directly with `?game=lantern-line` (web)
or `cargo run -- --game lantern-line` (native). On its own, without the
menu, it builds fastest: `cargo run -p wnrpg-client`, run from the
repository root so it can find its sounds.

The framework under it is described in [WNRPG.md](WNRPG.md).

## The night

**The crew** (yours):

| Who | Steps | Hit points | Sight | Their own actions |
| --- | --- | --- | --- | --- |
| Lamplighter | 3 | 3 | 3 | Light a lantern, Burn briar |
| Hauler | 3, even when carrying | 3 | 2 | Heave (shove 2), Clear briar by hand |
| Surveyor | 3 | 2 | 4 | Signal a switch from up to 3 away, Whistle moths off |

Every crew member can Shove, Lift a crate, Set it down, Give it to a
scrapper, Rally a sleeping or downed friend, and Throw a switch they are
standing on. Only the Lamplighter starts awake. The Hauler sleeps three
cells away and the Surveyor sleeps on the northern heights. A Rally wakes
them, and so does anything loud enough nearby, such as the tram's horn.

**The neighbours** (not yours, and not a team):

| Who | Wants | How far you can predict them |
| --- | --- | --- |
| The night tram | to keep its schedule | Exactly, two rounds out. It follows rails and switches and turns back at the end of a spur. |
| Moths | light: lanterns, fire, the Lamplighter's own lamp | One round, and only if telegraphs are on. They flutter at uneven moments. |
| Scrappers | salvage for their camp | One round. Beyond that they weigh errands, remember slights and kindness, and change their minds. |
| Briar | the dark | Two rounds. It grows away from light, thickest where it is already thick. |

None of them is the enemy:

- The tram runs over whatever is on its rails, but only because it is a
  tram.
- Moths eat lanterns dry, but they fly into fire just as happily.
- Scrappers turn hostile only if you shove them or take a crate from under
  their noses. Give them one and they warm to you, and a friendly scrapper
  cuts briar near your crew.

**The world reacts:**

- Light holds briar back.
- Fire runs along briar one cell a round, lights any lantern it touches, and
  burns crates buried in briar.
- Noise wakes sleepers and spooks moths. Noise comes from horns, heaves,
  whistles and anything hitting anything.
- A crate left on the rails stops the tram, and its horn goes off.
- A downed crew member stays where they fell until someone rallies them.

**Small numbers throughout.** Each round has 4 ticks. Steps per round are 2
or 3, hit points 1 to 3, and every hit does 1. A night is 9 rounds.

## How a round resolves

Everyone's plan is written down before anything happens: yours for the
crew, and the moths' and scrappers' own. Each plan puts one step in each of
the four ticks: a move, an action (at most one a round) or a wait. Then the
ticks play out in order. Within each tick, everyone **acts** first and then
everyone **moves**, and everything in a phase happens at once against the
same snapshot. The rules for when things collide are rigid:

- **Clash.** Two or more steps into the same cell all stop. Nobody wins a
  tie.
- **Swap.** Two tokens stepping into each other's cells both stop.
- **Blocked.** A step into someone who stays put stops. A line of tokens
  following a leader who gets away all move, and so does a ring of three.
  A token whose step stops **moves no more this round**, but its action,
  if any, still happens from where it stands.
- **Tram.** It is never stopped by a token. It knocks aside whoever is in
  the cell it enters (to its right, else its left), for 1 damage. A crate,
  a stone or a lantern on the rails stops it.
- **Shoves** resolve together, one cell at a time. A token shoved into
  something takes 1 damage, and so does whoever it hit. Two shoves on one
  token in different directions pinch it. A fall of two levels or more
  also hurts.
- **Stagger.** Anyone hurt or shoved loses every step it had left this
  round. That is the interruption rule: hit first, on an earlier tick, and
  you cancel what they meant to do later.
- **Engage.** When a crew member and a hostile scrapper end a step next to
  each other, both stop moving. This is the rule from Cassidy's Lancer
  table.
- **Fizzle.** An action whose moment comes when it no longer makes sense
  does nothing: the target moved, the lantern is already lit, or someone
  else grabbed the crate first. Two hands reaching for one crate both
  come away empty.

When the four ticks are done, the night takes its turn:

1. Fire hurts whoever stands in it, spreads, and burns out.
2. From round 7 the wind thins every lit lantern.
3. Briar grows.
4. Noise wakes and spooks.
5. The ledger counts.
6. Newcomers arrive.
7. The neighbours plan the next round.

## Telegraphs, on and off

With **telegraphs on** (the default), the moths' and scrappers' plans for
the coming round are drawn as numbered arrows. Those plans are binding: an
NPC carries out exactly what it showed, even when the board has changed
under it. You get the Into the Breach puzzle:

- Lure a moth to where the light *was*.
- Stand where a scrapper's grab will miss.
- Hit someone on tick 1 to cancel their tick 3.

With **telegraphs off**, those plans are hidden, and NPCs **look again at
the start of every tick**. They replan with whatever steps they have left,
so a moth tracks the Lamplighter's lamp as she walks and a hostile scrapper
re-aims its shove. That changes what is possible:

- **Gained:** *Watch*, a crew action that shoves back the first stranger to
  step next to you, mid-move. It is a reaction, and it only makes sense
  when you cannot see what is coming.
- **Gained:** the Surveyor reads intentions. The plans of anyone within two
  cells of her are shown anyway.
- **Gained:** luring by moving light. Moths follow the lamp itself, not
  where it stood, so a walking Lamplighter can lead them into fire.
- **Lost:** tick-precise interrupts. You know someone will act, but not
  when.
- **Lost:** exploiting committed plans. Nobody walks into a trap they
  could see coming.
- **Unchanged:** the forecasts. The tram and the briar are physics, not
  minds, so they are drawn either way. With telegraphs off they become what
  you plan around.

The switch is in Settings. It applies to the next night, or to the current
one if you have not planned anything yet. The night's-end card offers to
switch it for you.

## The goal is whatever you are doing

There are four lines of aspiration:

| Line | What counts | Tiers |
| --- | --- | --- |
| Keeper | lanterns lit at the end of a round | 2, 3, 4, 5 |
| Hauler | crates set down on the depot | 1, 3, 5, 7 |
| Friend | crates given to scrappers | 1, 2, 4, 6 |
| Warden | briar burnt or cleared by the crew | 3, 6, 10, 15 |

Every action in a line adds to your **leaning**, which halves each round.
The line you lean toward most is the one posted at the top right, together
with its next target. Meeting any line's target earns a **mark** and raises
that line's target, so the goalposts move as soon as you reach them.
Progress counts in every line all the time, so you can switch lines without
losing anything.

The night also pushes back on what you care about:

- Leaning Keeper brings one more moth.
- Leaning Warden adds one more briar growth a round.
- Leaning Hauler or Friend brings one more scrapper from round 5.

On top of that the whole night worsens on a schedule:

- The tram runs from round 2 and speeds up at rounds 5 and 8.
- Briar grows from round 2, faster every two rounds.
- Moths come once there is light to come for, and from round 4 regardless.
- Scrappers come at round 3, and a third at round 6.

The end is soft. A night ends at dawn (after round 9) or when nobody in the
crew is left standing. Either way you get the same card: your marks, what
the night was like, and an offer to go again.

A purposeful but not clever bot, in `src/tests.rs`, earns about 4 marks a
night and always reaches dawn. Treat that as the floor for a player who
means it. The test fails if the night becomes too stingy (under 2 marks a
night) or too deadly (fewer than half of its crews reach dawn).

## Onboarding

There is no tutorial level. Instead, the night is staged so that things
arrive one at a time:

1. One crew member stands next to a lantern.
2. A sleeper lies within reach.
3. The tram starts in round 2.
4. Moths arrive once something is lit (or by round 4).
5. Scrappers arrive in round 3.

The first time a new thing is worth knowing about, a note of a few words
appears beside it ("Click to walk."), with a dotted line pointing at it.
Notes never block play. Instructions go away once you have done what they
say; everything else fades after a few seconds; a click closes any of
them. Notes can be turned off in Settings.

Things are shown rather than said:

- Ticks are explained only *after* the first step is plotted. "One step,
  one tick." appears while that step glows in the timeline and on the map
  at once.
- The first round plays back slower. Each tick is called out in a chip at
  the top, and its column glows in the timeline.
- Notes about new neighbours (the tram, moths, scrappers, briar, a
  sleeper, a stagger) carry a looping two-second demo of what that thing
  does, acted out with the game's own sprites.

## Accessibility

- **Keyboard only.** Tab or 1-3 selects. The arrows move a cell cursor
  across the map *as drawn*, so up always means up the screen, whichever
  way the map is turned. Enter acts. Space plays the round.
- **Shape before colour.** Each faction has a ground mark in a shape of its
  own: hexagon for crew, diamond for scrappers (with spikes when hostile),
  plain for moths. The tram is a box. Hazards are a red diamond with a
  bang.
- **Sound and picture say the same thing.** Every beat of a round has a
  sound and a visible effect. Something out of sight but loud enough shows
  as rings and a "?" where it happened, with a muffled thump.
- **Pictures with names.** Hover over anything for its name, what is true
  of it (status chips), and a looping demo of what it does. Statuses
  (asleep, down, hurt, carrying, friendly, grudge, spooked) are icon chips
  in the timeline, and each chip can be hovered for its name.
- **Details on demand.** Alt, or the eye button, shows every name and status
  over the map, plus next round's forecasts.
- **Readable text.** A pixel face on the art's own grid, scaling with the
  window. Large text in Settings doubles hover cards, notes and the log.
- **Your pace.** Playback speed can be ½×, 1× or 2×. Space skips a round's
  playback, and R watches it again. Reduced motion turns off shake,
  flashes and hops.
- **The log.** It tells the round in words, sentence by sentence (L).
- **No timers, ever.**

## Controls

| Key | Does |
| --- | --- |
| Click a crew member, Tab, 1-3 | Select |
| Click a cell, arrows + Enter | Walk there, or pick an action shown on that cell |
| 1-5 | Choose from a cell that offers more than one action |
| X / Backspace, right click / C | Wait a tick / take back a step / clear the plan |
| Space | Go; during playback, skip to the end |
| Q / E | Turn the map a sixth |
| Alt | Details: names and statuses over everything, next round's forecasts |
| R | Watch the last round again |
| L / O | The log / Settings |
| F8 | Play the round unwatched (for development) |

Settings also has **GM eye**, which shows the whole board and everyone on
it. It is a preview of the GM seat (see WNRPG.md) and a debugging aid, not
a way to play.

## Where things are

- `crates/wnrpg-lantern/src/`: the rules. Pure, deterministic and tested.
  - `map.rs`: the hand-made board, drawn as text (edit it like a picture).
  - `token.rs`: who is on it. `action.rs`: what each one is offered.
  - `run.rs`: the round, phase by phase, and the night's turn.
  - `brain.rs`: the moths' and scrappers' minds, and the forecasts.
  - `story.rs`: aspirations and marks. `event.rs`: the beats a round is
    told in.
  - `tests.rs`: the first-turn lessons, careless nights (nothing breaks,
    crates are conserved, fog never leaks), determinism, the purposeful
    bot.
- `crates/wnrpg-client/src/lantern/`: the frontend.
  - `draft.rs`: the plans in progress. It is pure and tested.
  - `world.rs`: the board drawn. `overlay.rs`: plans, intentions,
    forecasts and hazards.
  - `stage.rs`: a round played back. `hud.rs`: the interface.
  - `lessons.rs`: the notes. `log.rs`: the words. `sfx.rs`: which sound
    plays for which beat. `art.rs`: the pixel art.
- `crates/wnrpg-sfx/src/recipes.rs`: what every sound is made of.

## Knobs

These are the numbers to tune first:

- **Lanterns:** `LANTERN_FULL` (3, in `map.rs`).
- **Tokens:** steps, hit points and sight per kind in `token.rs`.
- **The schedule** (`brain.rs`): `tram_ticks`, `growth`, `LIGHT_HOLDS`.
- **Arrivals:** the moth caps and scrapper counts in `run.rs`'s
  `arrivals`.
- **Tiers:** `Line::tiers` in `story.rs`.

After a change, run `cargo test -p wnrpg-lantern`. To see what nights get
up to, run `cargo test -p wnrpg-lantern trace_nights -- --ignored
--nocapture` (careless play) or `BOT_TRACE=1 cargo test -p wnrpg-lantern
purposeful -- --nocapture` (the purposeful bot).

## What is not known yet

- **Whether telegraphs off is fun, or just foggy.** The mechanics it
  changes are built, but no person has played enough nights to say.
- **Whether moths are too strong.** The purposeful bot keeps three lanterns
  lit mid-night, but they are usually dark by dawn. That is intended as
  pressure on Keepers, and it may turn out to be a wall instead.
- **Scrapper friendship.** Making friends costs crates you could have
  hauled home, and the bot never tries it.
- **Whether every line can be the one a night is about.** Keeper and Hauler
  are; Friend and Warden have not been tried as the main line.
- **The fog.** Only the crew's sight, lit lanterns and fire reveal the
  board, so a cautious player can spend the early rounds seeing very
  little. That might want a different first map.

Reflection: not yet written.
