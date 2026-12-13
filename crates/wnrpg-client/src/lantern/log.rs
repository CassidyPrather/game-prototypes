//! The round in words: a plain log of what the player witnessed, for
//! anyone who would rather read than watch, or who missed something.

use wnrpg_lantern::action::Action;
use wnrpg_lantern::event::{Beat, Bump, Hurt};
use wnrpg_lantern::map::Stop;
use wnrpg_lantern::run::View;
use wnrpg_lantern::story::Line;
use wnrpg_lantern::token::{Kind, Mood, TokenId};

fn name(view: &View, id: TokenId, kinds: &impl Fn(TokenId) -> Option<Kind>) -> String {
    let k = view.token(id).map(|t| t.kind).or_else(|| kinds(id));
    match k {
        Some(Kind::Lamplighter | Kind::Hauler | Kind::Surveyor) => {
            format!("the {}", k.map_or("", |k| k.name()))
        }
        Some(Kind::Tram) => "the tram".to_owned(),
        Some(k) => format!("a {}", k.name().to_lowercase()),
        None => "someone".to_owned(),
    }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}

/// A sentence for a beat, if it deserves one.
#[must_use]
pub fn line(view: &View, b: &Beat, kinds: &impl Fn(TokenId) -> Option<Kind>) -> Option<String> {
    let n = |id| name(view, id, kinds);
    let s = match b {
        Beat::Tick(t) => format!("- tick {} -", t + 1),
        Beat::Bumped { id, why, .. } => match why {
            Bump::Clash => format!(
                "{} clashed with someone stepping into the same cell, and stopped.",
                n(*id)
            ),
            Bump::Swap => format!(
                "{} tried to trade places with someone, and stopped.",
                n(*id)
            ),
            Bump::Occupied => format!(
                "{} walked into someone who stayed put, and stopped.",
                n(*id)
            ),
            Bump::Wall => format!("{} could not go that way, and stopped.", n(*id)),
            Bump::Tram => format!("{} stepped back from the tram.", n(*id)),
        },
        Beat::Rammed { victim, .. } => format!("The tram hit {} and threw them aside.", n(*victim)),
        Beat::Halted { .. } => "The tram stopped against something on the rails.".to_owned(),
        Beat::Loaded { id, .. } => format!("{} put a crate on the tram.", n(*id)),
        Beat::Delivered { crates, stop, .. } => format!(
            "The tram left {crates} crate{} {}.",
            if *crates == 1 { "" } else { "s" },
            match stop {
                Stop::Depot => "at the depot",
                Stop::Camp => "with the scrappers",
            }
        ),
        Beat::Rang { .. } => "The night bell rang out over everything.".to_owned(),
        Beat::Looked { id, .. } => format!("{} looked out into the dark.", n(*id)),
        Beat::Pushed { id, path, end, .. } => {
            let how = match end {
                Some(_) => " into something",
                None => "",
            };
            format!(
                "{} was shoved {} cell{}{how}.",
                n(*id),
                path.len(),
                if path.len() == 1 { "" } else { "s" }
            )
        }
        Beat::Hurt { id, hp, cause, .. } => {
            let why = match cause {
                Hurt::Bump => "in the collision",
                Hurt::Fall => "falling",
                Hurt::Fire => "by fire",
                Hurt::Tram => "by the tram",
                Hurt::Pinched => "caught between two shoves",
            };
            format!("{} was hurt {why} ({hp} left).", n(*id))
        }
        Beat::Down { id, .. } => format!("{} is down. Rally them from beside.", n(*id)),
        Beat::Gone {
            kind: Kind::Moth, ..
        } => "A moth burnt up.".to_owned(),
        Beat::Gone { .. } => "A scrapper limped home.".to_owned(),
        Beat::Staggered { id, lost, .. } => format!(
            "{} was staggered and lost {lost} planned step{}.",
            n(*id),
            if *lost == 1 { "" } else { "s" }
        ),
        Beat::Engaged { id, .. } => format!(
            "{} came face to face with an enemy and stopped moving.",
            n(*id)
        ),
        Beat::Fizzled { id, action, .. } => format!(
            "{}'s {} came to nothing.",
            cap(&n(*id)),
            action.name().to_lowercase()
        ),
        Beat::Acted {
            id,
            action: Action::Watch,
            ..
        } => format!("{} kept watch.", n(*id)),
        Beat::Lit { .. } => "A lantern was lit.".to_owned(),
        Beat::Dimmed { fuel: 0, .. } => "A lantern went dark.".to_owned(),
        Beat::Dimmed { fuel, .. } => format!("A lantern dimmed ({fuel} left)."),
        Beat::Ignited { .. } => "Briar caught fire.".to_owned(),
        Beat::BurntOut {
            crate_lost: true, ..
        } => "The fire took a crate with the briar.".to_owned(),
        Beat::Grew { .. } => "Briar grew into the dark.".to_owned(),
        Beat::Cleared { .. } => "Briar was cleared.".to_owned(),
        Beat::Lifted { id, .. } => format!("{} picked up a crate.", n(*id)),
        Beat::Dropped { id, home: true, .. } => format!("{} brought a crate home.", n(*id)),
        Beat::Dropped { id, .. } => format!("{} set a crate down.", n(*id)),
        Beat::Given { from, .. } => format!("{} gave a crate to a scrapper.", n(*from)),
        Beat::Stashed { .. } => "A scrapper stashed a crate at camp.".to_owned(),
        Beat::Grabbed {
            victim: Some(v), ..
        } => format!("A scrapper snatched {}'s crate.", n(*v)),
        Beat::Woke { id, .. } => format!("{} woke.", n(*id)),
        Beat::Rallied { id, .. } => format!("{} is back on their feet.", n(*id)),
        Beat::Switched { .. } => "A switch was thrown.".to_owned(),
        Beat::Whistled { .. } => "A whistle rang out.".to_owned(),
        Beat::WatchSprung { target, .. } => format!("A watcher shoved back {}.", n(*target)),
        Beat::Arrived {
            kind: Kind::Moth, ..
        } => "A moth came out of the dark.".to_owned(),
        Beat::Arrived { .. } => "A scrapper came out of camp.".to_owned(),
        Beat::Turned {
            mood: Mood::Friendly,
            ..
        } => "A scrapper warmed to the crew.".to_owned(),
        Beat::Turned {
            mood: Mood::Hostile,
            ..
        } => "A scrapper holds a grudge now.".to_owned(),
        Beat::Heard { .. } => "Something happened out in the dark.".to_owned(),
        Beat::Mark { line, tier } => format!("A mark: {} {}.", name_of(*line), tier + 1),
        Beat::Storm { .. } => "The round ends, and the night grows wilder.".to_owned(),
        _ => return None,
    };
    Some(cap(&s))
}

const fn name_of(line: Line) -> &'static str {
    line.name()
}
