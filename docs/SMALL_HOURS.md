# Small Hours

One fire, one night, and nobody to keep it but yourself, again.

Play it at <https://wirenook.net/game-prototypes/?game=small-hours>, or run it with
`cargo run -p small-hours`.

A turn-based game on a small grid, eight short nights long. Shades come out
of the dark for the hearth. You cannot hurt them. All you can do is walk,
and be the nearer light. When the hearth goes out anyway, the night runs
backward and you live it again beside the keeper you just were.

## The rules

There are three things on the board (and trees, which are in the way), and
one rule.

**A shade walks toward the nearest light and puts out what it touches.**

- The **hearth** is a light. A shade that reaches it puts it out and is
  gone. (The rules allow a hearth of several embers, each of which takes one
  shade. No night uses more than one.)
- A **keeper** (you) is a light. A shade that reaches one puts its lantern
  out and carries on to the next nearest light.
- **Shades** are never spent, hurt or blocked by anything but a tree and
  each other. Dawn gets rid of them.

Everyone moves one square an hour, never diagonally. The keepers move
first, then the shades. A night is six to nine hours. If the hearth is lit
at dawn, the night is kept.

The fine print, all of it:

- Distance is counted in steps. A keeper wins a tie with the hearth, and
  the newest keeper wins a tie with an older one.
- A shade steps along the longer side of the way to its light first (east
  or west on a tie), and along the other side if a tree or another shade
  is in the way. With a tree dead ahead on a straight line it stops, and
  stays stopped until some light gives it a reason to step aside.
- Keepers walk through each other. Shades do not.

### Again

One keeper is never enough. When dawn comes on a cold hearth, the night
runs backward to dusk and a second keeper wakes on the next bedroll. The
first one walks exactly the steps you gave it, and you play the second. Up
to four.

A remembered keeper replays its *steps*, not its results. If the shade it
was leading now prefers you, it walks its route alone. If a shade it never
met now comes for it, it walks into trouble without looking up.

A keeper whose lantern is out goes on as a ghost. Nothing sees it and it
touches nothing, but its steps are still recorded. Save it in a later
telling and it walks where its ghost walked.

### Marks

Three, at a kept dawn, each for something different:

1. the hearth is lit;
2. with as few keepers as the night can be kept with;
3. and no lantern went out.

Every night can earn all three at once. Nothing is unlocked by them and
every night is open from the start.

## Reading the screen

The ground is painted by whose light reaches it first: orange for the
hearth, and each keeper's own colour. A shade is after whatever colour it is
standing on, and its eyes turn that colour. A line of dots runs from each
shade to its light, with an arrowhead on the step it means to take if nobody
moves; a shade with no arrowhead is stuck. A remembered keeper shows the step
it is about to take (a dot for a wait).

Beside the board, or above it on a phone, are the night's name and one line
about it (`frontend/words.rs`). The first night is told step by step, from
what is on the board: the goal, the rule, why the hearth went out, and who
the second figure is. Later nights each state one fact, the last none. The
first cold dawn waits for a press, and the first rewind is slow. When a night
is lived again, "you" and "you, before" are written on the keepers until the
first step.

Along the top, a moon crosses a ruler of hours toward the sun, and the pips
are the nights, with the most marks each has earned. The keepers are
lanterns: lit, out, or not yet woken. A window held upright has its own
layout, over the whole window, with squares and buttons of at least 44 pixels
(`layout::View`).

| Key | Action |
| --- | --- |
| Arrows, WASD | Step |
| Space | Wait an hour |
| Z, Backspace | Take an hour back. At dusk, this goes back into the keeper before |
| R | Start the night over with one keeper |
| Enter | Sleep through to dawn; at dawn, go on |
| 1–8 | Go to that night |
| M | Mute |

With a pointer or a finger: tap a square to step toward it, tap yourself to
wait, and tap the buttons, the night pips or the speaker. Each button takes
any tap in the strip around it, down to the bottom of the window. In the
menu's build, the back arrow leaves for the menu, as Escape does.

## The nights

The last night came first, because Cassidy's verdict on the first version was
that only its puzzle was worth solving, after seven that were "mind-numbingly
easy". `games/small-hours/src/ideas.rs` counts every way of keeping a night,
then counts again with one idea forbidden. Of the last night's 400,552 ways:

- none are left if the first keeper's lantern must survive the first telling,
  or if no keeper may have three shades after it at once;
- 2 are left if nobody steps straight back where they came from, 10 if the
  first keeper stands still once its lantern is out, and 15 if a sleeping
  shade is woken;
- 6,680 are left if no shade passes from one keeper to another.

The seven nights before it teach those things, one each. Tries are the bots'
median (see below); the old nights' are in brackets.

| Night | Hours | Par | What it asks the player to realise | Tries |
| --- | --- | --- | --- | --- |
| 1 Again | 6 | 2 | I can't lead both, but there can be two of me | 48 (5) |
| 2 Side to side | 6 | 2 | I needn't run: stepping back and forth holds a shade where it is | 607 (126) |
| 3 One lantern, many | 8 | 2 | Sharing them out evenly fails; one of me should take the crowd | 744 (57) |
| 4 Walk on | 8 | 2 | I'm going to be caught, so I walk as if someone had already saved me, then go and do it | 1,306 (49) |
| 5 Take it from me | 8 | 2 | Nobody can keep their own shade all night: one has to change hands | 1,225 (6) |
| 6 Let it sleep | 7 | 2 | The third shade is only a danger if I step out of its row the wrong way | 1,588 (246) |
| 7 Three | 8 | 3 | Two tellings in a row have to be lost, each doing a third of the job | 2,513 (1,658) |
| 8 Small hours | 9 | 3 | Unchanged. All of it, from everywhere | 5,000+ (5,000+) |

The tests fail if a night can be kept under its par, by keepers who all stand
still, by a first keeper who does, or without its idea, and if it cannot be
kept at par with every lantern lit.

## Why it is like this

The reasoning leans on Cassidy's own writing at
[wirenook.net](https://wirenook.net/), and these posts in particular:

- **[Exploring the October 2026 Inflection](https://wirenook.net/blog/october-2026-inflection/)**:
  "do not present too much at once" and "the onboarding itself should be
  part of the fun", and the complaint about being bombarded with item
  types. So there are few kinds of thing on the board, one rule, and each
  night adds one idea. The first night is a level, not a lesson, though it
  explains itself as it goes.
- **The [Sand Nomad](https://wirenook.net/blog/reflections/sand-nomad/)
  reflection**: zero onboarding, too much information at once, a high
  volume of choices that do not matter. Here a turn is one of five
  choices and every piece of information on screen is something the one
  rule uses.
- **The [AmoebaRL](https://wirenook.net/blog/reflections/amoeba/)
  reflection**: "Smaller numbers! I love small numbers", tactical
  decisions that do not matter because the winning strategy is scaling
  in a corner, and overstaying its welcome. Nothing here scales: no
  upgrades, no numbers above nine, and the whole game is eight nights.
- **Reviews.** Into the Breach (10/10) for perfect information and
  telegraphed intent; Quantum League and Lemnis Gate for playing beside
  your own earlier turns, ghost recording included; Opus Magnum for
  puzzles that are easy to finish and scored on more than one thing;
  Unferat for "one core idea executed very well"; Pathologic and Overland
  for a game about not being able to fight back.
- **[Agency vs. Replayability](https://wirenook.net/blog/agency-vs-replayability/)**:
  nothing is gated behind marks, so there is no reason to replay a night
  except wanting to do it better.

## What is not known

Whether the new nights are good. Cassidy has played only the first version.
The bots say the nights are no longer trivial, and the tests say each needs
its idea. Neither says that a person has the idea, enjoys having it, or is
not simply stuck.

Look at these first:

- **Night 4** may be too big a step from night 3. A first telling walked at
  random leaves a way to win about one time in a hundred.
- **Spare keepers dodge the idea.** Each night's idea is proven at par. With
  all four keepers the bots' medians are 27, 365, 1,212, 389, 462, 226, 1,141
  and 3,389, so somebody who keeps adding keepers can bump through nights 4 to
  6. The game says when a night needs fewer, and the second mark is lost.
  Handing out only as many as par would close this, at the price of dead ends.
- **Changing an early telling** means undoing everything after it. The longer
  the plan, the more that costs, and nights 4 to 8 ask for it more often.
- **The sidestep** (night 2) was once listed here as possibly too good. The
  last night cannot be kept without it, in practice, so it is taught instead.
- **Reading a second telling.** A remembered keeper's plan was made in a
  world without you in it. The dots and arrowheads show what each shade
  wants now; they do not show what it wanted last time.

A harsher version, where shades cut corners and a keeper is caught within
a few hours, was tried and thrown out. It made every night cost lanterns
and left almost no room to learn.

## What must stay true

- The ground is tinted by `tile_targets`, which calls the same `nearest_light` the shades use, so the picture cannot disagree with the rule.
- An animation never holds up a press: `spend` runs the hour at once and the drawing catches up.
- `night.rs` is the rules (`World::advance` is one hour), `nights.rs` the maps and their proofs, `solve.rs` the search, `ideas.rs` what a night cannot be kept without. `ideas.rs` has its own fast copy of the rules, and a test plays the two side by side. `layout` in `frontend.rs` is the one source of positions.

## Knobs and tools

- `nights::NIGHTS`: the maps, hours, embers and par.
- `night::MAX_KEEPERS`: bedrolls per night.
- `World::nearest_light` and `World::creep`: the two rules. Change either
  and every par must be re-proven.

```bash
cargo test -p small-hours                            # rules, nights, sounds
./scripts/bots.sh small-hours                        # how hard each night is, with and without each rule
cargo run --release -p small-hours --example small_hours_lab           # each night's par and a way to keep it
FILM=1 cargo run --release -p small-hours --example small_hours_lab    # ...drawn out hour by hour
cargo run --release -p small-hours --example small_hours_lab -- f.txt  # the same for nights in a file

# every way of keeping each night, and what is left without each idea
FILM=1 cargo run --release -p small-hours --example small_hours_forge -- ways [f.txt]
# a minute of rolling for nights that need an idea; there are more filters in the file
cargo run --release -p small-hours --example small_hours_forge -- hunt 60 1 needs=NoHandover shades=3-3 tries=1000-2000
```

The forge also plays a *shortsighted* player, who does as well as can be done
in each telling and gives no thought to the next. In
a hundred plays it kept the first night every time, the second 28 times, the
third 15, the fifth 5, and the others never. That is what separates a night with an idea in it from one that
only needs care. Rolled nights were filtered by all this and then picked by
eye, for a board that reads at a glance.

## Sound

Synthesised in `games/small-hours/src/sfx.rs`. No music. Everything pitched is
in C sharp minor pentatonic, the menu's E major pentatonic from its dark
end, so dawn resolves to E. Each keeper steps on its own note, so four
stepping together is a chord.
