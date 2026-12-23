//! A bot that walks the circuit, for the tests and for `./scripts/bots.sh`.

use super::{Journey, Phase, WATCHES_PER_DAY, watches_between};
use crate::barter::{self, Culture, receive};
use crate::item::{ANIMA_WEIGHT, Item, ItemId, Kind};
use crate::motive::Motive;
use crate::world::Site;

/// Choices the bot leaves to chance, or rules it plays without. The default
/// is a player who tries.
#[derive(Clone, Copy, Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
pub struct Style {
    pub packs_at_random: bool,
    pub pays_at_random: bool,
    pub buys_unseen: bool,
    pub nothing_grows: bool,
}

/// Sail to `to` in slices of play, as the frontend would.
pub fn sail(j: &mut Journey, to: Site) {
    j.set_sail(to).expect("can cast off");
    let mut guard = 0;
    while j.phase() == Phase::Sailing {
        j.advance(1.0 / 60.0);
        guard += 1;
        assert!(guard < 60 * 120, "a voyage that never ends");
    }
}

/// A player who knows the basin.
///
/// Walks a route, gives each waystone the lightest thing that will do, buys
/// what later waystones need where it can, sheds weight where someone will
/// take it, and keeps the jars wet.
pub struct Bot {
    pub j: Journey,
    pub appraisals: u32,
    pub deals: u32,
    style: Style,
    rng: fastrand::Rng,
}

impl Default for Bot {
    fn default() -> Self {
        Self::new()
    }
}

impl Bot {
    #[must_use]
    pub fn new() -> Self {
        Self::with(Style::default(), 0)
    }

    #[must_use]
    pub fn with(style: Style, seed: u64) -> Self {
        Self {
            j: Journey::new(),
            appraisals: 0,
            deals: 0,
            style,
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    /// Motives still wanted by waystones not yet given, in route order
    /// from here.
    fn needed(&self, route: &[Site]) -> Vec<Motive> {
        route
            .iter()
            .filter(|s| !self.j.place(**s).given)
            .filter_map(|s| s.waystone())
            .collect()
    }

    fn hold_items(&self) -> Vec<Item> {
        self.j.hold().placed().iter().map(|p| p.item).collect()
    }

    /// Things in the hold earmarked for a later waystone: the lightest
    /// usable one per outstanding motive.
    fn earmarked(&self, route: &[Site]) -> Vec<ItemId> {
        let mut out = Vec::new();
        for motive in self.needed(route) {
            let pick = self
                .hold_items()
                .into_iter()
                .filter(|i| i.motive == Some(motive) && !i.is_anima() && !out.contains(&i.id))
                .min_by_key(|i| i.weight);
            if let Some(i) = pick {
                out.push(i.id);
            }
        }
        out
    }

    fn visit(&mut self, route: &[Site], rest: &[Site]) {
        if self.j.phase() != Phase::Camp {
            return;
        }
        let here = self.j.at();
        if self.j.at().well() {
            let _ = self.j.fill();
        }
        if let Some(culture) = self.j.trader() {
            let mut from_here = vec![here];
            from_here.extend_from_slice(rest);
            self.trade(culture, &from_here);
        }
        // Give the waystone the lightest thing that will do.
        if let Some(wants) = self.j.waystone_here() {
            let pick = self
                .hold_items()
                .into_iter()
                .filter(|i| i.motive == Some(wants) && i.weight > 0 && !i.is_anima())
                .min_by_key(|i| i.weight);
            if let Some(i) = pick {
                self.j.give(i.id).unwrap();
            }
        }
        // Burn anything awake, or nearly, that is not needed.
        if here.pyre() {
            let keep = self.earmarked(rest);
            for i in self.hold_items() {
                if i.weight + 1 >= ANIMA_WEIGHT && !keep.contains(&i.id) {
                    self.j.burn(i.id).unwrap();
                }
            }
        }
        let _ = route;
    }

    /// The best any trader later on the route would give for `item`.
    fn later_price(&self, item: Item, rest: &[Site]) -> i32 {
        rest.iter()
            .filter_map(|s| self.j.place(*s).trader)
            .filter_map(|c| receive(c, &item))
            .max()
            .unwrap_or(0)
    }

    fn trade(&mut self, culture: Culture, rest: &[Site]) {
        // Buy: one thing per motive still needed and not in hand.
        let keep = self.earmarked(rest);
        let have: Vec<Motive> = keep
            .iter()
            .filter_map(|id| self.j.hold().get(*id).and_then(|p| p.item.motive))
            .collect();
        let mut wanted: Vec<Motive> = self.needed(rest);
        wanted.retain(|m| !have.contains(m));
        wanted.dedup();
        for motive in wanted {
            let candidates: Vec<Item> = self
                .j
                .rug()
                .placed()
                .iter()
                .map(|p| p.item)
                .filter(|i| i.motive == Some(motive))
                .collect();
            // Sit with each to learn which is lightest.
            for c in &candidates {
                if !c.known && !self.style.buys_unseen {
                    self.j.appraise(c.id).unwrap();
                    self.appraisals += 1;
                }
            }
            let Some(pick) = candidates
                .iter()
                .filter(|c| c.weight < ANIMA_WEIGHT - 1)
                .min_by_key(|c| c.weight)
            else {
                continue;
            };
            let pick = if self.style.buys_unseen {
                candidates[self.rng.usize(..candidates.len())]
            } else {
                *pick
            };
            self.buy(pick.id, rest);
        }
        // Water: enough for the next two legs.
        let need = rest
            .windows(2)
            .take(2)
            .map(|w| watches_between(w[0], w[1]) / WATCHES_PER_DAY + 1)
            .sum::<u32>()
            + rest.first().map_or(0, |&s| {
                watches_between(self.j.at(), s) / WATCHES_PER_DAY + 1
            });
        while self.j.sips() < need {
            let jar = self
                .j
                .rug()
                .placed()
                .iter()
                .find(|p| p.item.kind == Kind::Water && p.item.sips > 0)
                .map(|p| p.item.id);
            let Some(jar) = jar else { break };
            if !self.buy(jar, rest) {
                break;
            }
        }
        // Speculate: weightless things someone down the road wants more.
        let bargains: Vec<Item> = self
            .j
            .rug()
            .placed()
            .iter()
            .map(|p| p.item)
            .filter(|i| i.motive.is_none() && i.kind != Kind::Water)
            .filter(|i| self.later_price(*i, rest) - barter::give(culture, i) >= 3)
            .collect();
        for item in bargains {
            let free = self.free_cells();
            if free < 4 {
                break;
            }
            self.buy(item.id, rest);
        }
        // Shed: leave anything heavy and unneeded with them if they will
        // take it at all.
        let keep = self.earmarked(rest);
        let shed: Vec<Item> = self
            .hold_items()
            .into_iter()
            .filter(|i| i.weight > 0 && !keep.contains(&i.id))
            .filter(|i| receive(culture, i).is_some_and(|v| v >= 0))
            .collect();
        for i in &shed {
            let _ = self.j.offer(i.id);
        }
        if self.j.deal_ready().is_ok() {
            self.j.deal().unwrap();
            self.deals += 1;
        }
        self.j.clear_pans();
    }

    fn free_cells(&self) -> usize {
        let hold = self.j.hold();
        let used: usize = hold
            .placed()
            .iter()
            .map(|p| {
                let (w, h) = p.size();
                usize::from(w) * usize::from(h)
            })
            .sum();
        usize::from(hold.width()) * usize::from(hold.height()) - used
    }

    /// Ask for `id` and pay with whatever is least missed: heavy things
    /// first, then whatever this trader prizes over everyone later.
    fn buy(&mut self, id: ItemId, rest: &[Site]) -> bool {
        let culture = self.j.trader().unwrap();
        self.j.clear_pans();
        if self.j.ask(id).is_err() {
            return false;
        }
        let keep = self.earmarked(rest);
        let mut payment: Vec<Item> = self
            .hold_items()
            .into_iter()
            .filter(|i| !keep.contains(&i.id) && i.kind != Kind::Water)
            .filter(|i| receive(culture, i).is_some_and(|v| v > 0))
            .collect();
        payment.sort_by_key(|i| {
            let here = receive(culture, i).unwrap();
            (i.weight == 0, self.later_price(*i, rest) - here, here)
        });
        if self.style.pays_at_random {
            self.rng.shuffle(&mut payment);
        }
        for i in payment {
            if self.j.balance().is_some_and(|b| b >= 0) {
                break;
            }
            let _ = self.j.offer(i.id);
        }
        // Take the change in water, while it lasts and fits.
        let jars: Vec<Item> = self
            .j
            .rug()
            .present()
            .map(|p| p.item)
            .filter(|i| i.kind == Kind::Water && i.sips > 0)
            .collect();
        for jar in jars {
            let spare = self.j.balance().unwrap_or(0) - barter::give(culture, &jar);
            if spare < 0 || self.free_cells() < 3 {
                break;
            }
            let _ = self.j.ask(jar.id);
            if self.j.deal_ready().is_err() {
                let _ = self.j.withdraw(jar.id);
            }
        }
        if self.j.deal_ready().is_ok() {
            self.j.deal().unwrap();
            self.deals += 1;
            true
        } else {
            self.j.clear_pans();
            false
        }
    }

    #[must_use]
    pub fn walk(mut self, route: &[Site]) -> Self {
        for (i, &stop) in route.iter().enumerate() {
            self.sail(stop);
            let rest = &route[i + 1..];
            self.visit(route, rest);
            if self.style.packs_at_random {
                self.scatter();
            }
            if std::env::var("BOT_TRACE").is_ok() {
                let hold: Vec<String> = self
                    .hold_items()
                    .iter()
                    .map(|i| format!("{:?}/{:?}/{}", i.kind, i.motive, i.weight))
                    .collect();
                println!(
                    "day {:>2} {:?} given {} load {} sips {} | {}",
                    self.j.day(),
                    stop,
                    self.j.place(stop).given,
                    self.j.load(),
                    self.j.sips(),
                    hold.join(" ")
                );
            }
        }
        self
    }

    fn sail(&mut self, to: Site) {
        if !self.style.nothing_grows {
            sail(&mut self.j, to);
            return;
        }
        let was = self.hold_items();
        self.j.set_sail(to).expect("can cast off");
        while self.j.phase() == Phase::Sailing {
            self.j.advance(1.0 / 60.0);
            for item in &was {
                self.j.hold.update(item.id, |i| {
                    i.weight = item.weight;
                    i.fondness = item.fondness;
                });
            }
        }
    }

    /// Put everything in the hold somewhere else.
    fn scatter(&mut self) {
        let (w, h) = (self.j.hold().width(), self.j.hold().height());
        for _ in 0..60 {
            let hold = self.hold_items();
            if hold.is_empty() {
                return;
            }
            let id = hold[self.rng.usize(..hold.len())].id;
            let x = self.rng.i32(0..i32::from(w));
            let y = self.rng.i32(0..i32::from(h));
            let _ = self.j.arrange(id, x, y, self.rng.bool());
        }
    }

    /// Go back for whatever a route left undone, nearest first, then home.
    /// Gives up after `days`.
    #[must_use]
    pub fn finish(mut self, days: u32) -> Self {
        while self.j.phase() != Phase::Home && self.j.day() < days {
            let at = self.j.at();
            let left: Vec<Site> = Site::ALL
                .into_iter()
                .filter(|s| s.waystone().is_some() && !self.j.place(*s).given)
                .collect();
            let hold = self.hold_items();
            let can_give = |s: &Site| {
                hold.iter()
                    .any(|i| i.motive == s.waystone() && i.weight > 0 && !i.is_anima())
            };
            let sells = |s: &Site| {
                self.j.place(*s).rug.placed().iter().any(|p| {
                    p.item.weight < ANIMA_WEIGHT - 1
                        && left.iter().any(|l| l.waystone() == p.item.motive)
                })
            };
            let nearest = |sites: Vec<Site>| {
                sites
                    .into_iter()
                    .filter(|s| *s != at)
                    .min_by_key(|s| watches_between(at, *s))
            };
            let next = if left.is_empty() {
                Some(Site::Tether)
            } else {
                nearest(left.iter().copied().filter(can_give).collect())
                    .or_else(|| nearest(Site::ALL.into_iter().filter(sells).collect()))
                    .or_else(|| nearest(left.clone()))
            };
            let Some(next) = next else { break };
            self.sail(next);
            self.visit(&left, &left);
            if self.style.packs_at_random {
                self.scatter();
            }
        }
        self
    }
}

/// A route a thoughtful player might take: round the rim, down the east,
/// back through the middle. Hate is only for sale at the reef, so the reef
/// comes before the fort.
pub const GOOD_ROUTE: [Site; 11] = [
    Site::Lighthouse,
    Site::Hearthring,
    Site::Drydock,
    Site::SaltFlats,
    Site::SpadeReef,
    Site::Leviathan,
    Site::Fort,
    Site::Ashfleet,
    Site::Senate,
    Site::WellOfTeeth,
    Site::Tether,
];

/// The same places in a careless order.
pub const CARELESS_ROUTE: [Site; 11] = [
    Site::SaltFlats,
    Site::WellOfTeeth,
    Site::Drydock,
    Site::Senate,
    Site::Lighthouse,
    Site::SpadeReef,
    Site::Hearthring,
    Site::Fort,
    Site::Leviathan,
    Site::Ashfleet,
    Site::Tether,
];
