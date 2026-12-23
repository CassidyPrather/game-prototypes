//! Every word the player reads that depends on what is happening.
//!
//! They say what happens, in as few words as will do, and nothing a picture
//! already says. They live beside the rules so that the tests can check that
//! nothing is left unsaid before a commitment.

use crate::act::{Act, Demand, FEAST, Job, Mark, Mend, Outcome, SNACK, Stray, stray};
use crate::brain::Intent;
use crate::deck::{COMMAND, DOORS, DoorId, ROOMS, RoomId};
use crate::game::{
    COURSE, End, Game, Hatch, Health, Id, Lamp, Machine, Pronouns, ROLES, Side, Wear,
};
use crate::odds::Why;
use crate::opening::Opening;
use crate::round::{Ask, Choice, Kind, Moment, Stop, Trouble};
use crate::stakes::Luck;

const fn say(who: Id) -> &'static Pronouns {
    &ROLES[who].say
}

/// A name as it goes in the middle of a sentence: "the Medic", "Signals".
fn the(who: Id) -> String {
    let name = ROLES[who].name;
    if name == "Signals" {
        name.to_owned()
    } else {
        format!("the {name}")
    }
}

/// A room as it goes in the middle of a sentence.
fn place(room: RoomId) -> String {
    ROOMS[room].name.to_lowercase()
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// A hatch, as seen from where somebody is: by the room on its far side.
#[must_use]
pub fn hatch(g: &Game, who: Id, d: DoorId) -> String {
    place(DOORS[d].beyond(g.room_of(who)))
}

#[must_use]
pub const fn machine(m: Machine) -> &'static str {
    match m {
        Machine::Helm => "helm",
        Machine::Radio => "radio",
        Machine::Engine => "engine",
        Machine::PortPump => "port pump",
        Machine::StarPump => "ballast pump",
        Machine::Lure => "lure",
    }
}

/// What goes on an action's panel. `g` is the ship as the action finds it.
#[must_use]
pub fn caption(g: &Game, id: Id, act: &Act) -> String {
    match *act {
        Act::Walk(t) => {
            let there = crate::game::room_near(t);
            if there == g.room_of(id) {
                "Cross the room".to_owned()
            } else {
                format!("Go to {}", place(there))
            }
        }
        Act::Engage(Mark::Person(p)) => format!("Engage {}", the(p)),
        Act::Engage(_) => "Lie in wait".to_owned(),
        Act::Shoot(Mark::Person(p)) => format!("Shoot {}", the(p)),
        Act::Shoot(Mark::Lamp(_)) => "Shoot the lamp".to_owned(),
        Act::Shoot(Mark::Machine(m)) => format!("Shoot the {}", machine(m)),
        Act::Shoot(Mark::Tile(_)) => "Cover that spot".to_owned(),
        Act::Breach(d) => {
            let verb = if g.hatches[d] == Hatch::Sealed {
                "Unseal"
            } else {
                "Breach"
            };
            format!("{verb} {}", hatch(g, id, d))
        }
        Act::Use(job) => match job {
            Job::Course => "Set the course".to_owned(),
            Job::Undo => "Turn us back".to_owned(),
            Job::Beacon => "Send the beacon".to_owned(),
            Job::Jam => "Jam the beacon".to_owned(),
            Job::Pump(r) => format!("Pump {}", place(r)),
            Job::Lamp(r) => {
                let way = if g.places[r].lamp == Lamp::On {
                    "out"
                } else {
                    "on"
                };
                format!("{} lights {way}", ROOMS[r].name)
            }
            Job::Lure => "Light the lure".to_owned(),
        },
        Act::Mend(Mend::Leak(_)) => "Patch the leak".to_owned(),
        Act::Mend(Mend::Machine(m)) => format!("Fix the {}", machine(m)),
        Act::Mend(Mend::Person(p)) if p == id => "Patch yourself up".to_owned(),
        Act::Mend(Mend::Person(p)) => format!("Treat {}", the(p)),
        Act::Order(p, _) => format!("Order {}", the(p)),
        Act::Focus => "Focus".to_owned(),
        Act::Busy => "Set the charge".to_owned(),
    }
}

/// The heading on an odds card: what it is being done to.
#[must_use]
pub fn target(g: &Game, id: Id, act: &Act) -> String {
    match *act {
        Act::Engage(Mark::Person(p))
        | Act::Shoot(Mark::Person(p))
        | Act::Mend(Mend::Person(p))
        | Act::Order(p, _) => ROLES[p].name.to_owned(),
        Act::Shoot(Mark::Lamp(r)) => format!("{} lamp", ROOMS[r].name),
        Act::Shoot(Mark::Machine(m)) | Act::Mend(Mend::Machine(m)) => capital(machine(m)),
        Act::Breach(d) => format!("{} hatch", capital(&hatch(g, id, d))),
        Act::Mend(Mend::Leak(r)) => format!("{} leak", ROOMS[r].name),
        _ => caption(g, id, act),
    }
}

/// What happens if it works, and what happens if it does not.
#[must_use]
pub fn ends(g: &Game, id: Id, act: &Act) -> (String, String) {
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    match *act {
        Act::Engage(Mark::Person(p)) => {
            let s = say(p);
            let held = g.people[p].held.is_some_and(|h| h != id);
            (
                if held {
                    format!("{} hurt", s.theyre)
                } else {
                    format!("{} pinned this round", s.theyre)
                },
                format!("{} grab{} you first", s.they, s.s),
            )
        }
        Act::Engage(_) => pair("Whoever comes is pinned", "They get past"),
        Act::Shoot(mark) => {
            let win = match mark {
                Mark::Person(p) if g.people[p].health == Health::Hurt => {
                    format!("{} down", say(p).theyre)
                }
                Mark::Person(p) => format!("{} hurt", say(p).theyre),
                Mark::Lamp(r) => format!("{} goes dark", ROOMS[r].name),
                Mark::Machine(m) => format!("The {} is dead", machine(m)),
                Mark::Tile(_) => "Whoever is there is hurt".to_owned(),
            };
            let lose = match stray(g, id, mark) {
                Stray::Person(p) => format!("You hit {}", the(p)),
                Stray::Machine(m) => format!("You hit the {}", machine(m)),
                Stray::Hull(_) => "You hole the hull".to_owned(),
            };
            (win, lose)
        }
        Act::Breach(d) if g.hatches[d] == Hatch::Sealed => pair("It opens", "It opens, and leaks"),
        Act::Breach(_) => pair("It opens", "It opens, and they all hear"),
        Act::Use(job) => match job {
            Job::Course => pair("The course moves on", "Half as far, and they see"),
            Job::Undo => pair("The course goes back", "Half as far back"),
            Job::Beacon => pair("The beacon moves on", "Half as far"),
            Job::Jam => pair("The beacon goes back", "Half as far, and they see"),
            Job::Pump(r) => (
                format!("{} drains", ROOMS[r].name),
                "It drains at half speed".to_owned(),
            ),
            Job::Lamp(r) => {
                let now = if g.places[r].lamp == Lamp::On {
                    "goes dark"
                } else {
                    "lights up"
                };
                (
                    format!("{} {now}", ROOMS[r].name),
                    "It does, and they see who".to_owned(),
                )
            }
            Job::Lure => (
                format!("It eats that, and is gone {FEAST} rounds"),
                format!("Gone {SNACK} rounds, and they see who"),
            ),
        },
        Act::Mend(Mend::Leak(r)) if g.places[r].slowed => pair("It holds", "It holds"),
        Act::Mend(Mend::Leak(_)) => pair("It holds", "It slows for a round"),
        Act::Mend(Mend::Machine(m)) if g.machines[m.index()] == Wear::Damaged => {
            pair("It runs", "It runs")
        }
        Act::Mend(Mend::Machine(_)) => pair("It runs", "It runs badly"),
        Act::Mend(Mend::Person(p)) => {
            let s = say(p);
            (
                if g.people[p].health == Health::Down {
                    format!("{} back up", s.theyre)
                } else {
                    format!("{} fine", s.theyre)
                },
                format!("{} no better, but won’t get worse", s.theyre),
            )
        }
        Act::Order(p, d) => {
            let s = say(p);
            let does = match d {
                Demand::StepAway => format!("{} step{} away", s.they, s.s),
                Demand::Open(_) => format!("{} open{} it", s.they, s.s),
                Demand::Lock(_) => format!("{} lock{} it", s.they, s.s),
                Demand::GoTo(r) => format!("{} go{} to {}", s.they, es(s), place(r)),
                Demand::Help(_) => format!("{} help{}", s.they, s.s),
                Demand::StopBeacon => "The beacon goes back".to_owned(),
                Demand::SetCourse => "The course moves on".to_owned(),
            };
            (does, format!("{} call{} your bluff", s.they, s.s))
        }
        Act::Focus => pair("+20 to your next roll", ""),
        Act::Walk(_) | Act::Busy => pair("", ""),
    }
}

const fn es(s: &Pronouns) -> &'static str {
    if s.s.is_empty() { "" } else { "es" }
}

/// A reason on an odds card.
#[must_use]
pub fn reason(id: Id, act: &Act, why: Why) -> String {
    let p = match *act {
        Act::Engage(Mark::Person(p))
        | Act::Shoot(Mark::Person(p))
        | Act::Mend(Mend::Person(p))
        | Act::Order(p, _) => Some(p),
        _ => None,
    };
    let s = p.map_or(&ROLES[id].say, say);
    let order = matches!(act, Act::Order(..));
    let text = match why {
        Why::First => "You move first",
        Why::Distracted => return format!("{} looking elsewhere", s.theyre),
        Why::Hurt => return format!("{} hurt", s.theyre),
        Why::Bigger => return format!("{} bigger", s.theyre),
        Why::Braced => return format!("{} braced", s.theyre),
        Why::NotAFighter => "You’re no fighter",
        Why::ClearShot => "Clear shot",
        Why::InTheHatch => "Braced in the hatch",
        Why::Small => "Small target",
        Why::Cover => "Behind cover",
        Why::Dark => "In the dark",
        Why::Engineer => "Engineer",
        Why::Water if matches!(act, Act::Breach(_)) => "Water behind it",
        Why::Water => "In the water",
        Why::Computers => "Knows computers",
        Why::Damaged => "The screen’s cracked",
        Why::Grabbed => "Somebody has hold of you",
        Why::Help => "A second pair of hands",
        Why::Waist => "Waist-deep",
        Why::Healer => "Healer",
        Why::Bandaged => "Already bandaged",
        Why::Focused => "Focused",
        Why::Weapon => return format!("Harpoon on {}", s.them),
        Why::NoWayOut => "No way out",
        Why::Alone => return format!("{} alone", s.theyre),
        Why::Beside => return format!("You’re right beside {}", s.them),
        Why::Rising => return format!("It gets {} out of the water", s.them),
        Why::Scared => "Scared of the dark",
        Why::Leader => "The Captain is watching",
        Why::Danger => "It’s dangerous",
        Why::Doom => return format!("{} you’ll sink them", thinks(s)),
        Why::Bluffed => "You bluffed before",
        Why::TooLate => "The beacon is out",
        Why::OnlyAHatch => "It’s only a hatch",
        Why::WouldAnyway => return format!("{} want{} to anyway", s.they, s.s),
        Why::WantsItMost => "The beacon is all they have",
        Why::FearsItMost => "It’s where they’re afraid of",
        Why::Rushed => "In a hurry",
    };
    debug_assert!(order || !matches!(why, Why::Weapon));
    text.to_owned()
}

fn thinks(s: &Pronouns) -> &'static str {
    if s.s.is_empty() { "Think" } else { "Thinks" }
}

/// An order, on its button.
#[must_use]
pub fn demand(g: &Game, who: Id, d: Demand) -> String {
    match d {
        Demand::StepAway => "Step away".to_owned(),
        Demand::Open(d) => format!("Open {}", hatch(g, who, d)),
        Demand::Lock(d) => format!("Lock {}", hatch(g, who, d)),
        Demand::GoTo(r) => format!("Go to {}", place(r)),
        Demand::Help(Mend::Person(p)) => format!("Help {}", the(p)),
        Demand::Help(_) => "Help with the leak".to_owned(),
        Demand::StopBeacon => "Stop the beacon".to_owned(),
        Demand::SetCourse => "Set our course".to_owned(),
    }
}

/// Something somebody says: in runes, and then what it means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quote {
    pub who: Id,
    /// Lojban, and correct.
    pub runes: &'static str,
    pub means: String,
}

/// What somebody in a panel says out loud, if it is worth hearing.
#[must_use]
pub fn quote(m: &Moment) -> Option<Quote> {
    let (who, runes, means) = match m.kind {
        Kind::Did { act, outcome } => match (act, outcome) {
            (Act::Order(_, d), Outcome::Obeyed(p)) => {
                let (runes, means) = yes(p, d);
                (p, runes, means.to_owned())
            }
            (_, Outcome::Refused(p)) => {
                let (runes, means) = no(p, m.before.people[p].bluffs > 0);
                (p, runes, means.to_owned())
            }
            _ => return None,
        },
        Kind::Chose {
            choice: Choice::CallFriend(f),
            ..
        } => {
            let them = m.who.map_or("them", |w| say(w).them);
            (f, "ko cliva", format!("Get off {them}!"))
        }
        Kind::Flooded { room, level: 2.. } if room != COMMAND => {
            let who =
                (0..m.after.people.len()).find(|&p| m.after.up(p) && m.after.room_of(p) == room)?;
            (who, "lo djacu cu banro", "It’s still coming in!".to_owned())
        }
        _ => return None,
    };
    Some(Quote { who, runes, means })
}

/// Doing as they are told.
const fn yes(who: Id, d: Demand) -> (&'static str, &'static str) {
    match d {
        Demand::StepAway => ("ko surla", "Easy. Easy."),
        Demand::Open(_) => ("kalri", "It’s open!"),
        Demand::Lock(_) => ("ganlo", "There. Locked."),
        Demand::GoTo(_) => ("mi klama", "I’m going!"),
        Demand::Help(_) => ("mi sidju do", "Fine. I’ll help."),
        Demand::StopBeacon => ("xu do gleki", "It’s off. Happy?"),
        Demand::SetCourse if ROLES[who].leads => ("do ponse lo bloti", "She’s yours."),
        Demand::SetCourse => ("mi tinbe do", "Wherever you say."),
    }
}

/// Not doing as they are told, which everybody does in their own way.
const fn no(who: Id, again: bool) -> (&'static str, &'static str) {
    let role = &ROLES[who];
    if again {
        ("mi na krici", "I don’t believe you.")
    } else if role.leads {
        ("na bu'u lo mi bloti", "Not on my ship.")
    } else if role.computers {
        ("do nitcu mi", "You need me.")
    } else if role.engineer {
        ("ko troci", "Go on. Try it.")
    } else {
        ("na go'i", "No.")
    }
}

/// What is lettered over a panel, for something the picture can't say by
/// itself. Whoever draws it decides how loud it is.
#[must_use]
pub fn callout(m: &Moment) -> Option<String> {
    let ours = |w: Id| m.before.people[w].side == Side::Hijackers;
    let us = m.who.is_some_and(ours);
    let down = |p: Id| m.after.people[p].health == Health::Down;
    // The same thing isn't said the same way twice running.
    let one_of = |all: &[&str]| {
        let n = m.before.round as usize + m.beat + m.who.unwrap_or(0);
        all[n % all.len()].to_owned()
    };
    let text = match m.kind {
        Kind::Did { outcome, .. } => match outcome {
            Outcome::Pinned(p) if ours(p) => one_of(&["Grabbed!", "Nabbed!"]),
            Outcome::Pinned(p) => {
                let got = format!("Got {}!", say(p).them);
                one_of(&["Gotcha!", &got, "Going nowhere!"])
            }
            Outcome::Beaten(p) if down(p) => "Floored!".to_owned(),
            Outcome::Beaten(_) => "Right in the ribs!".to_owned(),
            Outcome::Caught(_) => "Too slow!".to_owned(),
            Outcome::Slipped(_) => one_of(&["Not today!", "Too slow!"]),
            Outcome::Hit(p) if down(p) => format!("{} down!", say(p).theyre),
            Outcome::Hit(p) if ours(p) => format!("{} hit!", say(p).theyre),
            Outcome::Hit(_) => "Bullseye!".to_owned(),
            Outcome::Stray(p) => format!("Not {}!", the(p)),
            Outcome::Dark(_) => "Lights out!".to_owned(),
            Outcome::Wrecked(m) => format!("Scratch one {}!", machine(m)),
            Outcome::StrayWreck(m) => format!("Not the {}!", machine(m)),
            Outcome::Holed(_) => "That was the hull!".to_owned(),
            Outcome::Opened(d) if m.before.hatches[d] == Hatch::Sealed => "Cracked it!".to_owned(),
            Outcome::Opened(_) if us => "We’re in!".to_owned(),
            Outcome::Opened(_) => "It’s open!".to_owned(),
            Outcome::OpenedLoud(_) => "So much for quiet!".to_owned(),
            Outcome::OpenedLeaking(_) => "Here comes the sea!".to_owned(),
            Outcome::Done(Job::Course) => match m.after.course {
                COURSE.. => "Bring us home!",
                6.. => "Nearly there!",
                4.. => "Halfway there!",
                _ => "New heading!",
            }
            .to_owned(),
            Outcome::Half(Job::Course) if m.after.course >= COURSE => "Bring us home!".to_owned(),
            Outcome::Half(Job::Course) => "The wheel’s fighting back!".to_owned(),
            Outcome::Done(Job::Undo) => "Wrong way!".to_owned(),
            Outcome::Half(Job::Undo) => "We’re drifting!".to_owned(),
            Outcome::Done(Job::Beacon) if m.after.sent() => return None,
            Outcome::Done(Job::Beacon) if m.after.beacon > 2 => "Almost through!".to_owned(),
            Outcome::Done(Job::Beacon) => "Calling home!".to_owned(),
            Outcome::Half(Job::Beacon) if m.after.sent() => return None,
            Outcome::Half(Job::Beacon) => "Hello? Hello?".to_owned(),
            Outcome::Done(Job::Jam) => "Nothing but static!".to_owned(),
            Outcome::Done(Job::Lure) => "Dinner is served!".to_owned(),
            Outcome::Half(Job::Jam | Job::Pump(_) | Job::Lamp(_) | Job::Lure) if us => {
                "They noticed!".to_owned()
            }
            Outcome::Patched(_) => "It holds!".to_owned(),
            Outcome::Slowed(_) => "That won’t hold!".to_owned(),
            Outcome::Fixed(_) => "Good as new!".to_owned(),
            Outcome::Nursed(_) => "Don’t breathe on it!".to_owned(),
            Outcome::Treated(p) if m.before.people[p].health == Health::Down => {
                format!("Back on {} feet!", say(p).their)
            }
            Outcome::Treated(_) => "On the mend!".to_owned(),
            Outcome::Bandaged(p) if down(p) => "Hang in there!".to_owned(),
            _ => return None,
        },
        Kind::Chose { choice, won, .. } => match (choice, won) {
            (Choice::BreakFree, true) => "Loose!",
            (Choice::BreakFree, false) => "No good!",
            (Choice::PushThrough, _) => "Just made it!",
            _ => return None,
        }
        .to_owned(),
        Kind::Walked {
            stopped: Some(Stop::Ambushed(_)),
            ..
        } => if us { "Ambush!" } else { "Gotcha!" }.to_owned(),
        Kind::Staggered(trouble) if us => match trouble {
            Trouble::Grabbed(_) => "Held fast!",
            Trouble::Gone(_) => "Gone!",
            Trouble::Shut(_) => "Shut out!",
            Trouble::Dark(_) => "Can’t see a thing!",
            Trouble::Water(_) => "Too deep!",
            Trouble::Dazed => "Winded!",
        }
        .to_owned(),
        Kind::Swept(p) => format!("Swept off {} feet!", say(p).their),
        Kind::BeaconSent => "Mayday!".to_owned(),
        Kind::Struck { lamp: true, .. } => "Lights out!".to_owned(),
        Kind::Bitten => "It took the bait!".to_owned(),
        Kind::Loomed(_) if m.before.fed > 0 => "It’s back!".to_owned(),
        Kind::Flooded { room, level } if room == COMMAND => match level {
            0 | 1 => "Water on the bridge!",
            _ => "The helm’s going under!",
        }
        .to_owned(),
        _ => return None,
    };
    Some(text)
}

/// What there is to say about a roll that is a story by itself.
#[must_use]
pub const fn luck(l: Luck) -> &'static str {
    match l {
        Luck::LongShot => "Long shot!",
        Luck::Fluke => "Of all the luck!",
        Luck::Hair => "By a hair!",
        Luck::SoClose => "So close!",
    }
}

/// What has gone wrong, shouted.
#[must_use]
pub fn trouble(g: &Game, ask: &Ask) -> String {
    match ask.trouble {
        Trouble::Grabbed(by) => {
            let s = say(by);
            let got = if s.s.is_empty() { "’ve" } else { "’s" };
            format!("{}{got} got you!", s.they)
        }
        Trouble::Gone(Some(p)) if g.up(p) => format!("{} gone!", say(p).theyre),
        Trouble::Gone(_) => "Too late!".to_owned(),
        Trouble::Shut(_) => "It’s shut!".to_owned(),
        Trouble::Dark(_) => "Lights out!".to_owned(),
        Trouble::Water(_) => "The water’s up!".to_owned(),
        Trouble::Dazed => String::new(),
    }
}

/// A way it can go: its name, what it gets you, and what it costs.
#[must_use]
pub fn way(g: &Game, ask: &Ask, choice: Choice) -> (String, String, String) {
    let line = |a: &str, b: &str, c: &str| (a.to_owned(), b.to_owned(), c.to_owned());
    match choice {
        Choice::KeepGoing => {
            let (win, lose) = ends(g, ask.who, &ask.act);
            ("Keep going".to_owned(), win, lose)
        }
        Choice::BreakFree => {
            let by = match ask.trouble {
                Trouble::Grabbed(by) => by,
                _ => ask.who,
            };
            let s = say(by);
            (
                "Break free".to_owned(),
                "You’re loose".to_owned(),
                format!("{} hold{} on", s.they, s.s),
            )
        }
        Choice::CallFriend(f) => {
            let s = say(f);
            (
                format!("Call {}", the(f)),
                format!("{} come{} and help{}", s.they, s.s, s.s),
                format!(
                    "{} drop{} what {} doing",
                    s.they,
                    s.s,
                    s.theyre.to_lowercase()
                ),
            )
        }
        Choice::Switch(act) => {
            let (win, lose) = ends(g, ask.who, &act);
            (caption(g, ask.who, &act), win, lose)
        }
        Choice::Follow(_) => line("Follow", "You get closer", "Nothing else"),
        Choice::Hold => line("Hold", "+20 to your next roll", "You stay put"),
        Choice::Force(d) => {
            let (win, lose) = ends(g, ask.who, &Act::Breach(d));
            ("Force it".to_owned(), win, lose)
        }
        Choice::GoRound(_) => line("Go round", "You find another way", "It’s further"),
        Choice::Listen(_) => line("Listen", "You learn who’s behind it", "It stays shut"),
        Choice::ShootAnyway => {
            let (win, lose) = ends(g, ask.who, &ask.act);
            ("Shoot anyway".to_owned(), win, lose)
        }
        Choice::Drop => line("Get down", "You’re hard to hit", "+10 to your next roll"),
        Choice::PushThrough => line("Push through", "You get there", "You lose your next action"),
        Choice::BackOut => line("Back out", "You keep your feet", "You stay where you are"),
    }
}

/// Roughly what somebody in the crew is up to.
#[must_use]
pub fn intent(id: Id, i: Intent) -> String {
    let s = say(id);
    match i {
        Intent::Beacon => "At the beacon".to_owned(),
        Intent::Course => "After the course".to_owned(),
        Intent::Leak(_) => "On the leak".to_owned(),
        Intent::Repair(m) => format!("Fixing the {}", machine(m)),
        Intent::Hunt(p) => format!("After {}", the(p)),
        Intent::Help(p) => format!("Helping {}", the(p)),
        Intent::Flee => "Running".to_owned(),
        Intent::Hide => "Hiding".to_owned(),
        Intent::Pump => "On the pumps".to_owned(),
        Intent::Wait => format!("Catching {} breath", s.their),
    }
}

/// How it starts.
#[must_use]
pub const fn opening(o: Opening) -> &'static str {
    match o {
        Opening::Aboard => "Three more aboard than anybody counted.",
        Opening::Cargo => "The cargo let itself in.",
        Opening::Cells => "They forgot the cells have a ladder.",
        Opening::Apart => "One aft. One forward. One at lunch.",
        Opening::Holed => "She was leaking before we got here.",
    }
}

/// What somebody is for, in as few words as will do.
#[must_use]
pub const fn trade(who: Id) -> &'static str {
    let r = &ROLES[who];
    if r.armed {
        "Breaks it. Fixes it."
    } else if r.computers {
        "Any screen. Any hatch."
    } else {
        "Knocks them down. Gets us up."
    }
}

/// How it ended.
#[must_use]
pub const fn end(e: End) -> &'static str {
    match e {
        End::Arrived => "Home and dry",
        End::Overrun => "Back in their hands",
        End::Sunk => "Down with all hands",
    }
}

/// A side, for a label.
#[must_use]
pub const fn side(s: Side) -> &'static str {
    match s {
        Side::Hijackers => "Hijackers",
        Side::Crew => "Crew",
    }
}
