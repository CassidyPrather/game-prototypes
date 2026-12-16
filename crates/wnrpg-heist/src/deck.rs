//! The ship: two decks of square tiles, and who can get where.
//!
//! The rooms, hatches, ladders and computers are `docs/submarine/deck.json`,
//! and a test holds them to it. What stands in each room is measured from
//! the ship's mesh (`assets/submarine/ship.bin`), so that cover is where a
//! player sees something to hide behind.
//!
//! One thing differs from the plan. It puts the engine room's stairs at
//! (0, 4) and (1, 4), where the mesh has the reactor; the steps themselves
//! climb along row 6. These rules use the steps you can see.

use std::collections::{BTreeSet, VecDeque};

use wnrpg_core::Hex;

/// Tiles from stern to bow.
pub const W: i8 = 21;
/// Tiles from port to starboard.
pub const H: i8 = 9;
/// Every tile of both decks, for arrays indexed by [`Tile::index`].
pub const TILES: usize = 2 * W as usize * H as usize;

/// Index into [`ROOMS`].
pub type RoomId = usize;
/// Index into [`DOORS`].
pub type DoorId = usize;

/// One square of one deck. `x` runs to the bow and `y` from port to
/// starboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile {
    /// 0 is the top deck, 1 the bottom.
    pub deck: u8,
    pub x: i8,
    pub y: i8,
}

/// Shorthand for a top-deck tile.
#[must_use]
pub const fn top(x: i8, y: i8) -> Tile {
    Tile { deck: 0, x, y }
}

/// Shorthand for a bottom-deck tile.
#[must_use]
pub const fn bottom(x: i8, y: i8) -> Tile {
    Tile { deck: 1, x, y }
}

impl Tile {
    /// Where this tile sits in an array of [`TILES`], if it is on the ship.
    #[must_use]
    pub const fn index(self) -> Option<usize> {
        if self.deck < 2 && self.x >= 0 && self.x < W && self.y >= 0 && self.y < H {
            let row = self.deck as usize * H as usize + self.y as usize;
            Some(row * W as usize + self.x as usize)
        } else {
            None
        }
    }

    /// The tile at an index.
    #[must_use]
    pub const fn from_index(i: usize) -> Self {
        let (w, h) = (W as usize, H as usize);
        Self {
            deck: (i / (w * h)) as u8,
            x: (i % w) as i8,
            y: (i / w % h) as i8,
        }
    }

    /// The four tiles beside it.
    #[must_use]
    pub const fn beside(self) -> [Self; 4] {
        let Self { deck, x, y } = self;
        [
            Self { deck, x: x + 1, y },
            Self { deck, x: x - 1, y },
            Self { deck, x, y: y + 1 },
            Self { deck, x, y: y - 1 },
        ]
    }

    /// Steps apart on one deck, ignoring walls; far apart on different ones.
    #[must_use]
    pub const fn apart(self, other: Self) -> u32 {
        if self.deck == other.deck {
            self.x.abs_diff(other.x) as u32 + self.y.abs_diff(other.y) as u32
        } else {
            99
        }
    }

    /// Touching, corners included.
    #[must_use]
    pub const fn touches(self, other: Self) -> bool {
        self.deck == other.deck && self.x.abs_diff(other.x) <= 1 && self.y.abs_diff(other.y) <= 1
    }

    /// The tile as `wnrpg-core`'s movement rules know it. They compare
    /// cells and never measure them, so any one-to-one mapping will do.
    #[must_use]
    pub const fn cell(self) -> Hex {
        Hex::new(self.x as i32 + self.deck as i32 * 64, self.y as i32)
    }
}

/// A room's plan.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    /// Its name in the deck plan and the ship's mesh.
    pub key: &'static str,
    pub name: &'static str,
    pub deck: u8,
    pub x: i8,
    pub y: i8,
    pub w: i8,
    pub h: i8,
    /// Where you stand to work on this room's leak.
    pub leak: Tile,
}

impl Room {
    #[must_use]
    pub const fn holds(&self, t: Tile) -> bool {
        t.deck == self.deck
            && t.x >= self.x
            && t.x < self.x + self.w
            && t.y >= self.y
            && t.y < self.y + self.h
    }

    /// A tile near the middle.
    #[must_use]
    pub const fn middle(&self) -> Tile {
        Tile {
            deck: self.deck,
            x: self.x + self.w / 2,
            y: self.y + self.h / 2,
        }
    }
}

const fn room(
    key: &'static str,
    name: &'static str,
    deck: u8,
    (x, y): (i8, i8),
    (w, h): (i8, i8),
    (lx, ly): (i8, i8),
) -> Room {
    Room {
        key,
        name,
        deck,
        x,
        y,
        w,
        h,
        leak: Tile { deck, x: lx, y: ly },
    }
}

pub const ENGINE_TOP: RoomId = 0;
pub const COMMAND: RoomId = 1;
pub const MESS: RoomId = 2;
pub const DORMS: RoomId = 3;
pub const COMMS: RoomId = 4;
pub const WEAPONS: RoomId = 5;
pub const ENGINE_LOW: RoomId = 6;
pub const LIFE: RoomId = 7;
pub const BRIG: RoomId = 8;
pub const BALLAST_PORT: RoomId = 9;
pub const BALLAST_STAR: RoomId = 10;
pub const CARGO: RoomId = 11;

/// Every room, in the order the deck plan and the mesh number them.
pub const ROOMS: [Room; 12] = [
    room("engineU", "Engine", 0, (0, 2), (4, 5), (0, 3)),
    room("command", "Command", 0, (5, 0), (6, 4), (6, 0)),
    room("mess", "Mess hall", 0, (5, 5), (6, 4), (8, 8)),
    room("dorms", "Dorms", 0, (12, 0), (4, 4), (15, 0)),
    room("comms", "Comms", 0, (12, 5), (4, 4), (13, 8)),
    room("weapons", "Weapons", 0, (17, 2), (4, 5), (20, 4)),
    room("engineL", "Lower engine", 1, (0, 2), (4, 5), (0, 3)),
    room("life", "Life support", 1, (5, 0), (6, 4), (10, 0)),
    room("brig", "Brig", 1, (5, 5), (6, 4), (8, 8)),
    room("ballastP", "Port ballast", 1, (12, 0), (4, 4), (15, 1)),
    room("ballastS", "Ballast", 1, (12, 5), (4, 4), (14, 8)),
    room("cargo", "Cargo", 1, (17, 2), (4, 5), (20, 4)),
];

/// A hatch: the tile it fills and the two rooms it joins.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub at: Tile,
    pub joins: (RoomId, RoomId),
}

const fn door(at: Tile, a: RoomId, b: RoomId) -> Door {
    Door { at, joins: (a, b) }
}

/// Every hatch, in the deck plan's order.
pub const DOORS: [Door; 14] = [
    door(top(4, 3), ENGINE_TOP, COMMAND),
    door(top(4, 5), ENGINE_TOP, MESS),
    door(top(8, 4), COMMAND, MESS),
    door(top(11, 1), COMMAND, DORMS),
    door(top(11, 6), MESS, COMMS),
    door(top(16, 3), DORMS, WEAPONS),
    door(top(16, 5), COMMS, WEAPONS),
    door(bottom(4, 3), ENGINE_LOW, LIFE),
    door(bottom(4, 5), ENGINE_LOW, BRIG),
    door(bottom(7, 4), LIFE, BRIG),
    door(bottom(11, 2), LIFE, BALLAST_PORT),
    door(bottom(11, 6), BRIG, BALLAST_STAR),
    door(bottom(16, 3), BALLAST_PORT, CARGO),
    door(bottom(16, 5), BALLAST_STAR, CARGO),
];

impl Door {
    /// The room on the other side from `room`.
    #[must_use]
    pub const fn beyond(&self, room: RoomId) -> RoomId {
        if self.joins.0 == room {
            self.joins.1
        } else {
            self.joins.0
        }
    }

    #[must_use]
    pub const fn touches(&self, room: RoomId) -> bool {
        self.joins.0 == room || self.joins.1 == room
    }
}

/// Ways between the decks, top end first.
pub const CLIMBS: [(Tile, Tile); 3] = [
    (top(9, 8), bottom(9, 8)),
    (top(19, 4), bottom(19, 4)),
    (top(3, 6), bottom(0, 6)),
];

/// What stands on a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// Bulkhead, or outside.
    Wall,
    /// Full-height: nobody walks or sees through it.
    Tall,
    /// Waist-high: cover. Nobody walks through it, everybody shoots over.
    Low,
    /// Benches and tight corners: walkable, and slow.
    Rough,
    Free,
    /// A hatch's own tile.
    Door,
    /// A ladder. On the top deck it is a hole, so nobody stops there.
    Ladder,
}

/// What stands where, measured from the mesh. `.` free, `r` rough, `c` low,
/// `#` tall, `D` hatch, `L` ladder, anything else bulkhead.
const PLAN: [[&str; 9]; 2] = [
    [
        "     ..#.#. ###.     ",
        "     .cc...D....     ",
        ".... .cc... .... ....",
        ".rr.D...... ...rD.ccc",
        " ##.    D        ..L.",
        ".rr.D.c.... ###.D.ccc",
        ".... .rr...D.... ....",
        "     .cc... ...#     ",
        "     .rr.L. ....     ",
    ],
    [
        "     #####. ####     ",
        "     ...... ....     ",
        ".... ......D.... ..##",
        ".rr.Drr..cr ....D....",
        ".##.   D         ..L.",
        ".rr.D...... ###.D....",
        ".#.. ......D.... c..c",
        "     cc.... ....     ",
        "     cc..L. ....     ",
    ],
];

/// What stands on a tile.
#[must_use]
pub fn ground(t: Tile) -> Ground {
    if t.index().is_none() {
        return Ground::Wall;
    }
    match PLAN[usize::from(t.deck)][t.y as usize].as_bytes()[t.x as usize] {
        b'.' => Ground::Free,
        b'r' => Ground::Rough,
        b'c' => Ground::Low,
        b'#' => Ground::Tall,
        b'D' => Ground::Door,
        b'L' => Ground::Ladder,
        _ => Ground::Wall,
    }
}

/// Whether anybody can stand or pass here, hatches aside.
#[must_use]
pub fn walkable(t: Tile) -> bool {
    matches!(
        ground(t),
        Ground::Free | Ground::Rough | Ground::Door | Ground::Ladder
    )
}

/// Whether a walk may end here.
#[must_use]
pub fn can_stop(t: Tile) -> bool {
    walkable(t) && !(t.deck == 0 && ground(t) == Ground::Ladder)
}

/// The room a tile belongs to. A hatch belongs to neither of its two.
#[must_use]
pub fn room_at(t: Tile) -> Option<RoomId> {
    ROOMS.iter().position(|r| r.holds(t))
}

/// The hatch on a tile.
#[must_use]
pub fn door_at(t: Tile) -> Option<DoorId> {
    DOORS.iter().position(|d| d.at == t)
}

/// The hatches of a room.
pub fn doors_of(room: RoomId) -> impl Iterator<Item = DoorId> {
    (0..DOORS.len()).filter(move |&d| DOORS[d].touches(room))
}

/// The room below this one's ladder or stairs, if it has any.
#[must_use]
pub fn below(room: RoomId) -> Option<RoomId> {
    CLIMBS
        .iter()
        .find(|(t, _)| room_at(*t) == Some(room))
        .and_then(|(_, b)| room_at(*b))
}

/// Everywhere one step leads, and whether the step is a climb.
pub fn steps(t: Tile) -> impl Iterator<Item = (Tile, bool)> {
    let flat = t.beside().into_iter().filter(|n| walkable(*n));
    let climbs = CLIMBS.iter().filter_map(move |&(a, b)| {
        if t == a {
            Some(b)
        } else if t == b {
            Some(a)
        } else {
            None
        }
    });
    flat.map(|n| (n, false)).chain(climbs.map(|n| (n, true)))
}

/// The tiles a straight line crosses, ends excluded.
#[must_use]
pub fn line(a: Tile, b: Tile) -> Vec<Tile> {
    if a.deck != b.deck {
        return Vec::new();
    }
    let (dx, dy) = (f32::from(b.x - a.x), f32::from(b.y - a.y));
    // Fine enough that no tile a line really crosses is stepped over, and
    // a brush with a corner does not count.
    let n = (dx.abs().max(dy.abs()) * 8.0) as i32;
    let mut out: Vec<Tile> = Vec::new();
    for i in 1..n {
        let t = i as f32 / n as f32;
        let (x, y) = (dx.mul_add(t, f32::from(a.x)), dy.mul_add(t, f32::from(a.y)));
        if (x - x.round()).abs() > 0.44 || (y - y.round()).abs() > 0.44 {
            continue;
        }
        let at = Tile {
            deck: a.deck,
            x: x.round() as i8,
            y: y.round() as i8,
        };
        if at != a && at != b && out.last() != Some(&at) {
            out.push(at);
        }
    }
    out
}

/// The cheapest way from one tile to others.
///
/// `cost(tile, climb)` is what entering a tile costs, or `None` for one that
/// cannot be entered.
#[derive(Clone, Debug)]
pub struct Reach {
    from: Tile,
    cost: Vec<u16>,
    came: Vec<u16>,
}

const FAR: u16 = u16::MAX;

impl Reach {
    /// Explore everywhere from `from`.
    #[must_use]
    pub fn from(from: Tile, cost: impl Fn(Tile, bool) -> Option<u16>) -> Self {
        let mut r = Self {
            from,
            cost: vec![FAR; TILES],
            came: vec![FAR; TILES],
        };
        let Some(start) = from.index() else { return r };
        r.cost[start] = 0;
        // Costs are tiny whole numbers, so a queue that re-examines a tile
        // whenever it gets cheaper is simpler than a heap and as quick.
        let mut queue = VecDeque::from([from]);
        while let Some(t) = queue.pop_front() {
            let Some(i) = t.index() else { continue };
            for (n, climb) in steps(t) {
                let (Some(j), Some(c)) = (n.index(), cost(n, climb)) else {
                    continue;
                };
                let total = r.cost[i].saturating_add(c);
                if total < r.cost[j] {
                    r.cost[j] = total;
                    r.came[j] = i as u16;
                    queue.push_back(n);
                }
            }
        }
        r
    }

    /// What it costs to get there, or `None` if there is no way.
    #[must_use]
    pub fn cost(&self, t: Tile) -> Option<u16> {
        t.index().map(|i| self.cost[i]).filter(|&c| c != FAR)
    }

    /// The tiles walked through to get there, the last one included.
    #[must_use]
    pub fn path(&self, to: Tile) -> Vec<Tile> {
        let mut out = Vec::new();
        if self.cost(to).is_none() {
            return out;
        }
        let mut at = to;
        while at != self.from {
            out.push(at);
            let Some(i) = at.index() else { break };
            at = Tile::from_index(usize::from(self.came[i]));
        }
        out.reverse();
        out
    }

    /// Every tile that can be got to, nearest first.
    #[must_use]
    pub fn all(&self) -> Vec<(Tile, u16)> {
        let mut out: Vec<(Tile, u16)> = (0..TILES)
            .filter(|&i| self.cost[i] != FAR)
            .map(|i| (Tile::from_index(i), self.cost[i]))
            .collect();
        out.sort_by_key(|&(t, c)| (c, t));
        out
    }
}

/// Every tile somebody could ever stand on.
#[must_use]
pub fn standable() -> BTreeSet<Tile> {
    (0..TILES)
        .map(Tile::from_index)
        .filter(|t| can_stop(*t))
        .collect()
}

#[cfg(test)]
mod tests {
    use json_lite::Json;

    use super::*;

    #[test]
    fn the_rooms_and_hatches_are_the_deck_plans() {
        let plan = Json::parse(include_str!("../../../docs/submarine/deck.json")).expect("parses");
        let deck = |j: &Json| u8::from(j.get("deck").text() == "B");
        let tile = |j: &Json| Tile {
            deck: deck(j),
            x: j.get("x").number() as i8,
            y: j.get("y").number() as i8,
        };
        assert_eq!(plan.get("rooms").list().len(), ROOMS.len());
        for (j, r) in plan.get("rooms").list().iter().zip(&ROOMS) {
            assert_eq!(j.get("id").text(), r.key);
            assert_eq!(
                (deck(j), tile(j).x, tile(j).y),
                (r.deck, r.x, r.y),
                "{}",
                r.key
            );
            let size = (j.get("w").number() as i8, j.get("h").number() as i8);
            assert_eq!(size, (r.w, r.h), "{}", r.key);
        }
        for (j, d) in plan.get("doors").list().iter().zip(&DOORS) {
            assert_eq!(tile(j), d.at);
            let joins = j.get("joins");
            assert_eq!(joins.at(0).text(), ROOMS[d.joins.0].key);
            assert_eq!(joins.at(1).text(), ROOMS[d.joins.1].key);
            assert_eq!(ground(d.at), Ground::Door);
        }
        for (j, climb) in plan.get("ladders").list().iter().zip(&CLIMBS) {
            let (x, y) = (j.at(0).number() as i8, j.at(1).number() as i8);
            assert_eq!(*climb, (top(x, y), bottom(x, y)));
        }
    }

    #[test]
    fn the_furniture_fits_the_rooms() {
        for (deck, rows) in PLAN.iter().enumerate() {
            for (y, row) in rows.iter().enumerate() {
                assert_eq!(row.len(), W as usize, "deck {deck} row {y}");
            }
        }
        for i in 0..TILES {
            let t = Tile::from_index(i);
            assert_eq!(t.index(), Some(i));
            // The one hole in a floor is where the reactor comes through.
            let hole = t == top(0, 4);
            let inside = room_at(t).is_some() || door_at(t).is_some();
            assert_eq!(ground(t) != Ground::Wall, inside && !hole, "{t:?}");
        }
    }

    #[test]
    fn you_can_walk_everywhere_there_is_to_stand() {
        let all = Reach::from(top(8, 6), |t, _| walkable(t).then_some(1));
        for t in standable() {
            assert!(all.cost(t).is_some(), "{t:?} is cut off");
        }
        for r in &ROOMS {
            assert!(can_stop(r.leak), "{}'s leak is out of reach", r.name);
            assert!(r.holds(r.leak), "{}", r.name);
        }
    }

    #[test]
    fn a_path_is_as_long_as_it_costs() {
        let r = Reach::from(top(8, 6), |t, climb| {
            walkable(t).then_some(if climb { 2 } else { 1 })
        });
        let path = r.path(bottom(9, 7));
        assert_eq!(path.last(), Some(&bottom(9, 7)));
        assert!(path.contains(&top(9, 8)) && path.contains(&bottom(9, 8)));
        assert_eq!(r.cost(bottom(9, 7)), Some(path.len() as u16 + 1));
        assert_eq!(r.path(top(8, 6)), []);
    }

    #[test]
    fn a_line_crosses_what_lies_between() {
        assert_eq!(
            line(top(5, 0), top(8, 0)),
            vec![top(6, 0), top(7, 0)],
            "ends are left out"
        );
        assert_eq!(line(top(5, 0), bottom(5, 2)), []);
        let there = line(top(9, 6), top(13, 7));
        let mut back = line(top(13, 7), top(9, 6));
        back.reverse();
        assert_eq!(there, back, "sight runs both ways");
    }
}
