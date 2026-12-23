//! Everything that is true at one moment.
//!
//! Water, breaches and the two jobs are counted in halves, because a failed
//! roll is worth half of what it was for.

use wnrpg_core::rng::Rng;

use crate::deck::{
    self, BALLAST_PORT, BALLAST_STAR, COMMAND, COMMS, DOORS, DoorId, ENGINE_LOW, ENGINE_TOP,
    Ground, ROOMS, Reach, RoomId, Tile, WEAPONS, bottom, top,
};

/// Index into [`Game::people`].
pub type Id = usize;

/// How many people there are.
pub const PEOPLE: usize = 6;

/// Whose side somebody is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Hijackers,
    Crew,
}

/// Fine, then hurt, then down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Health {
    Down,
    Hurt,
    Fine,
}

/// How to talk about somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pronouns {
    pub they: &'static str,
    /// "He's", "they're".
    pub theyre: &'static str,
    pub them: &'static str,
    pub their: &'static str,
    /// What goes on the end of a verb: "he holds", "they hold".
    pub s: &'static str,
}

const HE: Pronouns = Pronouns {
    they: "He",
    theyre: "He’s",
    them: "him",
    their: "his",
    s: "s",
};
const SHE: Pronouns = Pronouns {
    they: "She",
    theyre: "She’s",
    them: "her",
    their: "her",
    s: "s",
};
const THEY: Pronouns = Pronouns {
    they: "They",
    theyre: "They’re",
    them: "them",
    their: "their",
    s: "",
};

/// Who somebody is. The rules ask about these and never about a name, so
/// that a new cast is a new table.
#[derive(Clone, Copy, Debug)]
pub struct Role {
    /// Their art, `assets/submarine/cast/<key>.png`.
    pub key: &'static str,
    pub name: &'static str,
    pub say: Pronouns,
    pub side: Side,
    /// Tiles a walk is worth.
    pub walk: u16,
    pub fights: bool,
    pub engineer: bool,
    pub computers: bool,
    pub heals: bool,
    /// Carries a weapon.
    pub armed: bool,
    /// Hard to hold on to.
    pub big: bool,
    /// The rest of the crew stand firmer beside them.
    pub leads: bool,
    /// Works hatches from across a room.
    pub remote: bool,
    pub starts: Tile,
}

const NOBODY: Role = Role {
    key: "",
    name: "",
    say: THEY,
    side: Side::Crew,
    walk: 3,
    fights: false,
    engineer: false,
    computers: false,
    heals: false,
    armed: false,
    big: false,
    leads: false,
    remote: false,
    starts: top(8, 6),
};

/// The cast, hijackers first.
pub const ROLES: [Role; PEOPLE] = [
    Role {
        key: "breaker",
        name: "Breaker",
        say: SHE,
        side: Side::Hijackers,
        walk: 4,
        fights: true,
        engineer: true,
        armed: true,
        starts: top(9, 6),
        ..NOBODY
    },
    Role {
        key: "splicer",
        name: "Splicer",
        say: THEY,
        side: Side::Hijackers,
        computers: true,
        remote: true,
        starts: top(13, 2),
        ..NOBODY
    },
    Role {
        key: "medic",
        name: "Medic",
        say: SHE,
        side: Side::Hijackers,
        walk: 4,
        fights: true,
        heals: true,
        starts: bottom(9, 6),
        ..NOBODY
    },
    Role {
        key: "captain",
        name: "Captain",
        say: HE,
        fights: true,
        big: true,
        leads: true,
        starts: top(8, 2),
        ..NOBODY
    },
    Role {
        key: "signals",
        name: "Signals",
        say: SHE,
        computers: true,
        starts: top(13, 6),
        ..NOBODY
    },
    Role {
        key: "engineer",
        name: "Engineer",
        say: HE,
        engineer: true,
        big: true,
        starts: bottom(3, 3),
        ..NOBODY
    },
];

/// One person, as they are now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    /// Their side now, which is not always the one they started on.
    pub side: Side,
    pub at: Tile,
    pub health: Health,
    pub dead: bool,
    /// Who has hold of them, until the round ends or they get loose.
    pub held: Option<Id>,
    /// Actions they will lose.
    pub dazed: u8,
    /// Set themselves for whatever is coming, until the round ends.
    pub braced: bool,
    /// Points towards their next roll.
    pub focus: i32,
    /// Bandaged: treating them again is easier, and they float.
    pub stable: bool,
    /// Threats made at them that came to nothing.
    pub bluffs: i32,
    /// The tile they are lying in wait for.
    pub guards: Option<Tile>,
    /// Who hurt them last.
    pub hurt_by: Option<Id>,
}

/// A hatch, which is a tile with an opinion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hatch {
    Open,
    /// Shut. Crew, or whoever has a computer, can open it for nothing.
    Locked,
    /// Shut for good, unless somebody takes a bar to it.
    Sealed,
}

/// A room's lamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lamp {
    On,
    Off,
    Broken,
}

/// A room, as it is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// Halves of a level, up to [`FULL`].
    pub water: u8,
    /// Halves of a level let in each round.
    pub breach: u8,
    /// The breach lets in half as much this round.
    pub slowed: bool,
    pub lamp: Lamp,
}

/// Water up to the ceiling, in halves.
pub const FULL: u8 = 6;

/// Something that can be wrecked and mended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Machine {
    /// The computer in command.
    Helm,
    /// The computer in comms, the only one with the beacon.
    Radio,
    Engine,
    PortPump,
    StarPump,
    /// The lever in weapons that lights the lure outside. One bite and it is
    /// gone, and nobody can mend that.
    Lure,
}

pub const MACHINES: [Machine; 6] = [
    Machine::Helm,
    Machine::Radio,
    Machine::Engine,
    Machine::PortPump,
    Machine::StarPump,
    Machine::Lure,
];

impl Machine {
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The tiles it stands on. The engine is on both decks.
    #[must_use]
    pub const fn tiles(self) -> &'static [Tile] {
        match self {
            Self::Helm => const { &[top(9, 0)] },
            Self::Radio => const { &[top(15, 7)] },
            Self::Engine => const { &[top(1, 4), top(2, 4), bottom(1, 4), bottom(2, 4)] },
            Self::PortPump => const { &[bottom(13, 0)] },
            Self::StarPump => const { &[bottom(13, 5)] },
            Self::Lure => const { &[top(20, 2)] },
        }
    }

    #[must_use]
    pub const fn room(self) -> RoomId {
        match self {
            Self::Helm => COMMAND,
            Self::Radio => COMMS,
            Self::Engine => ENGINE_LOW,
            Self::PortPump => BALLAST_PORT,
            Self::StarPump => BALLAST_STAR,
            Self::Lure => WEAPONS,
        }
    }

    /// Whether it is in this room, for the engine in either of its two.
    #[must_use]
    pub const fn in_room(self, room: RoomId) -> bool {
        self.room() == room || (matches!(self, Self::Engine) && room == ENGINE_TOP)
    }

    #[must_use]
    pub const fn is_computer(self) -> bool {
        matches!(self, Self::Helm | Self::Radio)
    }

    /// Whether somebody on this tile can work it.
    #[must_use]
    pub fn in_reach(self, from: Tile) -> bool {
        self.tiles()
            .iter()
            .any(|t| from.beside().contains(t) && deck::room_at(from) == deck::room_at(*t))
    }
}

/// How far gone a machine is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Wear {
    Working,
    /// Works, with difficulty.
    Damaged,
    Broken,
}

/// Steps of the course, in halves.
pub const COURSE: u8 = 8;
/// Steps of the beacon, in halves.
pub const BEACON: u8 = 6;

/// Everything, at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    pub seed: u64,
    /// Rounds count from 1.
    pub round: u32,
    pub people: Vec<Person>,
    pub hatches: [Hatch; DOORS.len()],
    pub places: [Place; ROOMS.len()],
    pub machines: [Wear; MACHINES.len()],
    /// Halves of a step, up to [`COURSE`].
    pub course: u8,
    /// Halves of a step, up to [`BEACON`].
    pub beacon: u8,
    /// The ship is already coming about: no more course until next round.
    pub steered: bool,
    /// The beacon is already charging, likewise.
    pub called: bool,
    /// The room the pumps are on, and halves a round they take out of it.
    pub pump: Option<(RoomId, u8)>,
    /// The round it first strikes in.
    pub wakes: u32,
    /// The room it will strike next.
    pub omen: Option<RoomId>,
    /// The lure is lit, and it would rather have that than a room. This is
    /// how many rounds it will be busy with it afterwards; 0 is not lit.
    pub lure: u8,
    /// Rounds until it is hungry again.
    pub fed: u8,
    /// How many times it has struck.
    pub strikes: u32,
    /// Where the crew last knew each hijacker to be.
    pub known: [Option<Tile>; PEOPLE],
    /// The hijackers have done the crew a good turn.
    pub trusted: bool,
    /// Whoever cannot live with it, until they act on it.
    pub grieving: Option<Id>,
    /// 0 before anybody has died, then how far along that is.
    pub grief: u8,
    /// Crew whose plan somebody heard through a hatch.
    pub overheard: [bool; PEOPLE],
    pub end: Option<End>,
}

/// How it came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The ship is where they were taking it.
    Arrived,
    /// Nobody is left to take it.
    Overrun,
    /// Command is under water.
    Sunk,
}

impl Game {
    /// A fresh voyage.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let dry = Place {
            water: 0,
            breach: 0,
            slowed: false,
            lamp: Lamp::On,
        };
        let mut g = Self {
            seed,
            round: 1,
            people: ROLES
                .iter()
                .map(|r| Person {
                    side: r.side,
                    at: r.starts,
                    health: Health::Fine,
                    dead: false,
                    held: None,
                    dazed: 0,
                    braced: false,
                    focus: 0,
                    stable: false,
                    bluffs: 0,
                    guards: None,
                    hurt_by: None,
                })
                .collect(),
            hatches: [Hatch::Open; DOORS.len()],
            places: [dry; ROOMS.len()],
            machines: [Wear::Working; MACHINES.len()],
            course: 0,
            beacon: 0,
            steered: false,
            called: false,
            pump: None,
            wakes: crate::tide::WAKES,
            omen: None,
            lure: 0,
            fed: 0,
            strikes: 0,
            known: [None; PEOPLE],
            trusted: false,
            grieving: None,
            grief: 0,
            overheard: [false; PEOPLE],
            end: None,
        };
        g.hatches[1] = Hatch::Locked;
        g.hatches[4] = Hatch::Locked;
        g.hatches[13] = Hatch::Sealed;
        g.look_around();
        g
    }

    /// A stream of rolls for one purpose in this round, the same every time
    /// it is asked for.
    #[must_use]
    pub fn dice(&self, label: u64) -> Rng {
        Rng::new(self.seed)
            .fork(u64::from(self.round))
            .fork(label.wrapping_add(1))
    }

    /// Who this person is.
    #[must_use]
    pub fn role(&self, id: Id) -> &'static Role {
        &ROLES[id]
    }

    /// On their feet and able to act.
    #[must_use]
    pub fn up(&self, id: Id) -> bool {
        self.people[id].health > Health::Down && !self.people[id].dead
    }

    /// Everybody on a side, down or not, but not the dead.
    pub fn side(&self, side: Side) -> impl Iterator<Item = Id> + '_ {
        (0..self.people.len()).filter(move |&i| self.people[i].side == side && !self.people[i].dead)
    }

    /// Everybody on a side who is on their feet.
    pub fn standing(&self, side: Side) -> impl Iterator<Item = Id> + '_ {
        self.side(side).filter(|&i| self.up(i))
    }

    /// Whoever is on a tile. The dead are no longer in anybody's way.
    #[must_use]
    pub fn on(&self, t: Tile) -> Option<Id> {
        (0..self.people.len()).find(|&i| self.people[i].at == t && !self.people[i].dead)
    }

    /// The room somebody is in. Standing in a hatch is being in neither, so
    /// this takes the first of the two it joins.
    #[must_use]
    pub fn room_of(&self, id: Id) -> RoomId {
        room_near(self.people[id].at)
    }

    #[must_use]
    pub fn dark(&self, room: RoomId) -> bool {
        self.places[room].lamp != Lamp::On
    }

    /// The water where somebody stands, in whole levels.
    #[must_use]
    pub fn depth(&self, t: Tile) -> u8 {
        self.places[room_near(t)].water / 2
    }

    /// Whether this person has authority over hatches: the crew have, and
    /// so has whoever is at a working computer.
    #[must_use]
    pub fn has_keys(&self, id: Id) -> bool {
        self.people[id].side == Side::Crew || self.at_computer(id).is_some()
    }

    /// Whether they could lock or unlock this hatch for nothing.
    #[must_use]
    pub fn can_turn(&self, id: Id, door: DoorId) -> bool {
        let here = DOORS[door].touches(self.room_of(id));
        self.up(id)
            && self.hatches[door] != Hatch::Sealed
            && self.on(DOORS[door].at).is_none()
            && (self.at_computer(id).is_some()
                || (here && (self.people[id].side == Side::Crew || self.role(id).remote)))
    }

    /// The working computer they are standing at.
    #[must_use]
    pub fn at_computer(&self, id: Id) -> Option<Machine> {
        MACHINES.into_iter().find(|&m| {
            m.is_computer()
                && self.machines[m.index()] != Wear::Broken
                && self.places[m.room()].water < 4
                && m.in_reach(self.people[id].at)
        })
    }

    /// What it costs somebody to step onto a tile, or `None`.
    ///
    /// Crew open and shut locked hatches as they go through. `around` keeps
    /// the walk clear of everybody else.
    #[must_use]
    pub fn step_cost(&self, id: Id, t: Tile, climb: bool, around: bool) -> Option<u16> {
        if !deck::walkable(t) {
            return None;
        }
        if let Some(d) = deck::door_at(t) {
            match self.hatches[d] {
                Hatch::Open => {}
                Hatch::Locked if self.people[id].side == Side::Crew => {}
                Hatch::Locked | Hatch::Sealed => return None,
            }
        }
        if around && self.on(t).is_some_and(|other| other != id) {
            return None;
        }
        let rough = climb || deck::ground(t) == Ground::Rough;
        Some(match self.depth(t) {
            0 if rough => 2,
            0 => 1,
            1 => 2,
            // Waist-deep: one tile is a whole walk, whoever you are.
            _ => WADE,
        })
    }

    /// Everywhere somebody could get to, given long enough.
    #[must_use]
    pub fn reach(&self, id: Id) -> Reach {
        Reach::from(self.people[id].at, |t, climb| {
            self.step_cost(id, t, climb, true)
        })
    }

    /// The tiles one walk could end on, with what each costs.
    #[must_use]
    pub fn walks(&self, id: Id) -> Vec<(Tile, u16)> {
        let budget = self.role(id).walk;
        let reach = self.reach(id);
        reach
            .all()
            .into_iter()
            .filter(|&(t, c)| {
                t != self.people[id].at
                    && deck::can_stop(t)
                    // Wading, the first tile is always allowed.
                    && (c <= budget || (c >= WADE && reach.path(t).len() == 1))
            })
            .collect()
    }

    /// Whether there is a clear line from one tile to another: no bulkhead,
    /// no shut hatch, nothing tall.
    #[must_use]
    pub fn sees(&self, a: Tile, b: Tile) -> bool {
        if a == b {
            return true;
        }
        a.deck == b.deck
            && deck::line(a, b).into_iter().all(|t| match deck::ground(t) {
                Ground::Wall | Ground::Tall => false,
                Ground::Door => deck::door_at(t).is_some_and(|d| self.hatches[d] == Hatch::Open),
                _ => true,
            })
    }

    /// Whether something waist-high is in the way near the far end.
    #[must_use]
    pub fn covered(&self, from: Tile, to: Tile) -> bool {
        deck::line(from, to)
            .into_iter()
            .any(|t| deck::ground(t) == Ground::Low && t.touches(to))
    }

    /// Everybody sees whoever is in a lit room with them; a noise carries
    /// to the rest of the deck.
    pub fn look_around(&mut self) {
        for h in 0..self.people.len() {
            if self.people[h].side != Side::Hijackers {
                continue;
            }
            let room = self.room_of(h);
            let seen = !self.dark(room)
                && self.standing(Side::Crew).any(|c| {
                    self.room_of(c) == room || self.sees(self.people[c].at, self.people[h].at)
                });
            if seen {
                self.known[h] = Some(self.people[h].at);
            }
        }
    }

    /// This hijacker made a noise: the crew know where they are.
    pub fn heard(&mut self, id: Id) {
        if self.people[id].side == Side::Hijackers {
            self.known[id] = Some(self.people[id].at);
        }
    }

    /// Hurt somebody by one step. Says whether that killed them.
    pub fn hurt(&mut self, id: Id, by: Option<Id>) -> bool {
        let p = &mut self.people[id];
        p.hurt_by = by;
        match p.health {
            Health::Fine => p.health = Health::Hurt,
            Health::Hurt => {
                p.health = Health::Down;
                p.stable = false;
            }
            Health::Down => p.dead = true,
        }
        let (gone, dead) = (p.health == Health::Down, p.dead);
        if gone {
            self.let_go(id);
        }
        dead
    }

    /// Whether a machine works: not broken, and not waist-deep.
    #[must_use]
    pub fn runs(&self, m: Machine) -> bool {
        self.machines[m.index()] != Wear::Broken && self.places[m.room()].water < 4
    }

    /// Whether there is anything out there, or about to be.
    #[must_use]
    pub const fn stirs(&self) -> bool {
        self.round + 1 >= self.wakes
    }

    /// Whether the thing outside has the lure to go for.
    #[must_use]
    pub fn lured(&self) -> bool {
        self.lure > 0 && self.runs(Machine::Lure)
    }

    /// Somebody who is down or gone has hold of nobody.
    pub fn let_go(&mut self, id: Id) {
        for p in &mut self.people {
            if p.held == Some(id) {
                p.held = None;
            }
        }
        self.people[id].held = None;
        self.people[id].guards = None;
    }

    /// Rooms letting water in.
    pub fn leaks(&self) -> impl Iterator<Item = RoomId> + '_ {
        (0..ROOMS.len()).filter(|&r| self.places[r].breach > 0)
    }

    /// Things are bad enough that the crew would rather have the help.
    #[must_use]
    pub fn desperate(&self) -> bool {
        let deep = self.places.iter().filter(|p| p.water >= 4).count();
        deep >= 2 || self.side(Side::Crew).any(|c| !self.up(c))
    }

    /// The beacon is out.
    #[must_use]
    pub fn sent(&self) -> bool {
        self.beacon >= BEACON
    }
}

/// What a waist-deep tile costs: more than any two, so it is the whole walk.
pub const WADE: u16 = 8;

/// The room a tile is in, or the first one its hatch joins.
#[must_use]
pub fn room_near(t: Tile) -> RoomId {
    deck::room_at(t)
        .or_else(|| deck::door_at(t).map(|d| DOORS[d].joins.0))
        .unwrap_or(COMMAND)
}
