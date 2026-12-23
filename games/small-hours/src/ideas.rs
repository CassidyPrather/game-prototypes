//! What a night asks the player to realise, proven.
//!
//! [`super::solve`] says whether a night can be kept. This says what it takes:
//! it counts every way of keeping one, then counts again with an [`Idea`]
//! forbidden. When none are left, nobody keeps that night without the idea,
//! however lucky or careful they are. [`super::nights`]' tests hold each
//! night to its own, and `examples/small_hours_forge.rs` finds new ones.

// Cells, keepers and shades are counted in tens and packed into bytes.
#![allow(clippy::cast_sign_loss, clippy::cast_possible_wrap)]

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use fastrand::Rng;

use super::night::{Cell, Ground, Level, Step};

/// Fast and good enough for keys that are already mixed-up bits.
#[derive(Default)]
pub struct Mix(u64);
impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(u64::from(b));
        }
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(23) ^ n).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 ^= self.0 >> 29;
    }
    fn write_u128(&mut self, n: u128) {
        #[allow(clippy::cast_possible_truncation)]
        self.write_u64(n as u64);
        self.write_u64((n >> 64) as u64);
    }
}
pub type Map<K, V> = HashMap<K, V, BuildHasherDefault<Mix>>;

pub const GONE: u8 = 63;
pub const MAXK: usize = 4;
pub const MAXS: usize = 8;
/// Dawn or bust: more states than this and a night is too big to bother with.
const TOO_MANY: usize = 6_000_000;

/// A night boiled down to tables. It must agree with `World::advance`, and
/// `agrees` checks that it does.
#[derive(Clone)]
pub struct Board {
    pub width: usize,
    pub cells: usize,
    pub hearth: u8,
    /// Where each step leads from each cell; the cell itself if blocked.
    pub go: Vec<[u8; 5]>,
    pub tree: u64,
    pub beds: [u8; MAXK],
    pub shades: Vec<u8>,
    pub hours: u8,
    pub embers: u8,
    dist: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct State {
    pub hour: u8,
    pub embers: u8,
    pub keepers: [u8; MAXK],
    pub lit: u8,
    pub shades: [u8; MAXS],
}

impl State {
    #[must_use]
    pub fn key(&self) -> u128 {
        let mut key =
            u128::from(self.hour) | u128::from(self.embers) << 4 | u128::from(self.lit) << 6;
        let mut at = 10;
        for &p in self.keepers.iter().chain(&self.shades) {
            key |= u128::from(p) << at;
            at += 6;
        }
        key
    }
}

impl Board {
    #[must_use]
    pub fn new(rows: &[&str], hours: u8, embers: u8) -> Self {
        let ground = Ground::parse(rows);
        let width = ground.width as usize;
        let cells = width * ground.height as usize;
        assert!(cells <= 63);
        let index = |c: Cell| (c.y as usize * width + c.x as usize) as u8;
        let cell = |i: usize| Cell::new((i % width) as i8, (i / width) as i8);
        let go = (0..cells)
            .map(|i| {
                Step::ALL.map(|step| {
                    let to = cell(i).stepped(step);
                    if ground.open(to) { index(to) } else { i as u8 }
                })
            })
            .collect();
        let mut dist = vec![0; 64 * 64];
        for a in 0..cells {
            for b in 0..cells {
                dist[a * 64 + b] = cell(a).distance(cell(b));
            }
        }
        let mut beds = [0; MAXK];
        for (bed, &at) in beds.iter_mut().zip(&ground.beds) {
            *bed = index(at);
        }
        Self {
            width,
            cells,
            hearth: index(ground.hearth),
            go,
            tree: (0..cells)
                .filter(|&i| ground.tree(cell(i)))
                .map(|i| 1 << i)
                .sum(),
            beds,
            shades: ground.shades.iter().map(|&s| index(s)).collect(),
            hours,
            embers,
            dist,
        }
    }

    #[must_use]
    pub fn of(level: &Level) -> Self {
        Self::new(level.rows, level.hours, level.embers)
    }

    #[must_use]
    pub fn dusk(&self, n: usize) -> State {
        let mut shades = [GONE; MAXS];
        shades[..self.shades.len()].copy_from_slice(&self.shades);
        let mut keepers = [GONE; MAXK];
        keepers[..n].copy_from_slice(&self.beds[..n]);
        State {
            hour: 0,
            embers: self.embers,
            keepers,
            lit: (1 << n) - 1,
            shades,
        }
    }

    fn d(&self, a: u8, b: u8) -> u8 {
        self.dist[a as usize * 64 + b as usize]
    }

    /// Which light: 0 the hearth, `i + 1` keeper `i`, and where it is.
    #[must_use]
    pub fn nearest(&self, s: &State, from: u8, n: usize) -> (u8, u8) {
        let mut best = (0, self.hearth);
        let mut near = self.d(from, self.hearth);
        for i in 0..n {
            if s.lit >> i & 1 == 1 && self.d(from, s.keepers[i]) <= near {
                near = self.d(from, s.keepers[i]);
                best = (i as u8 + 1, s.keepers[i]);
            }
        }
        best
    }

    #[must_use]
    pub fn creep(&self, s: &State, from: u8, toward: u8) -> Option<u8> {
        let w = self.width as i32;
        let (fx, fy) = (i32::from(from) % w, i32::from(from) / w);
        let (tx, ty) = (i32::from(toward) % w, i32::from(toward) / w);
        let (dx, dy) = (tx - fx, ty - fy);
        let x = (dx, i32::from(from) + dx.signum());
        let y = (dy, i32::from(from) + dy.signum() * w);
        let order = if dx.abs() >= dy.abs() { [x, y] } else { [y, x] };
        order
            .into_iter()
            .filter(|&(delta, _)| delta != 0)
            .map(|(_, to)| to as u8)
            .find(|&to| self.tree >> to & 1 == 0 && !s.shades.contains(&to))
    }

    /// One hour. Also reports each shade's light, as `nearest` numbers them.
    #[must_use]
    pub fn advance(&self, s: &State, steps: &[usize]) -> (State, [u8; MAXS]) {
        let n = steps.len();
        let mut next = *s;
        for (i, &step) in steps.iter().enumerate() {
            next.keepers[i] = self.go[s.keepers[i] as usize][step];
            if step != 0 && next.keepers[i] != s.keepers[i] && s.shades.contains(&next.keepers[i]) {
                next.lit &= !(1 << i);
            }
        }
        let mut after = [255; MAXS];
        let mut order = [(0_u8, 0_usize, 0_u8); MAXS];
        let mut count = 0;
        for (i, &from) in s.shades.iter().enumerate() {
            if from != GONE {
                let (who, toward) = self.nearest(&next, from, n);
                after[i] = who;
                order[count] = (self.d(from, toward), i, toward);
                count += 1;
            }
        }
        order[..count].sort_unstable();
        for &(_, i, toward) in &order[..count] {
            let Some(to) = self.creep(&next, next.shades[i], toward) else {
                continue;
            };
            if to == self.hearth {
                next.shades[i] = GONE;
                next.embers = next.embers.saturating_sub(1);
            } else {
                next.shades[i] = to;
                for k in 0..n {
                    if next.keepers[k] == to {
                        next.lit &= !(1 << k);
                    }
                }
            }
        }
        next.hour += 1;
        (next, after)
    }

    #[must_use]
    pub fn stuck(&self, s: &State, i: usize, n: usize) -> bool {
        let from = s.shades[i];
        from != GONE && self.creep(s, from, self.nearest(s, from, n).1).is_none()
    }
}

/// Something a player might never think of. Forbid it and see what is left.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Idea {
    /// Nothing is forbidden.
    Free,
    /// Every lantern stays lit.
    Gently,
    /// No keeper ever goes straight back where it came from.
    NoDance,
    /// No shade led by one keeper is ever led by another.
    NoHandover,
    /// The first keeper, alone in the first telling, keeps its lantern.
    NoRescue,
    /// ...or, if it loses it, stands still from then on.
    NoGhostWalk,
    /// The first keeper stands still all night.
    FirstIdle,
    /// No keeper ever has three shades after it at once.
    NoCrowd,
    /// Only ways in which a shade that was stuck at dusk moves are left.
    Wake,
}

pub const IDEAS: [Idea; 9] = [
    Idea::Free,
    Idea::Gently,
    Idea::NoDance,
    Idea::NoHandover,
    Idea::NoRescue,
    Idea::NoGhostWalk,
    Idea::FirstIdle,
    Idea::NoCrowd,
    Idea::Wake,
];

/// Counts ways, remembering every moment it has been to.
pub struct Count<'a> {
    board: &'a Board,
    n: usize,
    idea: Idea,
    pub seen: Map<(u128, u128), f64>,
    /// Stop at the first way found.
    pub any: bool,
    pub gave_up: bool,
    /// The shades that are stuck at dusk.
    pub asleep: Vec<usize>,
}

/// What a moment has to remember beyond the board, for an idea to be checked.
#[derive(Clone, Copy)]
struct Past {
    /// Each keeper's last step.
    last: [u8; MAXK],
    /// The keeper each shade was first led by.
    owner: [u8; MAXS],
    /// The first keeper's night on its own.
    solo: Option<State>,
}

impl Past {
    #[must_use]
    pub fn key(&self) -> u128 {
        let mut key = 0_u128;
        for &l in &self.last {
            key = key << 3 | u128::from(l);
        }
        for &o in &self.owner {
            key = key << 3 | u128::from(o);
        }
        self.solo.map_or(key, |s| s.key())
    }
}

impl<'a> Count<'a> {
    #[must_use]
    pub fn new(board: &'a Board, n: usize, idea: Idea) -> Self {
        Self {
            board,
            n,
            idea,
            seen: Map::default(),
            any: false,
            gave_up: false,
            asleep: (0..board.shades.len())
                .filter(|&i| board.stuck(&board.dusk(n), i, n))
                .collect(),
        }
    }

    fn start(&self) -> (State, Past) {
        let past = Past {
            last: [0; MAXK],
            owner: [0; MAXS],
            solo: matches!(self.idea, Idea::NoRescue | Idea::NoGhostWalk)
                .then(|| self.board.dusk(1)),
        };
        (self.board.dusk(self.n), past)
    }

    /// Whether these steps are ones worth trying, and what follows.
    fn take(&self, s: &State, past: &Past, steps: &[usize]) -> Option<(State, Past)> {
        let b = self.board;
        for (i, &step) in steps.iter().enumerate() {
            if step != 0 {
                if s.lit >> i & 1 == 0 && !(i == 0 && past.solo.is_some()) {
                    return None;
                }
                if b.go[s.keepers[i] as usize][step] == s.keepers[i] {
                    return None;
                }
            }
        }
        let mut later = *past;
        match self.idea {
            Idea::FirstIdle if steps[0] != 0 => return None,
            Idea::NoDance => {
                for (i, &step) in steps.iter().enumerate() {
                    if step != 0 {
                        let back = [0, 3, 4, 1, 2][step];
                        if usize::from(past.last[i]) == back {
                            return None;
                        }
                        later.last[i] = step as u8;
                    }
                }
            }
            _ => {}
        }
        let (next, after) = b.advance(s, steps);
        if let Some(solo) = past.solo {
            let (alone, _) = b.advance(&solo, &steps[..1]);
            match self.idea {
                Idea::NoRescue if alone.lit == 0 => return None,
                Idea::NoGhostWalk if solo.lit == 0 && steps[0] != 0 => return None,
                _ => {}
            }
            later.solo = Some(alone);
        }
        if self.idea == Idea::NoHandover {
            for (owner, &who) in later.owner.iter_mut().zip(&after) {
                if who != 255 && who != 0 {
                    if *owner != 0 && *owner != who {
                        return None;
                    }
                    *owner = who;
                }
            }
        }
        if self.idea == Idea::NoCrowd
            && (1..=self.n).any(|k| after.iter().filter(|&&a| usize::from(a) == k).count() >= 3)
        {
            return None;
        }
        if next.embers == 0 || (self.idea == Idea::Gently && next.lit != (1 << self.n) - 1) {
            return None;
        }
        Some((next, later))
    }

    fn ways(&mut self, s: &State, past: &Past) -> f64 {
        if s.hour == self.board.hours {
            let woke = || {
                self.asleep
                    .iter()
                    .any(|&i| s.shades[i] != self.board.shades[i])
            };
            return f64::from(u8::from(self.idea != Idea::Wake || woke()));
        }
        let key = (s.key(), past.key());
        if let Some(&ways) = self.seen.get(&key) {
            return ways;
        }
        if self.seen.len() > TOO_MANY {
            self.gave_up = true;
            return 0.0;
        }
        let mut ways = 0.0;
        for combo in 0..5_usize.pow(self.n as u32) {
            let steps = split(combo);
            if let Some((next, later)) = self.take(s, past, &steps[..self.n]) {
                ways += self.ways(&next, &later);
                if self.any && ways > 0.0 {
                    break;
                }
            }
        }
        self.seen.insert(key, ways);
        ways
    }

    #[must_use]
    pub fn total(&mut self) -> f64 {
        let (s, past) = self.start();
        self.ways(&s, &past)
    }

    /// One way, every one as likely as any other. Call after `total`.
    pub fn draw(&mut self, rng: &mut Rng) -> Vec<Vec<usize>> {
        let (mut s, mut past) = self.start();
        let mut tapes = vec![Vec::new(); self.n];
        while s.hour < self.board.hours {
            let mut left = rng.f64() * self.ways(&s, &past);
            let mut chosen = None;
            for combo in 0..5_usize.pow(self.n as u32) {
                let steps = split(combo);
                if let Some((next, later)) = self.take(&s, &past, &steps[..self.n]) {
                    let ways = self.ways(&next, &later);
                    if ways > 0.0 {
                        chosen = Some((steps, next, later));
                        left -= ways;
                        if left <= 0.0 {
                            break;
                        }
                    }
                }
            }
            let (steps, next, later) = chosen.expect("a way");
            for (tape, &step) in tapes.iter_mut().zip(&steps) {
                tape.push(step);
            }
            (s, past) = (next, later);
        }
        tapes
    }
}

#[must_use]
pub fn split(mut combo: usize) -> [usize; MAXK] {
    let mut steps = [0; MAXK];
    for step in &mut steps {
        *step = combo % 5;
        combo /= 5;
    }
    steps
}

#[must_use]
pub fn possible(board: &Board, n: usize, idea: Idea) -> bool {
    let mut count = Count::new(board, n, idea);
    count.any = true;
    count.total() > 0.0
}

/// What is known of each moment: the best that can come of it (see
/// [`best`]), and in how many ways.
pub type Seen = Map<u128, ((u8, u8), f64)>;

/// The best the newest keeper can make of this moment while the ones before
/// it replay `past`, and in how many ways.
///
/// Best is the hearth lasting longest
/// (one more than the night's hours if it is kept), then its lantern.
pub fn best(b: &Board, s: &State, past: &[Vec<usize>], seen: &mut Seen) -> ((u8, u8), f64) {
    let me = past.len();
    if s.embers == 0 || s.hour == b.hours {
        return ((s.hour + u8::from(s.embers > 0), s.lit >> me & 1), 1.0);
    }
    if let Some(&known) = seen.get(&s.key()) {
        return known;
    }
    let mut top = ((0, 0), 0.0);
    for step in 0..5 {
        let Some(next) = beside(b, s, past, step) else {
            continue;
        };
        let (value, ways) = best(b, &next, past, seen);
        if value > top.0 {
            top = (value, ways);
        } else if value == top.0 {
            top.1 += ways;
        }
    }
    seen.insert(s.key(), top);
    top
}

/// The newest keeper takes `step` beside the ones before it.
#[must_use]
pub fn beside(b: &Board, s: &State, past: &[Vec<usize>], step: usize) -> Option<State> {
    let me = past.len();
    if step != 0 && b.go[s.keepers[me] as usize][step] == s.keepers[me] {
        return None;
    }
    let mut steps = [0; MAXK];
    for (slot, tape) in steps.iter_mut().zip(past) {
        *slot = tape[s.hour as usize];
    }
    steps[me] = step;
    Some(b.advance(s, &steps[..=me]).0)
}

/// How often, in percent, a first telling walked at random still leaves the
/// second a way to keep the night. Low means the first telling is where the
/// night is won or lost.
#[must_use]
pub fn open(board: &Board, plays: u32, rng: &mut Rng) -> u32 {
    let kept = (0..plays)
        .filter(|_| {
            let mut s = board.dusk(1);
            let mut tape = Vec::new();
            while s.hour < board.hours {
                let step = rng.usize(..5);
                if let Some(next) = beside(board, &s, &[], step) {
                    tape.push(step);
                    s = next;
                }
            }
            best(board, &board.dusk(2), &[tape], &mut Seen::default())
                .0
                .0
                > board.hours
        })
        .count();
    kept as u32 * 100 / plays
}

#[cfg(test)]
mod tests {
    use super::super::night::World;
    use super::super::nights::NIGHTS;
    use super::*;

    #[test]
    fn the_table_plays_by_the_real_rules() {
        let mut rng = Rng::with_seed(7);
        for level in &NIGHTS {
            agrees(level, &mut rng);
        }
    }

    /// Play tapes through the real rules and through the table, side by side.
    fn agrees(level: &Level, rng: &mut Rng) {
        let ground = Ground::parse(level.rows);
        let board = Board::of(level);
        for n in 1..=MAXK {
            for _ in 0..200 {
                let mut world = World::dusk(&ground, level, n);
                let mut s = board.dusk(n);
                for _ in 0..level.hours {
                    let steps: Vec<usize> = (0..n).map(|_| rng.usize(..5)).collect();
                    let real: Vec<Step> = steps.iter().map(|&s| Step::ALL[s]).collect();
                    world.advance(&ground, &real, &mut Vec::new());
                    s = board.advance(&s, &steps).0;
                    assert_eq!(world.embers, s.embers);
                    for (i, k) in world.keepers.iter().enumerate() {
                        assert_eq!(k.lit, s.lit >> i & 1 == 1);
                        assert_eq!(
                            k.at.y as usize * board.width + k.at.x as usize,
                            s.keepers[i] as usize
                        );
                    }
                    for (i, shade) in world.shades.iter().enumerate() {
                        let at = shade
                            .map_or(GONE, |c| (c.y as usize * board.width + c.x as usize) as u8);
                        assert_eq!(at, s.shades[i]);
                    }
                }
            }
        }
    }
}
