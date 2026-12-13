//! The ground: one hand-made hexagon of an overgrown tram line at night.
//!
//! Nothing about the land is rolled. The map is drawn below as text, a
//! hexagon of rows with each cell written as a terrain character and a
//! height digit, so it can be read and edited like a picture:
//!
//! | Char | Cell |
//! | --- | --- |
//! | `.` | grass (briar can grow here) |
//! | `,` | paving (nothing grows) |
//! | `~` | water |
//! | `#` | a standing stone: blocks feet and sight |
//! | `=` | rail, on paving |
//! | `+` | rail junction with a switch |
//! | `L` | a lantern, dark |
//! | `C` | a crate of salvage |
//! | `B` | briar |
//! | `b` | briar grown over a crate |
//! | `O` | the night bell: ringing it wakes everyone asleep |
//! | `T` | the beacon: a lantern nothing can dim |
//! | `D` | the depot platform: the crew's home |
//! | `K` | the scrappers' camp |
//! | `_` | nothing: the edge of the world |
//!
//! The crew starts in the south-west and the rails pull it east, so the far
//! west holds the two things worth going out of the way for: the bell and
//! the beacon, one of each.

use wnrpg_core::fov::Terrain;
use wnrpg_core::grid::Hexagon;
use wnrpg_core::{Dir, Hex};

/// Rings around the centre.
pub const RADIUS: i32 = 7;

/// The map. Row `r` runs from `r = -7` (north, top) to `r = 7`.
pub const MAP: &str = "
              #3  .3  .3  .3  .3  .2  _2  _2
            .3  .3  .3  .3  C3  B3  .2  #2  _2
          .2  #2  .2  L2  .2  B2  b2  B2  .2  .2
        .1  .1  .1  =1  =1  =1  =1  =1  .1  C1  .1
      .1  #1  .1  =1  .1  B1  .1  .1  =1  L1  .1  .1
    .1  .1  .1  =1  C1  .1  B1  B1  .1  =1  .1  .1  .1
  T2  .1  .1  =1  ~0  .1  .2  .2  #2  .1  =1  .1  K1  ,1
_1  .1  .1  =1  .1  ~0  ~0  .1  .2  .1  .1  +1  =1  =1  _1
  .1  L1  .1  =1  ~0  ~0  .1  L1  .1  .1  =1  .1  K1  .1
    .1  C1  .1  =1  .1  .1  .1  .1  .1  =1  .1  B1  #1
      .1  .1  #1  =1  .1  .1  .1  .1  =1  .1  B1  .1
        O1  C1  .1  +1  =1  =1  =1  =1  .1  L1  b1
          .1  .1  =1  .1  .1  L1  .1  .0  B0  B0
            .1  =1  D1  .1  .1  .1  C1  .0  .0
              _1  ,1  .1  ,1  .1  .1  .1  _0
";

/// Each junction: where it is, and the arm a tram must come in on to be
/// switched. Coming in on either other arm, it always leaves by this one.
pub const JUNCTIONS: [(Hex, Dir); 2] = [
    // South-west: down the west side, on round the ring or off to the depot.
    (Hex::new(-4, 4), Dir::NW),
    // East: up the south-east side, on round the ring or off to the camp.
    (Hex::new(4, 0), Dir::SW),
];

/// What a cell's floor is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Grass,
    Paving,
    Water,
    Void,
}

/// The most a lantern holds.
pub const LANTERN_FULL: u8 = 3;

/// What stands in a cell, besides tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {
    None,
    Stone,
    /// A lantern on a post; dark at zero fuel.
    Lantern {
        fuel: u8,
    },
    Crate,
    Briar {
        crate_inside: bool,
    },
    Depot,
    Camp,
    /// The night bell.
    Bell,
    /// The beacon on its tower: a lantern that, once lit, stays lit.
    Beacon {
        lit: bool,
    },
}

/// Where a line ends, and so who gets what the tram is carrying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Depot,
    Camp,
}

/// How far a lit lantern lights the ground for the crew.
pub const LANTERN_SIGHT: i32 = 2;
/// How far the beacon does.
pub const BEACON_SIGHT: i32 = 5;

/// A rail junction's switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switch {
    /// The arm that is switched from.
    pub stem: Dir,
    /// The two arms it can send a tram down; `state` picks one.
    pub branches: [Dir; 2],
    pub state: u8,
}

impl Switch {
    /// The branch it is set to.
    #[must_use]
    pub const fn branch(self) -> Dir {
        self.branches[(self.state & 1) as usize]
    }
}

/// One cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ground: Ground,
    pub height: u8,
    pub feature: Feature,
    pub rail: bool,
    pub switch: Option<Switch>,
    /// Burning now.
    pub fire: bool,
    /// Burnt: nothing grows here again.
    pub scorched: bool,
}

impl Cell {
    /// Nothing at all: off the edge, or not yet seen.
    pub const VOID: Self = Self {
        ground: Ground::Void,
        height: 0,
        feature: Feature::None,
        rail: false,
        switch: None,
        fire: false,
        scorched: false,
    };

    /// Whether something on foot could stand here if it were empty.
    #[must_use]
    pub const fn walkable(&self) -> bool {
        matches!(self.ground, Ground::Grass | Ground::Paving)
            && matches!(self.feature, Feature::None | Feature::Depot | Feature::Camp)
    }

    /// Whether a moth could hover here.
    #[must_use]
    pub const fn flyable(&self) -> bool {
        !matches!(self.ground, Ground::Void)
            && !matches!(
                self.feature,
                Feature::Stone | Feature::Lantern { .. } | Feature::Beacon { .. } | Feature::Bell
            )
    }

    /// A lit lantern's fuel, or 0.
    #[must_use]
    pub const fn light(&self) -> u8 {
        match self.feature {
            Feature::Lantern { fuel } => fuel,
            Feature::Beacon { lit: true } => LANTERN_FULL,
            _ => 0,
        }
    }

    /// How far it lights the ground for the crew, or 0.
    #[must_use]
    pub const fn light_reach(&self) -> i32 {
        match self.feature {
            Feature::Lantern { fuel } if fuel > 0 => LANTERN_SIGHT,
            Feature::Beacon { lit: true } => BEACON_SIGHT,
            _ => 0,
        }
    }

    #[must_use]
    pub const fn is_briar(&self) -> bool {
        matches!(self.feature, Feature::Briar { .. })
    }
}

/// The whole map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub cells: Hexagon<Cell>,
}

impl Board {
    /// The hand-made map, as drawn in [`MAP`].
    #[must_use]
    pub fn new() -> Self {
        let mut parsed = std::collections::BTreeMap::new();
        for (i, line) in MAP.lines().filter(|l| !l.trim().is_empty()).enumerate() {
            let r = i32::try_from(i).unwrap_or(0) - RADIUS;
            let q0 = (-RADIUS).max(-RADIUS - r);
            for (j, token) in line.split_whitespace().enumerate() {
                let q = q0 + i32::try_from(j).unwrap_or(0);
                parsed.insert(Hex::new(q, r), parse_cell(token));
            }
        }
        let mut cells = Hexagon::from_fn(RADIUS, |h| parsed.get(&h).copied().unwrap_or(Cell::VOID));
        for (at, stem) in JUNCTIONS {
            // The branch that stays on the ring comes first, so every switch
            // starts set to keep the tram going round.
            let mut arms: Vec<Dir> = Dir::ALL
                .into_iter()
                .filter(|&d| d != stem && cells.get(at.step(d)).is_some_and(|c| c.rail))
                .collect();
            arms.sort_by_key(|d| at.step(*d).distance(Hex::ORIGIN) != at.distance(Hex::ORIGIN));
            if let Some(cell) = cells.get_mut(at) {
                cell.switch = Some(Switch {
                    stem,
                    branches: [arms[0], arms.get(1).copied().unwrap_or(arms[0])],
                    state: 0,
                });
            }
        }
        Self { cells }
    }

    #[must_use]
    pub fn get(&self, h: Hex) -> Option<&Cell> {
        self.cells.get(h)
    }

    pub fn get_mut(&mut self, h: Hex) -> Option<&mut Cell> {
        self.cells.get_mut(h)
    }

    /// The cell, or an off-map void.
    #[must_use]
    pub fn at(&self, h: Hex) -> Cell {
        self.get(h).copied().unwrap_or(Cell::VOID)
    }

    /// Every cell.
    pub fn iter(&self) -> impl Iterator<Item = (Hex, &Cell)> {
        self.cells.iter()
    }

    /// Whether a walker can step from `from` to `to`, ignoring tokens:
    /// up one level at most, down any.
    #[must_use]
    pub fn can_step(&self, from: Hex, to: Hex) -> bool {
        let (a, b) = (self.at(from), self.at(to));
        b.walkable() && b.height <= a.height + 1
    }

    /// Where a tram at `at`, travelling `heading`, goes next, and which way
    /// it then faces. Follows switches, and turns back at the end of a line.
    #[must_use]
    pub fn rail_next(&self, at: Hex, heading: Dir) -> Option<(Hex, Dir)> {
        let cell = self.at(at);
        if !cell.rail {
            return None;
        }
        let came_from = heading.opposite();
        let arms: Vec<Dir> = Dir::ALL
            .into_iter()
            .filter(|&d| d != came_from && self.at(at.step(d)).rail)
            .collect();
        let pick = match cell.switch {
            // Coming in on the stem: the switch decides.
            Some(sw) if came_from == sw.stem => Some(sw.branch()),
            // Coming in on a branch: out along the stem.
            Some(sw) => Some(sw.stem),
            None => arms.first().copied(),
        };
        match pick {
            Some(d) if self.at(at.step(d)).rail => Some((at.step(d), d)),
            // The end of the line: turn round.
            _ if self.at(at.step(came_from)).rail => Some((at.step(came_from), came_from)),
            _ => None,
        }
    }

    /// Where a train standing on `cells` (front first) and travelling
    /// `heading` stands after one step, and which way it then faces.
    ///
    /// Its cars follow its front. A train cannot turn round on the spot, so
    /// at the end of a line it changes ends, as trams do: the last car
    /// becomes the front and leads the way back, all in the same step.
    /// `None` if there is nowhere to go.
    #[must_use]
    pub fn train_next(&self, cells: &[Hex], heading: Dir) -> Option<TrainStep> {
        let (to, dir) = self.rail_next(*cells.first()?, heading)?;
        let follow = |cells: &[Hex], to: Hex| -> Vec<Hex> {
            std::iter::once(to)
                .chain(cells.iter().copied().take(cells.len() - 1))
                .collect()
        };
        if cells.get(1) != Some(&to) {
            return Some(TrainStep {
                cells: follow(cells, to),
                heading: dir,
                reversed: false,
            });
        }
        let back: Vec<Hex> = cells.iter().rev().copied().collect();
        let facing = Dir::between(back[1], back[0])?;
        let (to, dir) = self.rail_next(back[0], facing)?;
        (!back.contains(&to)).then(|| TrainStep {
            cells: follow(&back, to),
            heading: dir,
            reversed: true,
        })
    }

    /// What waits at the end of the line at `h`, if a line ends there.
    #[must_use]
    pub fn stop_at(&self, h: Hex) -> Option<Stop> {
        let cell = self.at(h);
        let rails = h.neighbours().iter().filter(|n| self.at(**n).rail).count();
        if !cell.rail || cell.switch.is_some() || rails != 1 {
            return None;
        }
        h.neighbours()
            .iter()
            .find_map(|n| match self.at(*n).feature {
                Feature::Depot => Some(Stop::Depot),
                Feature::Camp => Some(Stop::Camp),
                _ => None,
            })
    }

    /// The line a switch sends a tram down when set to its branch `state`:
    /// the cells from the switch to the end, and what is there. `None` for
    /// the branch that only goes on round the ring.
    #[must_use]
    pub fn spur(&self, at: Hex, state: u8) -> Option<(Vec<Hex>, Stop)> {
        let sw = self.at(at).switch?;
        let mut heading = sw.branches[usize::from(state & 1)];
        let mut cells = vec![at.step(heading)];
        // No line is longer than the map is wide.
        for _ in 0..=2 * RADIUS {
            let here = *cells.last()?;
            if let Some(stop) = self.stop_at(here) {
                return Some((cells, stop));
            }
            if self.at(here).switch.is_some() {
                return None;
            }
            let (next, dir) = self.rail_next(here, heading)?;
            heading = dir;
            cells.push(next);
        }
        None
    }

    /// Lit lanterns, with their fuel.
    pub fn lit_lanterns(&self) -> impl Iterator<Item = (Hex, u8)> + '_ {
        self.iter()
            .filter_map(|(h, c)| (c.light() > 0).then_some((h, c.light())))
    }
}

/// One step of a train.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainStep {
    /// Where its cars stand now, front first.
    pub cells: Vec<Hex>,
    pub heading: Dir,
    /// It changed ends before it moved.
    pub reversed: bool,
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

fn parse_cell(token: &str) -> Cell {
    let mut chars = token.chars();
    let kind = chars.next().unwrap_or('_');
    let height = chars
        .next()
        .and_then(|c| c.to_digit(10))
        .and_then(|d| u8::try_from(d).ok())
        .unwrap_or(0);
    let mut cell = Cell {
        ground: Ground::Grass,
        height,
        ..Cell::VOID
    };
    match kind {
        ',' | 'D' | 'K' => cell.ground = Ground::Paving,
        '~' => cell.ground = Ground::Water,
        '_' => cell.ground = Ground::Void,
        '=' | '+' => {
            cell.ground = Ground::Paving;
            cell.rail = true;
        }
        _ => {}
    }
    cell.feature = match kind {
        '#' => Feature::Stone,
        'L' => Feature::Lantern { fuel: 0 },
        'C' => Feature::Crate,
        'B' => Feature::Briar {
            crate_inside: false,
        },
        'b' => Feature::Briar { crate_inside: true },
        'D' => Feature::Depot,
        'K' => Feature::Camp,
        'O' => Feature::Bell,
        'T' => Feature::Beacon { lit: false },
        _ => Feature::None,
    };
    cell
}

impl Terrain for Board {
    fn on_map(&self, hex: Hex) -> bool {
        !matches!(self.at(hex).ground, Ground::Void)
    }

    fn ground(&self, hex: Hex) -> f32 {
        f32::from(self.at(hex).height)
    }

    fn blocking(&self, hex: Hex) -> f32 {
        let c = self.at(hex);
        f32::from(c.height)
            + match c.feature {
                Feature::Stone => 2.0,
                Feature::Briar { .. } => 1.0,
                _ => 0.0,
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_is_a_whole_hexagon() {
        let rows: Vec<&str> = MAP.lines().filter(|l| !l.trim().is_empty()).collect();
        assert_eq!(rows.len(), 15);
        for (i, row) in rows.iter().enumerate() {
            let r = i as i32 - RADIUS;
            assert_eq!(
                row.split_whitespace().count() as i32,
                15 - r.abs(),
                "row {r}"
            );
        }
    }

    #[test]
    fn every_rail_has_two_neighbours_but_junctions_and_ends() {
        let board = Board::new();
        let mut ends = 0;
        for (h, c) in board.iter().filter(|(_, c)| c.rail) {
            let n = h.neighbours().iter().filter(|&&n| board.at(n).rail).count();
            match (c.switch.is_some(), n) {
                (true, 3) | (false, 2) => {}
                (false, 1) => ends += 1,
                other => panic!("rail at {h:?} has {other:?}"),
            }
        }
        assert_eq!(ends, 2);
    }

    #[test]
    fn a_tram_goes_round_the_ring_and_back_from_a_spur() {
        let mut board = Board::new();
        let start = (Hex::new(-4, 1), Dir::SE);
        let mut at = start;
        let mut seen = Vec::new();
        for _ in 0..24 {
            at = board.rail_next(at.0, at.1).expect("rails go on");
            seen.push(at.0);
        }
        assert_eq!(at.0, start.0, "24 steps is once round the ring");
        assert!(seen.iter().all(|h| h.distance(Hex::ORIGIN) == 4));

        // Switch the south-west junction to the depot spur.
        board
            .get_mut(JUNCTIONS[0].0)
            .unwrap()
            .switch
            .as_mut()
            .unwrap()
            .state = 1;
        let mut at = start;
        let mut path = Vec::new();
        for _ in 0..8 {
            at = board.rail_next(at.0, at.1).unwrap();
            path.push(at.0);
        }
        assert!(path.contains(&Hex::new(-6, 6)), "reaches the end: {path:?}");
        assert_eq!(
            path[path.len() - 1].distance(Hex::ORIGIN),
            4,
            "and comes back"
        );
    }

    #[test]
    fn a_train_keeps_its_cars_together_and_changes_ends_at_a_buffer() {
        let mut board = Board::new();
        let mut cells = vec![Hex::new(-4, 1), Hex::new(-4, 0)];
        let mut heading = Dir::SE;
        // Once round the ring: the car is always where the front just was.
        for _ in 0..24 {
            let next = board.train_next(&cells, heading).unwrap();
            assert!(!next.reversed);
            assert_eq!(next.cells[1], cells[0]);
            (cells, heading) = (next.cells, next.heading);
        }
        assert_eq!(cells, vec![Hex::new(-4, 1), Hex::new(-4, 0)]);

        let junction = JUNCTIONS[0].0;
        assert_eq!(
            board.spur(junction, 0),
            None,
            "the ring has no end to run to"
        );
        let (line, stop) = board.spur(junction, 1).unwrap();
        assert_eq!(stop, Stop::Depot);
        assert_eq!(board.spur(JUNCTIONS[1].0, 1).unwrap().1, Stop::Camp);
        board
            .get_mut(junction)
            .unwrap()
            .switch
            .as_mut()
            .unwrap()
            .state = 1;
        for _ in 0..3 + line.len() {
            let next = board.train_next(&cells, heading).unwrap();
            (cells, heading) = (next.cells, next.heading);
        }
        assert_eq!(Some(&cells[0]), line.last());
        let next = board.train_next(&cells, heading).unwrap();
        assert!(next.reversed);
        assert_eq!(
            next.cells,
            vec![junction, line[0]],
            "the last car led the way out"
        );
        assert!(
            board
                .train_next(&next.cells, next.heading)
                .is_some_and(|s| !s.reversed && s.cells[1] == junction)
        );
    }
}
