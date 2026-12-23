# Lantern Line

wnrpg's pilot. You run the night shift on an overgrown tram line with three
lamplighters, on a floating hexagon of land, for nine rounds until dawn.
Everyone plans at once, and then the round plays out together, tick by
tick. The only fixed goal is dawn. Past that there are four things worth
doing, and the night asks for more of whichever you keep doing. The opening
title lists those four and nothing else.

Play it at <https://wirenook.net/game-prototypes/?game=lantern-line>, or run it with
`cargo run -p lantern-line` from the repository root, so it can find its
sounds.

The framework under it is described in [WNRPG.md](WNRPG.md).

## The night

**The crew** (yours):

| Who | Steps | Hit points | Sight | Their own actions |
| --- | --- | --- | --- | --- |
| Lamplighter | 3 | 3 | 3 | Light a lantern, Burn briar |
| Hauler | 3, even when carrying | 3 | 3 | Heave (shove 2), Clear briar by hand |
| Surveyor | 3 | 2 | 4 | Signal a switch from up to 3 away, Whistle moths off |

Every crew member can Shove, Lift a crate, Set it down, Load it onto the
tram, Give it to a scrapper, Rally a sleeping or downed friend, Throw a
switch they are standing on, Ring the night bell, and Look out (see two
cells further for the rest of the round). Nobody can shove a sleeper: the
only thing to do with one is Rally them. Only the Lamplighter starts awake.
The Hauler and the Surveyor both sleep within a round's walk. A Rally wakes
them, and so does anything loud enough nearby, such as the tram's horn.

**One action a round.** Set down and Load are the exceptions. Letting go of
a crate takes a tick but not the action, once a round, so a crate can be
lifted, carried and set down in the same round.

**The neighbours** (not yours, and not a team):

| Who | Wants | How far you can predict them |
| --- | --- | --- |
| The night tram | to keep its schedule | Exactly, two rounds out. It follows rails and switches and turns back at the end of a spur. |
| Moths | light: lanterns, fire, the Lamplighter's own lamp | One round, and only with foresight on. They flutter at uneven moments. |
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
- The tram is two cells long, a car and a flatcar, and it carries crates. It
  starts with two and has room for four. Wherever the line ends, it
  delivers them: at the depot they count for you as crates home, and at the
  scrappers' camp as crates given. **The switches decide which.** Point at a
  switch to see where each way of it sends the tram.
- A downed crew member stays where they fell until someone rallies them.

**Two things are far from the start**, and nothing tells you about them. In
the far west a beacon the Lamplighter can light once lights up that whole
side for good, and no moth can eat it. In the southwest the night bell wakes
everyone on the island, at whatever else that much noise does. Both can be
walked to from round 1, and a first night usually goes the other way.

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
  a stone or a lantern on the rails stops it. Only the cell behind its last
  car is free to step into as it passes.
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

## Foresight, on and off

With **foresight on** (the default), the moths' and scrappers' plans for
the coming round are drawn as numbered arrows. Those plans are binding: an
NPC carries out exactly what it showed, even when the board has changed
under it. You get the Into the Breach puzzle:

- Lure a moth to where the light *was*.
- Stand where a scrapper's grab will miss.
- Hit someone on tick 1 to cancel their tick 3.

With **foresight off**, those plans are hidden, and NPCs **look again at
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
  minds, so they are drawn either way. With foresight off they become what
  you plan around.

The switch is in Settings. It applies to the next night, or to the current
one if you have not planned anything yet. The night's-end card offers to
switch it for you.

## The goal is whatever you are doing

There are four lines of aspiration:

| Line | What counts | Tiers |
| --- | --- | --- |
| Keeper | lanterns lit at the end of a round | 2, 3, 4, 5 |
| Hauler | crates set down on the depot, or brought to it by the tram | 1, 3, 5, 7 |
| Friend | crates given to scrappers, or brought to their camp by the tram | 1, 2, 4, 6 |
| Warden | briar burnt or cleared by the crew | 3, 6, 10, 15 |

Every action in a line adds to your **leaning**, which halves each round.
The line you lean toward most is the one posted at the top right, together
with its next target. Until you lean anywhere, all four are posted. Meeting any line's target earns a **mark** and raises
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

A purposeful but not clever bot, in `src/bots.rs`, earns about 5 marks a
night and always reaches dawn. Treat that as the floor for a player who
means it. The test fails if the night becomes too stingy (under 2 marks a
night) or too deadly (fewer than half of its crews reach dawn).

## Onboarding

The night opens on a title over the island and the four things worth doing.
Later nights skip the title and only fade in.

There is no tutorial level. Instead, the night is staged so that things
arrive one at a time:

1. One crew member stands next to a lantern.
2. Two sleepers lie within reach.
3. The tram starts in round 2.
4. Moths arrive once something is lit (or by round 4).
5. Scrappers arrive in round 3.

The first time a new thing is worth knowing about, a note of a few words
appears beside it ("Click to walk."). A dotted line runs to what it is
about, that part of the screen lights up, and a hand taps on it. Notes never
block play. Instructions go away once you have done what they say, or when
you click on them or on nothing. Any click closes every other kind, and they
fade by themselves after a few seconds. Notes can be turned off in Settings.

A note has to earn its place. Anything that is obvious the first time it
happens gets none: the tram had one and lost it.

Things are shown rather than said:

- Ticks are explained only *after* the first step is plotted. "One step,
  one tick." appears while that step glows in the timeline and on the map
  at once.
- The first round plays back slower. Each tick is called out in a chip at
  the top, and its column glows in the timeline.
- Notes about new things (moths, scrappers, briar, a sleeper, a stagger,
  the Surveyor, the tram's crates) carry a looping two-second demo of what
  that thing does, acted out with the game's own sprites.

## Planning

- **What is lit can be walked to.** The cells in reach of whoever is
  selected are washed in their colour. A cell somebody else will have left
  by the time you get there counts, and so does going back the way you came.
  If it takes a tick of waiting for the cell to empty, the wait is put in for
  you.
- **The crew stand where their plans end.** Once you have planned someone's
  walk, they are drawn at the end of it, with a faint figure where they are
  leaving. So the cell they are leaving is open ground that anyone else can
  be sent to, and a click on the solid figure finds the person.
- **Anyone who will come within reach can be acted on when they do.** A
  scrapper or moth on its way past gets an icon where it will be, with the
  tick on it. Clicking it puts in the waits and then the action. For one of
  the crew, click on them: the menu lists what can be done to them and on
  which tick ("Shove on tick 3"). Undo takes back the action and its waits
  together.
- **Plans that will not work are flagged.** Two people in one cell on the
  same tick get the red diamond. An action aimed at somebody who will have
  gone by then gets the yellow "?".
- **What is drawn over a cell can be done there.** One thing to do: a click
  does it. Several: a click opens a menu that names them. Open ground always
  means walking, even with a crate in hand. Setting a crate down is one item
  on your own cell, and then you pick where.
- **What is left is on the timeline.** A star for the action and a dot a
  step, beside each crew member. An action you have already spent stays in
  the menu, greyed out, so the reason is visible.
- **You can walk into the dark.** A step onto a cell nobody has seen is
  marked with a yellow "?". If something is in the way, the walk stops
  there.

**Sight and steps: a soft rule.** A round where every useful step ends at
the edge of the fog is a wasted one. So sight should normally be at least as
long as a walk, and where it is not (behind a hill, in the dark) there must
be something worth doing anyway: step in blind, or Look out. It is not a
hard rule, because hills and walls are meant to hide things.

**Nothing unseen leaks.** The view a seat is given has never-seen cells
blanked, so no icon, hover card or refusal can tell you what is in the fog.

**The map scrolls.** Planning happens close up, where a cell has room for
everything that can be on it, so the island is bigger than its window. Drag
it, or push it with W A S D. The wheel, M or the magnifier pulls back to show
all of it. The map moves by itself only as far as it must to show whoever
you have just selected, and a round plays back framed around the crew,
pulling back if they are far apart. `lens.rs` does all this.

## Accessibility

- **Keyboard only.** Tab or 1-3 selects. The arrows move a cell cursor
  across the map *as drawn*, so up always means up the screen, whichever
  way the map is turned. Enter acts. Space plays the round.
- **Shape before colour.** Each faction has a ground mark in a shape of its
  own: hexagon for crew, diamond for scrappers (with spikes when hostile),
  plain for moths. The tram is a long car on wheels. Hazards are a red
  diamond with a bang, and guesses are a yellow one with a question mark.
- **Sound and picture say the same thing.** Every beat of a round has a
  sound and a visible effect. Something out of sight but loud enough shows
  as rings and a "?" where it happened, with a muffled thump.
- **Pictures with names.** Hover over anything for its name, what is true
  of it (status chips), and a looping demo of what it does. Statuses
  (asleep, down, hurt, carrying, friendly, grudge, spooked) are icon chips
  in the timeline, and each chip can be hovered for its name.
- **Details on demand.** Alt, or the eye button, shows every status over the
  map, plus next round's forecasts.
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
| Click a crew member, Tab, 1-3 | Select. If there is something to do to them too, a menu opens: click them again to select |
| Click a cell, arrows + Enter | Walk there, or do what is drawn on that cell |
| Click their own cell | What can be done on the spot: Set down, Look out, Wait |
| 1-6 | Choose from an open menu |
| X / Backspace, right click / C | Wait a tick / take back a step / clear the plan |
| Space | Go; during playback, skip to the end |
| Q / E | Turn the map a sixth |
| Drag, W A S D | Scroll the map |
| Wheel, M | The whole island, or close up |
| Alt | Details: statuses over everything, next round's forecasts |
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
  - `bots.rs`: a careless player and a purposeful one, for the tests and for
    `./scripts/bots.sh lantern-line`.
  - `tests.rs`: the first-turn lessons, careless nights (nothing breaks,
    crates are conserved, fog never leaks), determinism, the purposeful
    bot.
- `crates/wnrpg-client/src/lantern/`: the frontend.
  - `draft.rs`: the plans in progress. `choices.rs`: what a click on a cell
    can mean. Both are pure and tested. `lens.rs`: what part of the map is
    in view.
  - `world.rs`: the board drawn. `overlay.rs`: plans, intentions,
    forecasts and hazards.
  - `stage.rs`: a round played back. `hud.rs`: the interface.
  - `lessons.rs`: the notes. `log.rs`: the words. `sfx.rs`: which sound
    plays for which beat. `art.rs`: the pixel art.
- `crates/wnrpg-sfx/src/recipes.rs`: what every sound is made of.

## What must stay true

- The client holds only its seat's `View` and goes through the `Link`, even in single-player. Only GM eye reaches into the `Run`.
- What is drawn as a plan, a forecast or an action comes from the functions the rules use (`offered`, `brain::*_forecast`).
- Every beat has a sound (`sfx.rs`) and a visible effect (`stage.rs`).
- Filter anything drawn or said about a cell by `view.knows`.
- Strings are ASCII: monogram has no curly quotes or dashes.

## Knobs

These are the numbers to tune first:

- **Lanterns:** `LANTERN_FULL` (3), `LANTERN_SIGHT` and `BEACON_SIGHT`, in
  `map.rs`.
- **Looking and ringing:** `LOOK_BONUS` and `BELL_RANGE` in `action.rs`.
- **The tram's load:** `CARGO_START` in `run.rs`, `CARGO_MAX` in `token.rs`.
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

- **Whether foresight off is fun, or just foggy.** The mechanics it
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
  little. Look out, the Hauler's longer sight and walking in blind are the
  first answers to that; nobody has played with them yet.
- **Whether the tram is now too generous.** It delivers two crates nobody
  carried if a switch is thrown at the right time.

Looking back on it: [the reflection](https://wirenook.net/blog/reflections/lantern-line/) on wirenook.net.
