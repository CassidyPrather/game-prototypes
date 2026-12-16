//! The main menu's own state: which prototype it is pointing at.
//!
//! Pure and macroquad-free, like every simulation here, so the part of the
//! menu that can be wrong is unit-tested and the part that only draws is
//! not. The binary's `menu` module renders whatever this says, and plays
//! the [`sfx`] this module synthesises.

pub mod sfx;

/// One prototype in the collection.
///
/// Adding a toy is adding a variant, a name, and an arm in the binary's
/// `games::load` and `games::emblem` (`docs/NEW_GAME.md` has the rest).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameId {
    /// A journey home whose rules are set by its music.
    Leitmotif,
    /// A trading circuit of a dry ocean, where attachment weighs on you.
    SandNomad,
    /// An ambient game of hauling cargo across the solar system.
    SpaceTrucking,
    /// A day of cooking from a garden, for whoever comes to the hatch.
    KitchenGarden,
    /// A roguelike where you are the amoeba eating its way out of a city.
    Amoeba,
    /// One fire, one night, and nobody to keep it but yourself, again.
    SmallHours,
    /// A tree's leaves, blown home by a few vanes.
    Windfall,
    /// A night shift of lamplighters on an overgrown tram line: wnrpg's
    /// pilot, simultaneous turns on hexes.
    LanternLine,
    /// A hijacking under water, planned and played as pages of a comic.
    ShipInABottle,
}

impl GameId {
    /// Every prototype, in the order the menu lists them, along with the
    /// [`delisted`](Self::delisted) ones it does not.
    pub const ALL: [Self; 9] = [
        Self::Leitmotif,
        Self::SandNomad,
        Self::SpaceTrucking,
        Self::KitchenGarden,
        Self::Amoeba,
        Self::SmallHours,
        Self::Windfall,
        Self::LanternLine,
        Self::ShipInABottle,
    ];

    /// Whether the menu leaves this prototype out until someone goes looking
    /// for it ([`Menu::press`]). Its `?game=<slug>` address still opens it,
    /// which is how its reflection on wirenook.net gets in. The games page
    /// there has the same entries commented out, in its `content/games.md`.
    #[must_use]
    pub const fn delisted(self) -> bool {
        matches!(
            self,
            Self::Leitmotif | Self::KitchenGarden | Self::ShipInABottle
        )
    }

    /// Display name, the one piece of text the menu shows.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Leitmotif => "Leitmotif",
            Self::SandNomad => "Sand Nomad",
            Self::SpaceTrucking => "Space Trucking",
            Self::KitchenGarden => "Kitchen Garden",
            Self::Amoeba => "Amoeba",
            Self::SmallHours => "Small Hours",
            Self::Windfall => "Windfall",
            Self::LanternLine => "Lantern Line",
            Self::ShipInABottle => "Ship in a Bottle",
        }
    }

    /// The prototype's name in a URL, and its crate's: `games/<slug>/`.
    /// `?game=<slug>` on the web build loads that crate's own wasm, and
    /// wirenook.net files each game's reflection under the same slug, so
    /// these never change once published.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Leitmotif => "leitmotif",
            Self::SandNomad => "sand-nomad",
            Self::SpaceTrucking => "space-trucking",
            Self::KitchenGarden => "kitchen-garden",
            Self::Amoeba => "amoeba",
            Self::SmallHours => "small-hours",
            Self::Windfall => "windfall",
            Self::LanternLine => "lantern-line",
            Self::ShipInABottle => "ship-in-a-bottle",
        }
    }
}

/// Presses in a row against an end of the carousel that bring the delisted
/// prototypes in. More than anyone spends finding out that it is the end.
pub const MASHES: u8 = 5;

/// An end of the carousel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    First,
    Last,
}

/// What a [`Menu::press`] came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The pointer moved.
    Moved,
    /// The pointer is at that end already.
    Blocked,
    /// The delisted prototypes joined the carousel at that end, and the
    /// pointer moved onto the nearest. `ahead` of them came in before
    /// everything else, so that is how far every other entry has shifted.
    Revealed { ahead: usize },
}

/// Where the menu is pointing, and what there is to point at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Menu {
    index: usize,
    /// Presses in a row against the end the pointer is at.
    mashed: u8,
    /// The end the delisted prototypes were let in at, once they have been.
    revealed: Option<End>,
}

impl Menu {
    /// A menu pointing at the first prototype.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            index: 0,
            mashed: 0,
            revealed: None,
        }
    }

    /// The prototypes on the carousel, first to last: [`GameId::ALL`]'s
    /// order, with the delisted ones absent or together at one end.
    pub fn entries(self) -> impl Iterator<Item = GameId> {
        let delisted_at = move |end| {
            GameId::ALL
                .into_iter()
                .filter(move |id| id.delisted() && self.revealed == Some(end))
        };
        delisted_at(End::First)
            .chain(GameId::ALL.into_iter().filter(|id| !id.delisted()))
            .chain(delisted_at(End::Last))
    }

    /// How many prototypes there are to choose between.
    #[must_use]
    pub fn count(self) -> usize {
        self.entries().count()
    }

    /// Position of the pointer, for the renderer.
    #[must_use]
    pub const fn index(self) -> usize {
        self.index
    }

    /// The prototype under the pointer.
    #[must_use]
    pub fn selected(self) -> GameId {
        // The index never leaves the list, so the fallback is never taken.
        self.entries().nth(self.index).unwrap_or(GameId::ALL[0])
    }

    /// Move the pointer one entry along, `forward` or back, stopping at the
    /// ends. Says whether it moved.
    pub fn step(&mut self, forward: bool) -> bool {
        let to = if forward {
            Some(self.index + 1).filter(|&index| index < self.count())
        } else {
            self.index.checked_sub(1)
        };
        if let Some(index) = to {
            self.index = index;
            self.mashed = 0;
        }
        to.is_some()
    }

    /// [`step`](Self::step), for a key press. Pressing on against an end
    /// [`MASHES`] times in a row lets the delisted prototypes in there.
    pub fn press(&mut self, forward: bool) -> Step {
        if self.step(forward) {
            return Step::Moved;
        }
        if self.revealed.is_some() {
            return Step::Blocked;
        }
        self.mashed += 1;
        if self.mashed < MASHES {
            return Step::Blocked;
        }
        let listed = self.count();
        self.revealed = Some(if forward { End::Last } else { End::First });
        let ahead = if forward { 0 } else { self.count() - listed };
        self.index += ahead;
        self.step(forward);
        Step::Revealed { ahead }
    }

    /// Point at `index`, ignoring one that is past the end. The renderer
    /// calls this when a window is clicked.
    pub fn point_at(&mut self, index: usize) {
        if index < self.count() {
            self.index = index;
            self.mashed = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every prototype on the carousel, walked from the first to the last.
    fn walk(mut menu: Menu) -> Vec<GameId> {
        while menu.step(false) {}
        let mut seen = vec![menu.selected()];
        while menu.step(true) {
            seen.push(menu.selected());
        }
        seen
    }

    /// A menu pressed against one end until something gives, and what did.
    fn mash(forward: bool) -> (Menu, Step) {
        let mut menu = Menu::new();
        while menu.step(forward) {}
        for press in 1..MASHES {
            assert_eq!(menu.press(forward), Step::Blocked, "press {press}");
        }
        let step = menu.press(forward);
        (menu, step)
    }

    #[test]
    fn a_new_menu_lists_everything_but_the_delisted() {
        let menu = Menu::new();
        assert_eq!(menu, Menu::default());
        let seen = walk(menu);
        for id in GameId::ALL {
            assert_eq!(seen.contains(&id), !id.delisted(), "{id:?}");
        }
        assert_eq!(menu.selected(), seen[0]);
    }

    #[test]
    fn mashing_either_end_lets_the_delisted_in_there() {
        for forward in [false, true] {
            let mut end = Menu::new();
            while end.step(forward) {}
            let (menu, step) = mash(forward);
            let Step::Revealed { ahead } = step else {
                panic!("mashing came to {step:?}");
            };
            assert!(menu.selected().delisted(), "on {:?}", menu.selected());

            // One step back is the window that was at the end, shifted by
            // exactly what the renderer was told.
            let mut back = menu;
            assert!(back.step(!forward));
            assert_eq!(back.selected(), end.selected());
            assert_eq!(back.index(), end.index() + ahead);

            let seen = walk(menu);
            assert_eq!(seen.len(), GameId::ALL.len());
            for id in GameId::ALL {
                assert!(seen.contains(&id), "{id:?} is still missing");
            }
        }
    }

    #[test]
    fn presses_against_an_end_only_count_in_a_row() {
        let mut menu = Menu::new();
        for _ in 0..3 {
            for _ in 1..MASHES {
                assert_eq!(menu.press(false), Step::Blocked);
            }
            assert_eq!(menu.press(true), Step::Moved);
            assert_eq!(menu.press(false), Step::Moved);
        }
    }

    #[test]
    fn stepping_without_pressing_never_lets_the_delisted_in() {
        let mut menu = Menu::new();
        for _ in 0..100 {
            assert!(!menu.step(false));
        }
        assert_eq!(menu, Menu::new());
    }

    #[test]
    fn pointing_off_the_carousel_is_ignored() {
        let mut menu = Menu::new();
        menu.point_at(menu.count() - 1);
        let last = menu;
        menu.point_at(menu.count());
        menu.point_at(usize::MAX);
        assert_eq!(menu, last);
    }

    /// The page decides which wasm to load from its own table, so a slug it
    /// has never heard of would quietly open the menu instead.
    #[test]
    fn the_page_loads_a_crate_for_every_slug() {
        let page = include_str!("../web/index.html");
        for id in GameId::ALL {
            let slug = id.slug();
            let row = format!("\"{slug}\": \"");
            assert_eq!(page.matches(&row).count(), 1, "{slug} in web/index.html");
            let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("games")
                .join(slug)
                .join("Cargo.toml");
            assert!(manifest.is_file(), "no crate at games/{slug}");
        }
    }

    #[test]
    fn names_are_there_and_slugs_are_url_safe() {
        for id in GameId::ALL {
            assert!(!id.name().is_empty(), "{id:?} has no name");
            assert!(
                id.slug()
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '-'),
                "{id:?}'s slug needs escaping"
            );
        }
    }
}
