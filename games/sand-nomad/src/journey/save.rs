//! A voyage as text, and back.
//!
//! One line a record, words apart by spaces, every choice by its place in
//! its `ALL` list. A save can be old, cut short or edited by hand, so
//! nothing in it is trusted: [`Journey::restore`] rebuilds the hold and
//! every rug by packing them again, and refuses the lot if any of it could
//! not have come from a real voyage.
//!
//! Things out on a pan are saved as lying where they came from: their cells
//! were kept for them, and a deal half made is not worth keeping.

use super::{Journey, Phase, Place, Voyage};
use crate::barter::Culture;
use crate::grid::Grid;
use crate::item::{ANIMA_WEIGHT, FONDNESS_PER_WEIGHT, Item, ItemId, JAR_SIPS, Kind};
use crate::motive::Motive;
use crate::world::{HOLD_SIZE, Ids, STOCK_SIZE, Site};
use std::collections::HashSet;
use std::fmt::Write as _;
use std::str::{FromStr, SplitWhitespace};

/// First line of every save. Change the number when the format changes, and
/// older saves are refused instead of misread.
const HEADER: &str = "sand-nomad 1";

/// Last line of every save, so that one cut short shows.
const FOOTER: &str = "end";

/// Written for "none of them".
const NONE: &str = "-";

fn write_grid(out: &mut String, grid: &Grid) {
    for p in grid.placed() {
        let i = &p.item;
        let kind = Kind::ALL.iter().position(|k| *k == i.kind).unwrap_or(0);
        let motive = i
            .motive
            .map_or_else(|| NONE.to_owned(), |m| m.index().to_string());
        // Writing to a String cannot fail.
        let _ = writeln!(
            out,
            "thing {} {kind} {motive} {} {} {} {} {} {} {}",
            i.id.0,
            i.weight,
            i.fondness,
            u8::from(i.known),
            i.sips,
            p.x,
            p.y,
            u8::from(p.turned),
        );
    }
}

/// The next word, as whatever is wanted.
fn next<T: FromStr>(words: &mut SplitWhitespace) -> Option<T> {
    words.next()?.parse().ok()
}

fn flag(words: &mut SplitWhitespace) -> Option<bool> {
    match words.next()? {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

fn site(words: &mut SplitWhitespace) -> Option<Site> {
    Site::ALL.get(next::<usize>(words)?).copied()
}

/// One of a list, or [`NONE`]. The outer `None` is a word that is neither.
#[allow(clippy::option_option)]
fn maybe<T: Copy>(words: &mut SplitWhitespace, all: &[T]) -> Option<Option<T>> {
    let word = words.next()?;
    if word == NONE {
        return Some(None);
    }
    all.get(word.parse::<usize>().ok()?).copied().map(Some)
}

/// Pack one saved thing into `grid`.
fn read_thing(words: &mut SplitWhitespace, grid: &mut Grid, met: &mut HashSet<u16>) -> Option<()> {
    let id: u16 = next(words)?;
    let kind = *Kind::ALL.get(next::<usize>(words)?)?;
    let motive = maybe(words, &Motive::ALL)?;
    let mut item = Item::new(ItemId(id), kind, motive, next(words)?);
    item.fondness = next(words)?;
    item.known = flag(words)?;
    item.sips = next(words)?;
    let (x, y, turned) = (next(words)?, next(words)?, flag(words)?);
    let sound = item.weight <= ANIMA_WEIGHT
        && item.fondness < FONDNESS_PER_WEIGHT
        && item.sips <= JAR_SIPS
        && words.next().is_none()
        && met.insert(id);
    if !sound {
        return None;
    }
    grid.place(item, x, y, turned).ok()
}

impl Journey {
    /// The whole voyage as text, for [`Journey::restore`].
    #[must_use]
    pub fn save(&self) -> String {
        let mut out = format!("{HEADER}\n");
        let _ = writeln!(
            out,
            "log {} {} {} {}",
            self.at.index(),
            self.watch,
            self.burden,
            self.ids.last(),
        );
        out.push_str("wake");
        for s in &self.wake {
            let _ = write!(out, " {}", s.index());
        }
        out.push('\n');
        if let Some(v) = &self.voyage {
            // The bits, so that it comes back exactly.
            let covered = v.covered.to_bits();
            let _ = writeln!(out, "voyage {} {covered} {}", v.to.index(), v.passed);
        }
        out.push_str("hold\n");
        write_grid(&mut out, &self.hold);
        for p in &self.places {
            let trader = p
                .trader
                .and_then(|c| Culture::ALL.iter().position(|o| *o == c))
                .map_or_else(|| NONE.to_owned(), |i| i.to_string());
            let _ = writeln!(
                out,
                "place {trader} {} {}",
                u8::from(p.given),
                u8::from(p.seen)
            );
            write_grid(&mut out, &p.rug);
        }
        out.push_str(FOOTER);
        out.push('\n');
        out
    }

    /// A voyage read back, or `None` if `text` is not one that can be
    /// carried on with.
    #[must_use]
    pub fn restore(text: &str) -> Option<Self> {
        let mut lines = text.lines().peekable();
        if lines.next()? != HEADER {
            return None;
        }

        let mut words = lines.next()?.split_whitespace();
        (words.next()? == "log").then_some(())?;
        let at = site(&mut words)?;
        let (watch, burden, last) = (next(&mut words)?, next(&mut words)?, next(&mut words)?);

        let mut words = lines.next()?.split_whitespace();
        (words.next()? == "wake").then_some(())?;
        let wake: Vec<Site> = words
            .map(|w| Site::ALL.get(w.parse::<usize>().ok()?).copied())
            .collect::<Option<_>>()?;
        if wake.last() != Some(&at) {
            return None;
        }

        let voyage = match lines.next_if(|l| l.starts_with("voyage ")) {
            Some(line) => Some(read_voyage(at, line)?),
            None => None,
        };

        (lines.next()? == "hold").then_some(())?;
        let mut met = HashSet::new();
        let mut hold = Grid::new(HOLD_SIZE.0, HOLD_SIZE.1);
        let mut places: Vec<Place> = Vec::new();
        loop {
            let mut words = lines.next()?.split_whitespace();
            match words.next()? {
                FOOTER => break,
                "thing" => {
                    let grid = places.last_mut().map_or(&mut hold, |p| &mut p.rug);
                    read_thing(&mut words, grid, &mut met)?;
                }
                "place" => places.push(Place {
                    site: *Site::ALL.get(places.len())?,
                    trader: maybe(&mut words, &Culture::ALL)?,
                    given: flag(&mut words)?,
                    seen: flag(&mut words)?,
                    rug: Grid::new(STOCK_SIZE.0, STOCK_SIZE.1),
                }),
                _ => return None,
            }
        }
        // Places missing, more after the end, or ids that would be handed
        // out twice.
        let whole = places.len() == Site::ALL.len() && lines.next().is_none();
        if !whole || met.iter().any(|id| *id > last) {
            return None;
        }

        let journey = Self {
            hold,
            places,
            at,
            phase: if voyage.is_some() {
                Phase::Sailing
            } else {
                Phase::Camp
            },
            voyage,
            watch,
            burden,
            wake,
            cues: Vec::new(),
            ids: Ids::after(last),
        };
        // A finished voyage has nothing left to carry on with.
        let done = journey.phase == Phase::Camp && at == Site::Tether && journey.walked();
        (!done).then_some(journey)
    }
}

fn read_voyage(from: Site, line: &str) -> Option<Voyage> {
    let mut words = line.split_whitespace();
    words.next()?;
    let to = site(&mut words)?;
    let covered = f32::from_bits(next(&mut words)?);
    let passed = next(&mut words)?;
    if to == from {
        return None;
    }
    let voyage = Voyage::between(from, to);
    let sound = (0.0..=voyage.length).contains(&covered) && passed <= voyage.watches;
    sound.then_some(Voyage {
        covered,
        passed,
        ..voyage
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same voyage read back, checked to say the same.
    fn reread(j: &Journey) -> Journey {
        let text = j.save();
        let back = Journey::restore(&text).expect("its own save reads back");
        assert_eq!(back.save(), text);
        assert_eq!(back.phase(), j.phase());
        assert_eq!(back.circuit(), j.circuit());
        assert_eq!(back.load(), j.load());
        back
    }

    /// A voyage with a bit of everything behind it, moored.
    fn busy() -> Journey {
        let mut j = Journey::new();
        let unread = j.hold().placed().iter().find(|p| !p.item.known);
        if let Some(id) = unread.map(|p| p.item.id) {
            j.appraise(id).unwrap();
        }
        for to in [Site::Hearthring, Site::Leviathan] {
            j.set_sail(to).unwrap();
            while j.phase() == Phase::Sailing {
                j.advance(0.1);
            }
        }
        j
    }

    #[test]
    fn a_voyage_carries_on_as_if_it_had_never_stopped() {
        let mut j = busy();
        let mut back = reread(&j);
        // Long enough to see the reef change hands, which deals out new ids.
        for to in [Site::Lighthouse, Site::SaltFlats, Site::SpadeReef] {
            for k in [&mut j, &mut back] {
                k.set_sail(to).unwrap();
                while k.phase() == Phase::Sailing {
                    k.advance(0.1);
                }
            }
            assert_eq!(back.save(), j.save());
        }
    }

    #[test]
    fn a_save_made_under_sail_is_still_under_sail() {
        let mut j = busy();
        j.set_sail(Site::Fort).unwrap();
        j.advance(0.4);
        assert_eq!(j.phase(), Phase::Sailing);
        let mut back = reread(&j);
        assert_eq!(back.voyage(), j.voyage());
        for k in [&mut j, &mut back] {
            while k.phase() == Phase::Sailing {
                k.advance(0.1);
            }
        }
        assert_eq!(back.save(), j.save());
    }

    #[test]
    fn what_is_out_on_a_pan_comes_back_off_it() {
        let mut j = busy();
        let id = j.hold().placed()[0].item.id;
        j.offer(id).unwrap();
        let back = reread(&j);
        assert_eq!(back.offered().count(), 0);
        assert!(back.find(id).is_some());
    }

    #[test]
    fn a_broken_save_is_refused_and_never_panics() {
        let text = busy().save();
        assert!(Journey::restore("").is_none());
        assert!(Journey::restore(&text.replace(HEADER, "sand-nomad 0")).is_none());
        let lines: Vec<&str> = text.lines().collect();
        for cut in 0..lines.len() {
            let short = lines[..cut].join("\n");
            assert!(Journey::restore(&short).is_none(), "cut at {cut}");
            // Any line twice.
            let twice = [&lines[..=cut], &lines[cut..]].concat().join("\n");
            assert!(Journey::restore(&twice).is_none(), "{}", lines[cut]);
        }
        // Any one character changed: read or refused, never a crash.
        for i in 0..text.len() {
            for c in ["9", "-", " ", "x"] {
                let mut bad = text.clone();
                bad.replace_range(i..=i, c);
                let _ = Journey::restore(&bad);
            }
        }
    }
}
