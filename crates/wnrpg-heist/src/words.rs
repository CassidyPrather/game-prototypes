//! Every word the player reads that depends on what is happening.
//!
//! They say what happens, in as few words as will do, and nothing a picture
//! already says. They live beside the rules so that the tests can check that
//! nothing is left unsaid before a commitment.

use crate::act::{Act, Demand, Job, Mark, Mend, Outcome, Stray, stray};
use crate::brain::Intent;
use crate::deck::{DOORS, DoorId, ROOMS, RoomId};
use crate::game::{End, Game, Hatch, Health, Id, Lamp, Machine, Pronouns, ROLES, Side};
use crate::odds::Why;
use crate::round::{Ask, Choice, Kind, Trouble};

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
        },
        Act::Mend(Mend::Leak(_)) => pair("It holds", "It slows for a round"),
        Act::Mend(Mend::Machine(m)) if g.machines[m.index()] == crate::game::Wear::Damaged => {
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

/// The word or two stamped on a panel, when the picture needs one.
#[must_use]
pub fn stamp(kind: &Kind) -> Option<String> {
    let text = match *kind {
        Kind::Did { act, outcome } => match outcome {
            Outcome::Pinned(_) => "Pinned",
            Outcome::Beaten(p) | Outcome::Hit(p) => {
                return Some(format!("{} hurt", say(p).theyre));
            }
            Outcome::Caught(_) => "Caught",
            Outcome::Slipped(_) => "Missed",
            Outcome::Dark(_) => "Lights out",
            Outcome::Wrecked(m) | Outcome::StrayWreck(m) => {
                return Some(format!("There goes the {}", machine(m)));
            }
            Outcome::Holed(_) => "Through the hull",
            Outcome::Stray(p) => return Some(format!("Hit {}", the(p))),
            Outcome::Opened(_) => "Open",
            Outcome::OpenedLoud(_) => "They heard that",
            Outcome::OpenedLeaking(_) => "It’s leaking",
            Outcome::Done(Job::Beacon) => "Beacon up",
            Outcome::Done(Job::Course) => "On course",
            Outcome::Done(Job::Undo) => "Turned back",
            Outcome::Done(Job::Jam) => "Jammed",
            Outcome::Half(Job::Pump(_) | Job::Lamp(_)) => "They saw that",
            Outcome::Half(_) => "Half way",
            Outcome::Patched(_) => "It holds",
            Outcome::Slowed(_) => "It slows",
            Outcome::Fixed(_) => "Running",
            Outcome::Nursed(_) => "Just about running",
            Outcome::Treated(p) if act == Act::Mend(Mend::Person(p)) => "Better",
            Outcome::Bandaged(_) => "Stable",
            Outcome::Obeyed(p) => {
                let s = say(p);
                return Some(format!("{} do{} it", s.they, es(s)));
            }
            Outcome::Refused(_) => "Called your bluff",
            _ => return None,
        },
        Kind::Chose { choice, won, .. } => match (choice, won) {
            (Choice::BreakFree, true) | (Choice::CallFriend(_), _) => "Loose",
            (Choice::BreakFree, false) => "Still held",
            (Choice::PushThrough, _) => "Through, just",
            _ => return None,
        },
        Kind::Walked {
            stopped: Some(crate::round::Stop::Ambushed(_)),
            ..
        } => "Caught",
        Kind::BeaconSent => "The beacon is out",
        Kind::Struck { lamp: true, .. } => "Lights out",
        _ => return None,
    };
    Some(text.to_owned())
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

/// How it ended.
#[must_use]
pub const fn end(e: End) -> &'static str {
    match e {
        End::Arrived => "You made it",
        End::Overrun => "Nobody left standing",
        End::Sunk => "The ship settles",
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
