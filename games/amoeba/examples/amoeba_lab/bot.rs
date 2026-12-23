//! Players that disagree about how to play.
//!
//! A bot is a [`Plan`] (what it wants) and, optionally, care (whether it
//! reads the board before each step). The two are separate so that one plan
//! can be played both ways: the difference between the two results is what
//! paying attention is worth.
//!
//! Every bot knows only what a player at the screen knows. It walks through
//! cells it has explored, remembers loot where it last saw it, and learns of
//! a gate by seeing it. Care is a one-turn look ahead on a [`Sim::fork`], so
//! it reads telegraphs and never the dice.

use std::collections::{HashMap, HashSet, VecDeque};

use amoeba::sim::actors::{self, Actor, ActorId, Extra, IntentKind, ItemKind, Kind};
use amoeba::sim::grid::{Coord, Dir};
use amoeba::sim::{Command, Phase, Sim};
use fastrand::Rng;

const DIRS: [Dir; 4] = [Dir::Left, Dir::Right, Dir::Up, Dir::Down];
/// How near a human has to be before a careful bot thinks before moving.
const ALERT_RANGE: i32 = 7;
/// Turns spent on one goal before giving up on it for a while.
const PATIENCE: u32 = 40;
/// Everything one turn can be spent on.
const OPTIONS: [Command; 5] = [
    Command::Move(Dir::Left),
    Command::Move(Dir::Right),
    Command::Move(Dir::Up),
    Command::Move(Dir::Down),
    Command::Wait,
];
/// First moves worth following one move further.
const CONTENDERS: usize = 4;
/// Nuclei a careful bot will consider steering on any one turn.
const STEERABLE: usize = 2;

/// What a bot is trying to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Plan {
    /// Lean on a gate the moment it can be broken; grow only to afford one.
    Rush,
    /// Grow a margin first, keep off crowds, take gates that look safe.
    Roam,
    /// Gather what is near, sit in the most enclosed corner known until the
    /// growth stops paying, and only then go for the gates.
    Camp,
    /// Press wait. A control: if this gets anywhere, playing is optional.
    Idle,
    /// Press anything. The other control.
    Random,
}

/// Everything about a bot that is a choice.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Style {
    pub name: &'static str,
    pub plan: Plan,
    pub careful: bool,
}

/// The whole cast.
pub const STYLES: [Style; 8] = [
    Style {
        name: "rush",
        plan: Plan::Rush,
        careful: true,
    },
    Style {
        name: "rush-careless",
        plan: Plan::Rush,
        careful: false,
    },
    Style {
        name: "roam",
        plan: Plan::Roam,
        careful: true,
    },
    Style {
        name: "roam-careless",
        plan: Plan::Roam,
        careful: false,
    },
    Style {
        name: "camp",
        plan: Plan::Camp,
        careful: true,
    },
    Style {
        name: "camp-careless",
        plan: Plan::Camp,
        careful: false,
    },
    Style {
        name: "random",
        plan: Plan::Random,
        careful: false,
    },
    Style {
        name: "idle",
        plan: Plan::Idle,
        careful: false,
    },
];

/// What a bot remembers between turns.
pub struct Bot {
    pub style: Style,
    rng: Rng,
    /// Loot, where it was last seen.
    loot: HashMap<Coord, ItemKind>,
    /// Gates that have been seen and not yet broken.
    gates: HashSet<Coord>,
    /// Where humans have come into sight, newest last. They all walked there
    /// from a gate.
    trail: Vec<Coord>,
    met: HashSet<ActorId>,
    /// Goals given up on, and the turn they may be tried again.
    shunned: HashMap<Coord, u32>,
    goal: Option<Coord>,
    /// Turns spent on each goal so far, however often it was changed away
    /// from in between.
    spent: HashMap<Coord, u32>,
    turn: u32,
    camp: Option<Coord>,
    /// The turn a camper gave up its corner.
    pub left_camp: Option<u32>,
    best_mass: i32,
    best_mass_at: u32,
    /// The gap between the best and worst thing it could have done this turn,
    /// in organelles. Only careful bots measure it.
    pub stakes: f32,
}

/// What a cell of yours is worth, in cytoplasm.
fn worth(actor: &Actor) -> f32 {
    let base = match actor.kind {
        Kind::Nucleus => 4.0,
        Kind::EyeCore | Kind::SmartCore | Kind::ForceField => 5.0,
        Kind::GravityCore
        | Kind::ReinforcedMaw
        | Kind::Tentacle
        | Kind::BiometalForge
        | Kind::PrimordialSoup => 6.0,
        Kind::TerrorCore => 7.0,
        Kind::LaserCore | Kind::QuantumCore => 8.0,
        Kind::Calcium | Kind::Electronics => 1.6,
        Kind::Membrane => 2.0,
        Kind::ReinforcedMembrane | Kind::Maw | Kind::Bioreactor => 3.0,
        Kind::PhaseMembrane | Kind::Extractor | Kind::Butcher => 4.0,
        Kind::Chloroplast | Kind::Cultivator => 2.5,
        Kind::DissolvingMilitia => 1.0,
        Kind::DissolvingHunter
        | Kind::DissolvingScout
        | Kind::DissolvingTank
        | Kind::DissolvingMech
        | Kind::DissolvingCaravan => 1.8,
        _ => 1.0,
    };
    let progress = actor.extra.upgrade().map_or(0, |u| u.progress);
    0.4f32.mul_add(progress as f32, base)
}

fn neighbours(c: Coord) -> impl Iterator<Item = Coord> {
    DIRS.into_iter().map(move |d| c + d.offset())
}

fn actor(sim: &Sim, c: Coord) -> Option<&Actor> {
    sim.actor_at(c).and_then(|id| sim.actors().get(id))
}

/// Every cell of the mass.
pub fn body(sim: &Sim) -> impl Iterator<Item = &Actor> {
    sim.actors().iter().map(|(_, a)| a).filter(|a| a.slime > 0)
}

/// Every living human.
pub fn humans(sim: &Sim) -> impl Iterator<Item = &Actor> {
    sim.actors()
        .iter()
        .map(|(_, a)| a)
        .filter(|a| actors::is_npc(a.kind))
}

/// What a human cost the gate that sent it: the game's own measure of threat.
pub const fn threat(kind: Kind) -> i32 {
    match kind {
        Kind::Militia => 1,
        Kind::Scout | Kind::Tank => 2,
        Kind::Hunter | Kind::Mech => 3,
        _ => 0,
    }
}

/// Everything known to be one step from everything else, measured outward
/// from `from`.
struct Reach {
    width: i32,
    dist: Vec<i32>,
}

impl Reach {
    fn new(sim: &Sim, from: &[Coord], cuts_armour: bool) -> Self {
        let (width, height) = (sim.grid().width(), sim.grid().height());
        let mut dist = vec![i32::MAX; (width * height) as usize];
        let mut queue = VecDeque::new();
        for c in from {
            if sim.grid().in_bounds(*c) {
                dist[(c.y * width + c.x) as usize] = 0;
                queue.push_back(*c);
            }
        }
        while let Some(at) = queue.pop_front() {
            let here = dist[(at.y * width + at.x) as usize];
            for next in neighbours(at) {
                if !sim.grid().in_bounds(next) {
                    continue;
                }
                let i = (next.y * width + next.x) as usize;
                if dist[i] == i32::MAX && Self::open(sim, next, cuts_armour) {
                    dist[i] = here + 1;
                    queue.push_back(next);
                }
            }
        }
        Self { width, dist }
    }

    fn open(sim: &Sim, c: Coord, cuts_armour: bool) -> bool {
        if !sim.grid().explored(c) {
            return false;
        }
        match actor(sim, c) {
            Some(a) if a.slime > 0 => true,
            // Somebody out of sight is somebody the player cannot plan round.
            Some(a) if actors::is_npc(a.kind) => {
                !sim.grid().in_fov(c) || a.armor == 0 || cuts_armour
            }
            Some(_) => false,
            None => sim.grid().walkable(c),
        }
    }

    fn at(&self, c: Coord) -> i32 {
        self.dist[(c.y * self.width + c.x) as usize]
    }
}

impl Bot {
    pub fn new(style: Style, seed: u64) -> Self {
        Self {
            style,
            rng: Rng::with_seed(seed ^ 0xB07),
            loot: HashMap::new(),
            gates: HashSet::new(),
            trail: Vec::new(),
            met: HashSet::new(),
            shunned: HashMap::new(),
            goal: None,
            spent: HashMap::new(),
            turn: 0,
            camp: None,
            left_camp: None,
            best_mass: 0,
            best_mass_at: 0,
            stakes: 0.0,
        }
    }

    /// What it is up to, for `--watch`.
    pub fn mind(&self, sim: &Sim) -> String {
        let mut kinds: HashMap<&str, usize> = HashMap::new();
        for piece in body(sim) {
            *kinds.entry(piece.name).or_default() += 1;
        }
        let mut kinds: Vec<(&str, usize)> = kinds.into_iter().collect();
        kinds.sort_unstable();
        let made: Vec<String> = kinds.iter().map(|(k, n)| format!("{n} {k}")).collect();
        let goal = self.goal.map_or_else(
            || "nothing".into(),
            |g| {
                let what = if self.gates.contains(&g) {
                    "a gate"
                } else if self.camp == Some(g) {
                    "its corner"
                } else {
                    actor(sim, g)
                        .map(|a| a.name)
                        .or_else(|| self.loot.get(&g).map(|k| k.name()))
                        .unwrap_or("the dark")
                };
                format!("{what} at {},{}", g.x, g.y)
            },
        );
        format!(
            "wants {goal}; knows {} gates; {}",
            self.gates.len(),
            made.join(", ")
        )
    }

    /// Look at the screen and remember what is on it.
    fn observe(&mut self, sim: &Sim) {
        let grid = sim.grid();
        for y in 0..grid.height() {
            for x in 0..grid.width() {
                let c = Coord::new(x, y);
                if grid.in_fov(c) {
                    match sim.item_at(c).and_then(|i| sim.items().get(i)) {
                        Some(item) => self.loot.insert(c, item.kind),
                        None => self.loot.remove(&c),
                    };
                }
                if grid.explored(c) && actor(sim, c).is_some_and(|a| a.kind == Kind::City) {
                    self.gates.insert(c);
                }
            }
        }
        for (id, a) in sim.actors().iter() {
            if actors::is_npc(a.kind) && grid.in_fov(a.pos) && self.met.insert(id) {
                self.trail.push(a.pos);
            }
        }
        if self.trail.len() > 6 {
            self.trail.drain(..self.trail.len() - 6);
        }
        self.gates
            .retain(|c| actor(sim, *c).is_some_and(|a| a.kind == Kind::City));
        let turn = self.turn;
        self.shunned.retain(|_, until| *until > turn);
        let mass = sim.mass() as i32;
        if mass > self.best_mass {
            self.best_mass = mass;
            self.best_mass_at = turn;
        }
    }

    /// Decide what to press.
    ///
    /// Returns every command needed for one turn: any nucleus cycling, which
    /// is free, and then the one that spends it.
    pub fn play(&mut self, sim: &Sim) -> Vec<Command> {
        self.turn += 1;
        self.stakes = 0.0;
        match self.style.plan {
            Plan::Idle => return vec![Command::Wait],
            Plan::Random => {
                return vec![Command::Move(DIRS[self.rng.usize(..DIRS.len())])];
            }
            _ => {}
        }
        self.observe(sim);
        let nuclei: Vec<(ActorId, Coord, Kind)> = sim
            .actors()
            .iter()
            .filter(|(_, a)| actors::is_nucleus_family(a.kind))
            .map(|(id, a)| (id, a.pos, a.kind))
            .collect();
        if nuclei.is_empty() {
            return vec![Command::Wait];
        }
        let lasers = nuclei.iter().any(|n| n.2 == Kind::LaserCore);
        let at: Vec<Coord> = nuclei.iter().map(|n| n.1).collect();
        let near = Reach::new(sim, &at, lasers);
        let goal = self.choose_goal(sim, &near);
        // Within reach of a goal means one step short of it for a gate.
        let field = Reach::new(sim, &[goal.unwrap_or(at[0])], lasers);
        let mut order = nuclei;
        order.sort_by_key(|n| (field.at(n.1), u8::from(sim.active_nucleus() != Some(n.0))));
        order.truncate(STEERABLE);

        let mass: Vec<Coord> = body(sim).map(|a| a.pos).collect();
        let alert = sim.reticles().iter().any(|r| mass.contains(&r.pos))
            || humans(sim).any(|h| {
                sim.grid().in_fov(h.pos) && mass.iter().any(|c| c.taxi(h.pos) <= ALERT_RANGE)
            });
        if self.style.careful && alert {
            return self.think(sim, &order, goal, &field);
        }
        let (id, from, _) = order[0];
        let resting = goal.is_none_or(|g| g == from);
        let step = if resting {
            Command::Wait
        } else {
            Self::downhill(sim, from, &field, &mut self.rng)
        };
        steer(sim, id, step)
    }

    /// The next step toward wherever `field` was measured from.
    fn downhill(sim: &Sim, from: Coord, field: &Reach, rng: &mut Rng) -> Command {
        let mut best = Vec::new();
        let mut low = i32::MAX;
        for dir in DIRS {
            let c = from + dir.offset();
            if !sim.grid().in_bounds(c) {
                continue;
            }
            let d = field.at(c);
            if d < low {
                low = d;
                best.clear();
            }
            if d == low && d != i32::MAX {
                best.push(dir);
            }
        }
        if best.is_empty() {
            return Command::Wait;
        }
        Command::Move(best[rng.usize(..best.len())])
    }

    // -- what to want --------------------------------------------------------

    fn choose_goal(&mut self, sim: &Sim, near: &Reach) -> Option<Coord> {
        // Boredom: whatever has been walked at for this long is not working,
        // so it is left alone for a while.
        if let Some(goal) = self.goal
            && self.camp != Some(goal)
        {
            let spent = self.spent.entry(goal).or_default();
            *spent += 1;
            if *spent > PATIENCE {
                self.spent.remove(&goal);
                self.shunned.insert(goal, self.turn + 3 * PATIENCE);
            }
        }
        self.goal = self.pick_goal(sim, near);
        self.goal
    }

    fn pick_goal(&mut self, sim: &Sim, near: &Reach) -> Option<Coord> {
        let mass = sim.mass() as i32;
        let crowd = |c: Coord, r: i32| -> i32 {
            humans(sim)
                .filter(|h| sim.grid().in_fov(h.pos) && h.pos.taxi(c) <= r)
                .map(|h| threat(h.kind))
                .sum()
        };
        let camping = self.style.plan == Plan::Camp && self.left_camp.is_none();
        if camping && self.done_camping(sim) {
            self.left_camp = Some(self.turn);
        }
        let camping = self.style.plan == Plan::Camp && self.left_camp.is_none();

        // A gate that can be broken, by the plan's idea of "can".
        let margin = if self.style.plan == Plan::Rush { 0 } else { 5 };
        let open_gate = |c: Coord| -> Option<i32> {
            let price = actor(sim, c)?.armor;
            if mass < price + margin || self.shunned.contains_key(&c) {
                return None;
            }
            let d = neighbours(c)
                .filter(|n| sim.grid().in_bounds(*n))
                .map(|n| near.at(n))
                .min()?;
            if d == i32::MAX || (self.style.plan != Plan::Rush && crowd(c, 4) > mass / 3) {
                return None;
            }
            Some(d)
        };
        if !camping
            && let Some((gate, _)) = self
                .gates
                .iter()
                .filter_map(|c| Some((*c, open_gate(*c)?)))
                .min_by_key(|(c, d)| (*d, c.x, c.y))
        {
            return Some(gate);
        }

        let spare = body(sim).filter(|a| a.kind == Kind::Cytoplasm).count();
        let nuclei = body(sim)
            .filter(|a| actors::is_nucleus_family(a.kind))
            .count();
        let mut offers: Vec<(f32, Coord)> = Vec::new();
        let offer = |value: f32, c: Coord, d: i32| {
            (d != i32::MAX && value > 0.0).then(|| (value / (d as f32 + 2.0), c))
        };
        let leash = if self.camp.is_some() && camping {
            6
        } else {
            i32::MAX
        };
        for (c, kind) in &self.loot {
            // Loot under a nucleus cannot be eaten until it steps off.
            if self.shunned.contains_key(c)
                || actor(sim, *c).is_some_and(|a| actors::is_nucleus_family(a.kind))
            {
                continue;
            }
            let value = match kind {
                ItemKind::Nutrient => 1.0,
                _ if spare < 2 => 0.0,
                ItemKind::Dna if nuclei >= 4 => 0.2,
                ItemKind::Dna | ItemKind::CalciumDust | ItemKind::SiliconDust => 1.3,
                ItemKind::BarbedWire => 1.4,
                ItemKind::Plant if self.style.plan == Plan::Camp => 4.0,
                ItemKind::Plant => 1.6,
            };
            let value = if self.style.careful && crowd(*c, 3) > mass / 3 {
                value * 0.2
            } else {
                value
            };
            let d = near.at(*c);
            if d <= leash {
                offers.extend(offer(value, *c, d));
            }
        }
        for human in humans(sim) {
            if !sim.grid().in_fov(human.pos) || human.armor > 0 {
                continue;
            }
            let d = near.at(human.pos);
            if d <= leash {
                let value = match human.kind {
                    Kind::Hunter if self.style.careful => 4.0,
                    Kind::Scout if self.style.careful => 2.5,
                    _ => 1.3,
                };
                offers.extend(offer(value, human.pos, d));
            }
        }
        // Bone and circuitry already aboard, for a core that can use it.
        for piece in body(sim) {
            let Some(resource) = piece.kind.provides() else {
                continue;
            };
            // Whoever is nearest is who would get there, so it is no use
            // unless they can use it.
            let wanted = body(sim)
                .filter(|n| actors::is_nucleus_family(n.kind))
                .min_by_key(|n| n.pos.taxi(piece.pos))
                .is_some_and(|n| {
                    n.kind.upgrade_paths().iter().enumerate().any(|(i, p)| {
                        p.resource == resource
                            && n.extra
                                .upgrade()
                                .is_none_or(|u| u.path.is_none_or(|locked| locked == i))
                    })
                });
            if self.shunned.contains_key(&piece.pos) {
                continue;
            }
            if wanted {
                offers.extend(offer(1.6, piece.pos, near.at(piece.pos).max(1)));
            }
        }
        if camping {
            let slim = best_offer(&offers).is_none_or(|(s, _)| s < 0.08);
            if self.camp.is_none() && (self.turn > 160 || (self.turn > 60 && slim)) {
                self.camp = Self::corner(sim, near, &self.gates);
            }
            if let Some(camp) = self.camp {
                return best_offer(&offers).map(|(_, c)| c).or(Some(camp));
            }
        }
        // Whatever is over the horizon, if nothing in sight is worth much.
        offers.extend(self.frontier(sim, near));
        // A mind once made up takes some changing, or two goals either side
        // of it would pull it to and fro for ever.
        for (score, c) in &mut offers {
            if Some(*c) == self.goal {
                *score *= 1.5;
            }
        }
        best_offer(&offers).map(|(_, c)| c)
    }

    /// The edge of what is known that shows the most for the walk.
    fn frontier(&self, sim: &Sim, near: &Reach) -> Option<(f32, Coord)> {
        let grid = sim.grid();
        // Somebody ready for a gate looks where the humans have been coming
        // from.
        let ready = sim.mass() as i32 >= sim.city_armor();
        let mut offers = Vec::new();
        for y in 0..grid.height() {
            for x in 0..grid.width() {
                let c = Coord::new(x, y);
                let d = near.at(c);
                if d == i32::MAX || d == 0 || self.shunned.contains_key(&c) {
                    continue;
                }
                if !neighbours(c).any(|n| grid.in_bounds(n) && !grid.explored(n)) {
                    continue;
                }
                let dark = grid
                    .cells_in_diamond(c, 3)
                    .filter(|n| !grid.explored(*n))
                    .count();
                let warm = ready && self.trail.iter().any(|t| t.taxi(c) <= 8);
                let value = (0.4 + dark as f32 / 16.0) * if warm { 2.5 } else { 1.0 };
                offers.push((value / (d as f32 + 4.0), c));
            }
        }
        best_offer(&offers)
    }

    /// The most walled-in floor within a walk, as far as possible from every
    /// gate it knows of.
    fn corner(sim: &Sim, near: &Reach, gates: &HashSet<Coord>) -> Option<Coord> {
        let grid = sim.grid();
        let mut best: Option<(i32, Coord)> = None;
        for y in 0..grid.height() {
            for x in 0..grid.width() {
                let c = Coord::new(x, y);
                let d = near.at(c);
                if d > 25 {
                    continue;
                }
                let rock = grid
                    .cells_in_diamond(c, 3)
                    .filter(|n| grid.explored(*n) && sim.is_wall(*n))
                    .count() as i32;
                let far = gates.iter().map(|g| g.taxi(c)).min().unwrap_or(20).min(20);
                let score = 2 * rock + far - d / 4;
                if best.is_none_or(|(s, _)| score > s) {
                    best = Some((score, c));
                }
            }
        }
        best.map(|(_, c)| c)
    }

    /// Whether the corner has paid all it is going to.
    fn done_camping(&self, sim: &Sim) -> bool {
        let rules = sim.rules();
        let dearest = rules.city_armor(rules.cities_required() - 1);
        let mass = sim.mass() as i32;
        mass * 4 >= dearest * 3 || (self.turn > 200 && self.turn - self.best_mass_at > 150)
    }

    // -- how to get it -------------------------------------------------------

    /// Try every move on a copy of the world and keep the one that leaves the
    /// mass best off, counting what the humans have said they will do next.
    fn think(
        &mut self,
        sim: &Sim,
        nuclei: &[(ActorId, Coord, Kind)],
        goal: Option<Coord>,
        field: &Reach,
    ) -> Vec<Command> {
        let pull: f32 = match self.style.plan {
            Plan::Rush => 0.35,
            _ => 0.2,
        };
        let imagined = sim.fork(self.rng.u64(..));
        let mut tried: Vec<(f32, f32, Vec<Command>, Sim)> = Vec::new();
        for (rank, (id, _, _)) in nuclei.iter().enumerate() {
            for option in OPTIONS {
                if rank > 0 && option == Command::Wait {
                    continue;
                }
                let commands = steer(sim, *id, option);
                let Some(after) = attempt(&imagined, &commands) else {
                    continue;
                };
                let state = appraise(&after);
                let score = pull.mul_add(-remaining(&after, goal, field), state);
                tried.push((score + self.rng.f32() * 0.02, state, commands, after));
            }
        }
        let high = tried.iter().map(|t| t.1).fold(f32::MIN, f32::max);
        let low = tried.iter().map(|t| t.1).fold(f32::MAX, f32::min);
        self.stakes = (high - low).max(0.0);
        tried.sort_by(|a, b| b.0.total_cmp(&a.0));
        // When it matters, the few best are followed one move further.
        if self.stakes >= 1.0 {
            for (score, _, _, after) in tried.iter_mut().take(CONTENDERS) {
                let next = OPTIONS
                    .into_iter()
                    .filter_map(|option| attempt(after, &[option]))
                    .map(|then| pull.mul_add(-remaining(&then, goal, field), appraise(&then)))
                    .fold(f32::MIN, f32::max);
                if next > f32::MIN {
                    *score = 0.4f32.mul_add(*score, 0.6 * next);
                }
            }
            tried.truncate(CONTENDERS);
            tried.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        tried
            .into_iter()
            .next()
            .map_or_else(|| vec![Command::Wait], |(_, _, commands, _)| commands)
    }
}

/// The world after some commands, or `None` if they were all refused.
fn attempt(from: &Sim, commands: &[Command]) -> Option<Sim> {
    if from.phase() != Phase::Playing {
        return None;
    }
    let mut world = from.clone();
    let before = world.schedule().time();
    for command in commands {
        world.advance(Some(*command));
    }
    (world.schedule().time() != before || world.phase() != Phase::Playing).then_some(world)
}

/// How far the steered nucleus still has to go.
fn remaining(sim: &Sim, goal: Option<Coord>, field: &Reach) -> f32 {
    if goal.is_none() {
        return 0.0;
    }
    let at = sim.active_nucleus().and_then(|n| sim.actors().get(n));
    match at.map(|a| field.at(a.pos)) {
        Some(d) if d != i32::MAX => d as f32,
        _ => 30.0,
    }
}

/// The highest score, ties broken by position so a run repeats exactly.
fn best_offer(offers: &[(f32, Coord)]) -> Option<(f32, Coord)> {
    offers.iter().copied().max_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then((b.1.x, b.1.y).cmp(&(a.1.x, a.1.y)))
    })
}

/// Cycle to `id`, then do `step`.
fn steer(sim: &Sim, id: ActorId, step: Command) -> Vec<Command> {
    let nuclei: Vec<ActorId> = sim
        .player_mass()
        .iter()
        .copied()
        .filter(|n| {
            sim.actors()
                .get(*n)
                .is_some_and(|a| actors::is_nucleus_family(a.kind))
        })
        .collect();
    let here = sim
        .active_nucleus()
        .and_then(|a| nuclei.iter().position(|n| *n == a));
    let there = nuclei.iter().position(|n| *n == id);
    let mut out = Vec::new();
    if let (Some(here), Some(there)) = (here, there) {
        let ahead = (there + nuclei.len() - here) % nuclei.len();
        let behind = (nuclei.len() - ahead) % nuclei.len();
        for _ in 0..ahead.min(behind) {
            out.push(Command::CycleNucleus {
                forward: ahead <= behind,
            });
        }
    }
    out.push(step);
    out
}

/// How well off the mass is, in cytoplasm, counting what is already in the
/// air.
fn appraise(sim: &Sim) -> f32 {
    match sim.phase() {
        Phase::GameOver { won: true } => return 1000.0,
        Phase::GameOver { won: false } => return -1000.0,
        _ => {}
    }
    let mut total: f32 = body(sim).map(worth).sum();
    total += 12.0 * sim.cities_destroyed() as f32;
    let nuclei = body(sim)
        .filter(|a| actors::is_nucleus_family(a.kind))
        .count();
    let cover = |c: Coord| {
        neighbours(c)
            .filter_map(|n| actor(sim, n))
            .filter(|a| a.slime > 0 && !actors::is_nucleus_family(a.kind))
            .count()
    };
    let nucleus_risk = if nuclei <= 1 { 60.0 } else { 6.0 };
    let bone = |k: Kind| actors::kills_armored_attackers(k);
    let mut threatened = false;
    for human in humans(sim).filter(|h| sim.grid().in_fov(h.pos)) {
        let armoured = human.armor > 0;
        if let Some(intent) = human.intent
            && intent.kind == IntentKind::Strike
            && let Some(target) = actor(sim, intent.at)
            && target.slime > 0
        {
            threatened = true;
            total += if actors::is_membrane_family(target.kind) && (!armoured || bone(target.kind))
            {
                0.6
            } else if actors::is_nucleus_family(target.kind) {
                if cover(target.pos) > 0 {
                    -1.0
                } else {
                    -nucleus_risk
                }
            } else {
                -0.9 * worth(target)
            };
        }
        // Sides still open. Nobody who can get out has been caught, but one
        // side short of caught is most of the way there.
        if neighbours(human.pos).any(|n| actor(sim, n).is_some_and(|a| a.slime > 0)) {
            let open = neighbours(human.pos)
                .filter(|n| sim.grid().walkable(*n))
                .count();
            let prize = if armoured { 1.5 } else { 0.7 };
            total += prize * [0.9, 0.6, 0.25, 0.0, 0.0][open];
        }
        for next in neighbours(human.pos).filter_map(|n| actor(sim, n)) {
            // Close enough to eat before it does anything.
            if actors::is_nucleus_family(next.kind) && (!armoured || next.kind == Kind::LaserCore) {
                total += 0.5;
                break;
            }
        }
    }
    for mark in sim.reticles() {
        if let Some(target) = actor(sim, mark.pos)
            && target.slime > 0
            && sim
                .actors()
                .get(mark.owner)
                .is_some_and(|h| matches!(h.extra, Extra::Ranged(_)))
        {
            threatened = true;
            total -= if actors::is_nucleus_family(target.kind) {
                if cover(target.pos) > 0 {
                    1.0
                } else {
                    nucleus_risk
                }
            } else {
                0.8 * worth(target)
            };
        }
    }
    if threatened {
        // A nucleus with nothing round it has nowhere to retreat to.
        let bare = body(sim)
            .filter(|a| actors::is_nucleus_family(a.kind) && cover(a.pos) == 0)
            .count();
        total -= 2.0 * bare as f32;
    }
    total
}
