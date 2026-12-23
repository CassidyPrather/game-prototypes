# Submarine heist: rules

This is the design. [SHIP_IN_A_BOTTLE.md](../SHIP_IN_A_BOTTLE.md) lists what the game does differently, including the lure and the five starts.

Numbers are starting points. Everything that decides something is shown to the player before they commit, with one exception at the end of this page.

## A round

1. **Plan.** Each hijacker gets two actions. Each action fills a panel. Nothing happens until the player presses Play it.
2. **Play.** Two beats. Everyone's first action, then everyone's second. Each beat resolves in this order:
   1. Engage
   2. Order
   3. Anything aimed: shoot, grab, treat, patch, breach, use
   4. Walking
3. **The ship's turn.** Water, then the beacon, then whatever is outside.
4. **Between rounds.** A short scene, then the next plan.

Aimed actions come before walking, so most targets are still where you saw them. Within a step everything is simultaneous and judged from the same snapshot. Reuse `wnrpg-core`'s rigid collision rules for walking.

The page may show simultaneous things one after another, if it reads better.

## Who

| | Job | Walk | Good at |
| --- | --- | --- | --- |
| **Breaker** | fighter, engineer | 4 | Engage, Breach, Shoot |
| **Splicer** | computers | 3 | Use a computer, locks from a distance |
| **Medic** | healer, second fighter | 4 | Treat, Patch, Grab |
| **Captain** | crew: captain, fighter | 3 | Grab, and the crew near him resist Order |
| **Signals** | crew: computers, second engineer | 3 | Beacon, computers |
| **Engineer** | crew: engineer | 3 | Patch, machines, unsealing |

Crew beat hijackers at running the ship. Hijackers usually beat crew in a fight. Everyone is fine, then hurt, then down.

## Actions

| Action | Targets | Rolls | When it works | When it doesn't |
| --- | --- | --- | --- | --- |
| **Walk** | a tile | no | you get there | |
| **Engage** | a person | yes | goes before everything; they are pinned this round | they grab you first |
| **Shoot** | a person, a lamp, a machine | yes | hurt, dark, or broken | you hit something else in that line |
| **Breach** | a locked hatch | yes | it opens | it opens, loudly: everyone on the deck knows where you are |
| **Unseal** | a sealed hatch or a wall | yes | it opens | it opens and leaks |
| **Use** | a computer or machine | yes | one step of the job | half a step, and the crew see it on their screens |
| **Patch** | a leak or a machine | yes | it holds | it slows to half for one round |
| **Treat** | a person | yes | up one step | stable, but no better |
| **Order** | a cornered crew member | yes | they do it this round | they call your bluff |
| **Focus** | yourself | no | +20 to your next roll | |

- Breach and Unseal cost both actions for anyone who isn't an engineer.
- Moving one or two tiles is a walk. More is a run.
- Targets can be a person or a tile. Aim at a tile and it catches whoever is there.
- Focus is drawn smaller than the rest, but it is still useful. There is no "wait".
- Unlocking and locking a hatch is free for anyone with the authority: the crew, or whoever holds a computer.

Floors have a cost: ankle-deep water and stairs take 2. Furniture and crates are cover: −20 to hit someone behind them.

## Odds

Every roll is a percentage in steps of 5, from 5 to 95. Start from a base and add reasons. Show the total before the player commits, and show the reasons with it, signed, in a few words each.

| Roll | Base | Adds | Takes away |
| --- | --- | --- | --- |
| Engage | 50 | you go first +20, they're looking elsewhere +10, they're hurt +15 | they're bigger −10, they're braced −20 |
| Shoot | 50 | clear shot +25, braced in a hatch +10 | small target −10, cover −20, the target is in the dark −25 |
| Breach | 60 | engineer +25 | water against it −15 |
| Use | 45 | computers are your job +35 | screen damaged −20, someone's grabbing you −30 |
| Patch | 50 | engineer +20, someone helps +15 | waist-deep −20 |
| Treat | 60 | healer +25 | in the dark −15, in water −15 |

- **One roll per action**, from a seeded stream. The same round planned the same way always rolls the same, so there is nothing to gain by reloading.
- **A failure always changes something.** The table above says what.
- Show the roll on its panel: the odds as a bar, and a marker that lands on it. It should take under a second.
- Never let the interface round, fudge or hide a number.

## Order

The gun-to-your-head action, and the one that makes hijackers hijackers.

**It appears only when someone is cornered**, which means at least two of these are true of them:

- a weapon is on them, with a clear line
- a hijacker is next to them
- they have no free way out of the room
- they are hurt
- they are alone
- the water is at their waist

When that happens, Order slides into its place on the action bar. When nobody is cornered, its place stays empty.

**Pick who, then what:**

| Order | Modifier |
| --- | --- |
| Open that hatch, or lock it | +10 |
| Step away, or stay put | 0 |
| Go to a room | 0 |
| Help with the leak, or with someone who's hurt | +15 |
| Stop the beacon | −25 |
| Set our course | −25 |

**The odds** start at 20.

| Adds | Takes away |
| --- | --- |
| weapon on them +25 | the Captain is in the room −20 |
| no way out +15 | the order puts them in danger −30 |
| alone +10 | they think you'll sink them −10 |
| hurt +15 | they called your bluff before −10 each time |
| hijacker next to them +10 | the beacon is already out −10 |
| the order gets them out of rising water +20 | |

Example, from the mockups: Signals alone at the comms desk, harpoon on her, hatch blocked. 20 + 25 + 15 + 10 − 10 = **60%** to step away, 70% to open the far hatch, 35% to stop the beacon.

**If it works**, the order replaces what they planned for this round, and they do it as well as they would for themselves. Next round they are their own person again.

**If it fails**, they carry on with their plan and remember that you didn't follow through.

## Interruptions

**Crew stagger.** An interrupted crew member loses their next action. Always, with no choice and no exceptions, so the player can plan around it.

**Hijackers choose.** The page stops on the panel where it went wrong, and the player picks one of two or three ways it can go. Build them from what is actually true at that moment.

| What went wrong | Ways it can go |
| --- | --- |
| Someone grabbed you | **Keep going** at −30 · **Break free**, 70%, and lose the action · **Call a friend**, always works, and they drop what they were doing |
| Your target moved | **Switch** to someone else in reach at −15 · **Follow** them instead · **Hold**, and get +20 next time |
| A hatch shut in your face | **Force it** now, if you can, at −20 · **Go round**, as far as you can get · **Listen** at it, and learn who is behind it |
| The lights went out | **Shoot anyway** at −25 · **Hold** · **Drop** into cover |
| Water took your feet | **Push through**, and arrive with no action left · **Back out** |

- Every choice costs something different. If one is plainly best, change it.
- "Always works" is a good option to have on the list, as long as the cost hurts.
- At most two of these per round. After that, hijackers stagger like everyone else.
- Interrupted people always show it. The stagger is a panel of its own.

## Water

There is no hull meter. Water is in rooms.

| Level | Looks like | Does |
| --- | --- | --- |
| 0 | dry | |
| 1 | ankles | each tile costs 2 |
| 2 | waist | one tile per walk; low machines and computers stop; no running |
| 3 | full | leave or go down; anything in there is lost until it's pumped |

- An open breach adds 1 level a round. Two breaches, 2.
- Water goes through open hatches until both rooms are level. A closed hatch stops it, whether locked or sealed.
- Water in a top-deck room falls down any ladder into the room below.
- Patching stops the breach, not the water. The ballast pumps, worked from a computer, lower one room by 1 a round.
- Show the level in the room. The header names only rooms that are flooding and shows how full they are.

Closing a hatch on a flooding room is the cheapest way to save the ship. Someone may be in there.

## Light

Each room has a lamp. Shoot it, or switch it off from a computer.

- A dark room is drawn in dark inks with its lines showing. Nothing is hidden from the player.
- Aiming at anyone in a dark room is −25.
- Orders to someone in the dark are +10. They're scared.
- The crew know where you are only if you are in a lit room with one of them, or if you made noise.
- Screens still glow.

## Winning and losing

- **Course:** four steps at a computer. Finish it and the ship arrives.
- **Beacon:** three steps, the crew's goal, from comms. Once it's out they stop fighting for the ship and play for time: they lock hatches, undo course steps and hide.
- **You lose** if every hijacker is down, or if command floods to level 3.

## The thing outside

From round 4, something very large is interested in the ship.

- It shows where it will strike a round ahead: a shadow over that room's portholes, and the room creaks.
- Then it opens a breach there. Every other strike also takes the lamp.
- It should cost roughly one hijacker's whole round, every round, to keep up with. That is the squeeze: you can't do both jobs alone, and the crew are the other pairs of hands.

## The crew's minds

They want, in order:

1. **To live.** They believe the destination means death. They would still rather go there than drown on the way.
2. **To send the beacon.**
3. **To take back the course.**

So:

- With one room flooding, the Engineer goes to it and the rest carry on.
- With two or more rooms at level 2, or one of their own down, crew stop resisting and work on the leaks, even beside a hijacker.
- They run from a fight they'd lose, shut hatches behind them, and go for help.
- Tell the player roughly what each is up to ("Signals is at the beacon"), never their exact plan.

Score a few options by those three wants, pick the best, and add a little noise from the seeded stream. Lantern Line's `brain.rs` has the shape.

## Not told to the player

If a crew member dies, one hijacker can't live with it. They lose their next whole round, stunned. After that they change sides.

- Don't hint at it in text, tooltips, odds, logs or tutorials until it has happened.
- Pick whoever was closest to the death and didn't cause it. If that's nobody, the Medic.
- When it happens, give it the biggest panel in the game and no words.
- They keep their abilities and fight for the crew's goals from then on.
