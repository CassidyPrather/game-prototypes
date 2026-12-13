//! The interface around the map: the night's gauge, the posted
//! aspiration, the timeline of everyone's ticks, the buttons, and the
//! cards that open over it all (settings, the log, the night's end).
//!
//! Pictures before words. Rounds are pips, the aspiration is an icon, a
//! short name and pips, crew are their own sprites, steps are arrows and
//! icons. Sentences live in hover cards, for whoever wants them.
//!
//! [`layout`] is the one source of rectangles: drawing and hit-testing
//! both read it, so what is drawn is what is clicked.

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, vec2};
use wnrpg_core::plan::Step;
use wnrpg_lantern::run::{ROUNDS, TICKS};
use wnrpg_lantern::story::Line;
use wnrpg_lantern::token::{Kind, TokenId};

use super::art::{self, icon, ink};
use super::demo::{self, Demo};
use super::lessons::Anchor;
use super::overlay::{action_colour, action_icon, badge, badge_scaled};
use super::status::{self, Status};
use super::{LanternLine, Panel};
use crate::kit::chrome::{frame_lines, hex_pip, sparkle};
use crate::kit::palette::{
    BANANA, CYAN, DANGER, ICE, INK, LAVENDER, MAGENTA, NIGHT, ORANGE, VIOLET, alpha, mix,
};
use crate::kit::pixel::{PLAIN, Rows, rect};
use crate::kit::text::{Align, CAP, line_height};

/// Every rectangle on the interface, in canvas pixels.
pub mod layout {
    use macroquad::math::Rect;

    /// The window the map is seen through.
    pub const MAP: Rect = Rect {
        x: 0.0,
        y: 28.0,
        w: 400.0,
        h: 206.0,
    };

    pub const GAUGE: Rect = Rect {
        x: 4.0,
        y: 4.0,
        w: 101.0,
        h: 17.0,
    };
    pub const ASPIRE: Rect = Rect {
        x: 286.0,
        y: 4.0,
        w: 110.0,
        h: 27.0,
    };
    pub const TOOLS_Y: f32 = 24.0;
    pub const TOOL: f32 = 15.0;

    pub const TIMELINE: Rect = Rect {
        x: 4.0,
        y: 236.0,
        w: 298.0,
        h: 60.0,
    };
    pub const ROW_H: f32 = 15.0;
    pub const ROW_Y: f32 = 249.0;
    pub const COL_X: f32 = 80.0;
    pub const COL_W: f32 = 54.0;

    pub const GO: Rect = Rect {
        x: 306.0,
        y: 236.0,
        w: 90.0,
        h: 32.0,
    };
    pub const UNDO: Rect = Rect {
        x: 306.0,
        y: 272.0,
        w: 28.0,
        h: 24.0,
    };
    pub const WAIT: Rect = Rect {
        x: 337.0,
        y: 272.0,
        w: 28.0,
        h: 24.0,
    };
    pub const CLEAR: Rect = Rect {
        x: 368.0,
        y: 272.0,
        w: 28.0,
        h: 24.0,
    };

    pub const CARD: Rect = Rect {
        x: 80.0,
        y: 46.0,
        w: 240.0,
        h: 176.0,
    };
}

/// Something on the interface that can be pressed, or only pointed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    TurnLeft,
    TurnRight,
    /// Pull back to see the whole island, or come in close.
    Zoom,
    Settings,
    Log,
    Go,
    Undo,
    Wait,
    Clear,
    /// A crew member's row in the timeline.
    Row(usize),
    /// A row of the settings card.
    Setting(usize),
    /// The night's end: go again.
    Again,
    /// The night's end: go again with telegraphs flipped.
    AgainFlipped,
    /// Close a card.
    Close,
    /// Dismiss the onboarding note.
    Lesson,
    /// The round gauge (hover only).
    Gauge,
    /// The posted aspiration (hover only).
    Aspiration,
    /// One of a crew member's status chips (hover only): row, chip.
    Status(usize, usize),
    /// Show every detail on the map and the interface.
    Details,
}

/// A hover card: a name, what is true of the thing, and a looping demo
/// of what it does. No sentences.
#[derive(Clone, Debug)]
pub struct Card {
    pub title: String,
    pub colour: Color,
    pub statuses: Vec<Status>,
    pub demo: Option<Demo>,
    /// Pictured lines under the title: what someone can do, what there is
    /// to do.
    pub rows: Vec<(Rows, Color, String)>,
}

impl Card {
    #[must_use]
    pub fn text(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            colour: ICE,
            statuses: Vec::new(),
            demo: None,
            rows: Vec::new(),
        }
    }
}

impl Button {
    /// What it is, for the hover card.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TurnLeft | Self::TurnRight => "Turn the map (Q, E)",
            Self::Zoom => "Zoom (M, wheel)",
            Self::Settings => "Settings (O)",
            Self::Log => "Log (L)",
            Self::Go => "Go (Space)",
            Self::Undo => "Undo (Backspace, right click)",
            Self::Wait => "Wait a tick (X)",
            Self::Clear => "Clear (C)",
            Self::Again => "Enter",
            Self::Row(_)
            | Self::Setting(_)
            | Self::Close
            | Self::Lesson
            | Self::AgainFlipped
            | Self::Gauge
            | Self::Aspiration
            | Self::Status(..) => "",
            Self::Details => "Details (Alt)",
        }
    }
}

/// Settings rows, in order.
pub const SETTINGS: [&str; 7] = [
    "Foresight",
    "Playback speed",
    "Reduced motion",
    "Large text",
    "Hints",
    "Sound",
    "GM eye",
];

fn tool_rect(i: usize) -> Rect {
    Rect::new(
        4.0 + i as f32 * (layout::TOOL + 2.0),
        layout::TOOLS_Y,
        layout::TOOL,
        layout::TOOL - 2.0,
    )
}

fn row_rect(i: usize) -> Rect {
    Rect::new(
        layout::TIMELINE.x + 3.0,
        layout::ROW_Y + i as f32 * layout::ROW_H,
        layout::TIMELINE.w - 6.0,
        layout::ROW_H - 1.0,
    )
}

/// A crew row's cell for one tick.
fn tick_rect(row: usize, tick: u8) -> Rect {
    let r = row_rect(row);
    let x = layout::COL_X + f32::from(tick) * layout::COL_W;
    Rect::new(x + 2.0, r.y + 1.0, layout::COL_W - 4.0, r.h - 3.0)
}

/// A crew row's status chip.
fn chip_rect(row: usize, j: usize) -> Rect {
    let r = row_rect(row);
    Rect::new(r.x + 20.0 + j as f32 * 11.0, r.y + 2.0, 9.0, 9.0)
}

fn setting_rect(i: usize) -> Rect {
    Rect::new(
        layout::CARD.x + 10.0,
        layout::CARD.y + 26.0 + i as f32 * 16.0,
        layout::CARD.w - 20.0,
        14.0,
    )
}

/// The night's-end card's width; its height follows what it has to say.
const SUMMARY_W: f32 = 220.0;
const CLOSE: Rect = Rect {
    x: 302.0,
    y: 50.0,
    w: 13.0,
    h: 12.0,
};

/// A baseline that centres a line of scale-`s` capitals in a box.
fn mid(r: Rect, s: u8) -> f32 {
    (r.y + (r.h + CAP * f32::from(s)) / 2.0).floor()
}

impl LanternLine {
    /// The button under a canvas point.
    #[must_use]
    pub(super) fn button_at(&self, p: Vec2) -> Option<Button> {
        let finished = self.view.finished && self.stage.is_none();
        if finished {
            let (_, again, flip) = self.summary_layout();
            if again.contains(p) {
                return Some(Button::Again);
            }
            if flip.contains(p) {
                return Some(Button::AgainFlipped);
            }
        }
        match self.panel {
            Panel::Settings => {
                if CLOSE.contains(p) {
                    return Some(Button::Close);
                }
                return (0..SETTINGS.len())
                    .find(|i| setting_rect(*i).contains(p))
                    .map(Button::Setting);
            }
            Panel::Log => {
                if CLOSE.contains(p) || layout::CARD.contains(p) {
                    return Some(Button::Close);
                }
            }
            Panel::None => {}
        }
        if !self.details && self.menu.is_none() && self.lesson_rect().is_some_and(|r| r.contains(p))
        {
            return Some(Button::Lesson);
        }
        let tools = [
            Button::TurnLeft,
            Button::TurnRight,
            Button::Zoom,
            Button::Details,
            Button::Settings,
            Button::Log,
        ];
        for (i, b) in tools.into_iter().enumerate() {
            if tool_rect(i).contains(p) {
                return Some(b);
            }
        }
        if layout::GAUGE.contains(p) {
            return Some(Button::Gauge);
        }
        if layout::ASPIRE.contains(p) {
            return Some(Button::Aspiration);
        }
        if finished {
            return None;
        }
        for (r, b) in [
            (layout::GO, Button::Go),
            (layout::UNDO, Button::Undo),
            (layout::WAIT, Button::Wait),
            (layout::CLEAR, Button::Clear),
        ] {
            if r.contains(p) {
                return Some(b);
            }
        }
        for (i, id) in self.crew_ids().iter().enumerate() {
            if let Some(t) = self.view.token(*id) {
                for j in 0..status::of(t).len() {
                    if chip_rect(i, j).contains(p) {
                        return Some(Button::Status(i, j));
                    }
                }
            }
        }
        (0..self.crew_ids().len())
            .find(|i| row_rect(*i).contains(p))
            .map(Button::Row)
    }

    /// The card for pointing at a button.
    pub(super) fn button_card(&self, b: Button) -> Option<Card> {
        if b == Button::Aspiration {
            // Everything the night counts, and how far along each is.
            let ledger = &self.view.ledger;
            let mut c = Card::text(match ledger.posted() {
                Some((line, target)) => format!("{}.", line.aspiration(target)),
                None => "Do any of these.".to_owned(),
            });
            c.rows = Line::ALL
                .into_iter()
                .map(|line| {
                    let have = ledger.progress[line.index()];
                    let of = ledger
                        .target(line)
                        .map_or_else(String::new, |t| format!("/{t}"));
                    (
                        line_icon(line),
                        line_colour(line),
                        format!("{} {have}{of}", line.calling()),
                    )
                })
                .collect();
            return Some(c);
        }
        if let Button::Row(i) = b {
            let id = *self.crew_ids().get(i)?;
            let t = self.view.token(id)?;
            let mut c = Card::text(t.kind.name());
            c.colour = art::crew_colour(super::world::crew_index(t.kind));
            c.rows = trade(t.kind);
            if t.active() {
                let steps = self.draft.moves_left(&self.view, id);
                c.rows.push((
                    icon::STEP,
                    ICE,
                    format!("{steps} step{} left", if steps == 1 { "" } else { "s" }),
                ));
                c.rows.push(if self.draft.can_act(id) {
                    (icon::STAR, BANANA, "1 action left".to_owned())
                } else {
                    (icon::STAR, LAVENDER, "Action spent".to_owned())
                });
            }
            return Some(c);
        }
        if let Button::Status(row, j) = b {
            let st = *status::of(self.view.token(*self.crew_ids().get(row)?)?).get(j)?;
            let mut c = Card::text(st.name());
            c.colour = st.colour();
            return Some(c);
        }
        self.button_text(b).map(Card::text)
    }

    /// Words for pointing at a button that has more to say than a label.
    pub(super) fn button_text(&self, b: Button) -> Option<String> {
        if b == Button::Gauge {
            return Some(match ROUNDS.saturating_sub(self.view.round) {
                0 => "Last round, then dawn".to_owned(),
                n => format!("{} rounds until dawn", n + 1),
            });
        }
        let l = b.label();
        (!l.is_empty()).then(|| l.to_owned())
    }

    /// The canvas point the ledger sits at, for stars to fly to.
    #[must_use]
    pub(super) const fn ledger_point() -> Vec2 {
        vec2(layout::ASPIRE.x + 11.0, layout::ASPIRE.y + 13.0)
    }

    pub(super) fn draw_hud(&self) {
        let clock = self.clock;
        self.draw_gauge();
        self.draw_aspiration();
        let tools = [
            (Button::TurnLeft, icon::TURN_L),
            (Button::TurnRight, icon::TURN_R),
            (Button::Zoom, icon::ZOOM),
            (Button::Details, icon::EYE),
            (Button::Settings, icon::GEAR),
            (Button::Log, icon::LOG),
        ];
        for (i, (b, rows)) in tools.into_iter().enumerate() {
            let r = tool_rect(i);
            let on = b == Button::Details && self.details;
            self.chrome
                .button(r, LAVENDER, self.hover_button == Some(b), on, true, clock);
            badge(
                &self.sprites,
                rows,
                vec2(r.x + r.w / 2.0, r.y + r.h / 2.0 - 0.5),
                ICE,
                false,
            );
        }
        self.draw_timeline();
        self.draw_buttons();
    }

    fn draw_gauge(&self) {
        let r = layout::GAUGE;
        self.chrome.panel(r, ORANGE, self.clock);
        let round = self.view.round.min(ROUNDS);
        for i in 1..=ROUNDS {
            let c = vec2(r.x + 9.0 + f32::from(i - 1) * 9.0, r.y + 9.0);
            let now = i == round && !self.view.finished;
            let past = i < round || self.view.finished;
            let colour = if now {
                mix(ORANGE, BANANA, 0.5 + 0.5 * (self.clock * 3.0).sin())
            } else if past {
                VIOLET
            } else {
                alpha(LAVENDER, 0.6)
            };
            hex_pip(c, if now { 4.0 } else { 3.0 }, past || now, colour);
            // Every third round the night worsens.
            if i % 3 == 0 {
                rect(
                    c.x - 1.0,
                    r.y + r.h - 3.0,
                    3.0,
                    1.0,
                    alpha(MAGENTA, if round >= i { 0.9 } else { 0.35 }),
                );
            }
        }
        // What it is counting to.
        self.sprites.draw(
            art::DAWN,
            5,
            |c| ink(c, ORANGE),
            vec2(r.x + r.w - 10.0, r.y + r.h - 4.0),
            PLAIN,
            false,
        );
    }

    /// What there is to do: all four lines until the player has leaned
    /// toward one, and then what the night is asking for.
    fn draw_aspiration(&self) {
        let ledger = &self.view.ledger;
        let r = layout::ASPIRE;
        let Some((line, target)) = ledger.posted() else {
            self.chrome.panel(r, ICE, self.clock);
            for (i, line) in Line::ALL.into_iter().enumerate() {
                let x = r.x + 14.0 + i as f32 * 27.0;
                badge(
                    &self.sprites,
                    line_icon(line),
                    vec2(x, r.y + 9.0),
                    line_colour(line),
                    false,
                );
                let have = ledger.progress[line.index()];
                let of = ledger.target(line).unwrap_or(have);
                self.text.put(
                    &format!("{have}/{of}"),
                    vec2(x + 1.0, r.y + 22.0),
                    1,
                    mix(ICE, line_colour(line), 0.3),
                    Align::Centre,
                );
            }
            return;
        };
        let colour = line_colour(line);
        self.chrome.panel(r, colour, self.clock);
        badge(
            &self.sprites,
            line_icon(line),
            vec2(r.x + 11.0, r.y + 13.0),
            colour,
            true,
        );
        self.text.put(
            line.short(),
            vec2(r.x + 22.0, r.y + 14.0),
            1,
            mix(ICE, colour, 0.2),
            Align::Left,
        );
        let have = ledger.progress[line.index()];
        for i in 0..target {
            hex_pip(
                vec2(r.x + 25.0 + f32::from(i) * 7.0, r.y + 20.0),
                2.5,
                i < have,
                colour,
            );
        }
        // Marks earned, as stars along the bottom edge.
        for i in 0..ledger.marks.len().min(10) {
            sparkle(
                vec2(r.x + r.w - 7.0 - i as f32 * 7.0, r.y + 20.0),
                2.0,
                BANANA,
            );
        }
    }

    fn draw_timeline(&self) {
        let r = layout::TIMELINE;
        self.chrome.panel(r, CYAN, self.clock);
        for k in 0..TICKS {
            let x = layout::COL_X + f32::from(k) * layout::COL_W;
            self.text.put(
                &format!("{}", k + 1),
                vec2(x + layout::COL_W / 2.0, r.y + 12.0),
                1,
                alpha(LAVENDER, 0.7),
                Align::Centre,
            );
            rect(x, r.y + 6.0, 1.0, r.h - 10.0, alpha(VIOLET, 0.6));
        }
        // The tick being played lights its whole column.
        if let Some(stage) = &self.stage {
            let x = layout::COL_X + stage.playhead() * layout::COL_W;
            let col = (stage.playhead().floor() as u8).min(TICKS - 1);
            let cx = layout::COL_X + f32::from(col) * layout::COL_W;
            rect(
                cx + 1.0,
                r.y + 5.0,
                layout::COL_W - 1.0,
                r.h - 9.0,
                alpha(BANANA, 0.07),
            );
            rect(x, r.y + 5.0, 1.0, r.h - 8.0, BANANA);
            sparkle(vec2(x, r.y + 5.0), 2.0, BANANA);
        }
        for (i, id) in self.crew_ids().iter().enumerate() {
            let Some(t) = self.view.token(*id) else {
                continue;
            };
            let row = row_rect(i);
            let colour = art::crew_colour(super::world::crew_index(t.kind));
            if self.selected == Some(*id) {
                rect(row.x, row.y, row.w, row.h, alpha(colour, 0.14));
                frame_lines(row.x, row.y, row.w, row.h, alpha(colour, 0.6));
            }
            self.portrait(t, vec2(row.x + 9.0, row.y + row.h + 1.0));
            for (j, st) in status::of(t).into_iter().enumerate() {
                self.chip(
                    chip_rect(i, j),
                    st,
                    self.hover_button == Some(Button::Status(i, j)),
                );
            }
            if t.active() && self.stage.is_none() {
                self.draw_budget(*id, row, colour);
            }
            let plan = self.draft.plan(*id);
            for k in 0..TICKS {
                let cell = tick_rect(i, k);
                let c = vec2(cell.x + cell.w / 2.0, cell.y + cell.h / 2.0);
                let cut = self
                    .stage
                    .as_ref()
                    .and_then(|s| s.cut.get(id))
                    .is_some_and(|tk| k > *tk);
                let a = if cut { 0.25 } else { 1.0 };
                match plan.at(k) {
                    Some(Step::Move(d)) => {
                        let dir = self.cam.screen_dir(*d);
                        rect(cell.x, cell.y, cell.w, cell.h, alpha(colour, 0.12 * a));
                        let tip = c + dir * 5.0;
                        let side = vec2(-dir.y, dir.x);
                        crate::kit::pixel::line(c - dir * 5.0, tip, alpha(colour, a));
                        crate::kit::pixel::line(
                            tip,
                            tip - dir * 3.0 + side * 2.5,
                            alpha(colour, a),
                        );
                        crate::kit::pixel::line(
                            tip,
                            tip - dir * 3.0 - side * 2.5,
                            alpha(colour, a),
                        );
                    }
                    Some(Step::Act(act)) => {
                        rect(
                            cell.x,
                            cell.y,
                            cell.w,
                            cell.h,
                            alpha(action_colour(*act), 0.18 * a),
                        );
                        badge(
                            &self.sprites,
                            action_icon(*act),
                            c,
                            alpha(action_colour(*act), a),
                            false,
                        );
                    }
                    Some(Step::Wait) => badge(
                        &self.sprites,
                        icon::WAIT,
                        c,
                        alpha(LAVENDER, 0.9 * a),
                        false,
                    ),
                    None => crate::kit::pixel::dot(c, alpha(LAVENDER, 0.4)),
                }
                if cut {
                    crate::kit::pixel::line(
                        vec2(cell.x + 2.0, cell.y + cell.h - 2.0),
                        vec2(cell.x + cell.w - 2.0, cell.y + 2.0),
                        alpha(DANGER, 0.7),
                    );
                }
            }
        }
    }

    /// What is left of someone's round: a dot for each step, and a star for
    /// the one action, which goes hollow once it is spent.
    fn draw_budget(&self, id: TokenId, row: Rect, colour: Color) {
        let Some(t) = self.view.token(id) else { return };
        let left = self.draft.moves_left(&self.view, id);
        let x = layout::COL_X - 5.0;
        for k in 0..t.moves() {
            let y = row.y + row.h - 4.0 - f32::from(k) * 4.0;
            let lit = k < left;
            rect(
                x,
                y,
                2.0,
                2.0,
                if lit { colour } else { alpha(LAVENDER, 0.3) },
            );
        }
        let c = vec2(x - 7.0, row.y + row.h / 2.0);
        if self.draft.can_act(id) {
            sparkle(c, 3.0, BANANA);
            hex_pip(c, 1.5, true, BANANA);
        } else {
            hex_pip(c, 2.0, false, alpha(LAVENDER, 0.35));
        }
    }

    /// A crew member's own sprite, standing on `foot`, dimmed and marked
    /// when asleep or down.
    fn portrait(&self, t: &wnrpg_lantern::token::Token, foot: Vec2) {
        let colour = art::crew_colour(super::world::crew_index(t.kind));
        let rows = match t.kind {
            Kind::Hauler => art::HAULER,
            Kind::Surveyor => art::SURVEYOR,
            _ => art::LAMPLIGHTER,
        };
        let id = 1000
            + (colour.r * 255.0) as u64 * 65536
            + (colour.g * 255.0) as u64 * 256
            + (colour.b * 255.0) as u64;
        let tint = if t.active() {
            PLAIN
        } else {
            Color::new(0.5, 0.5, 0.75, 1.0)
        };
        self.sprites
            .draw(rows, id, |c| ink(c, colour), foot, tint, false);
    }

    /// One status chip: a framed icon, with its count if it has one.
    pub(super) fn chip(&self, r: Rect, st: Status, hot: bool) {
        rect(r.x, r.y, r.w, r.h, alpha(INK, 0.9));
        frame_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            alpha(
                if hot { ICE } else { st.colour() },
                if hot { 1.0 } else { 0.7 },
            ),
        );
        badge(
            &self.sprites,
            st.icon(),
            vec2(r.x + r.w / 2.0, r.y + r.h / 2.0 - 0.5),
            st.colour(),
            false,
        );
        if let Some(n) = st.count() {
            self.text.put(
                &format!("{n}"),
                vec2(r.x + r.w - 1.0, r.y + r.h + 2.0),
                1,
                ICE,
                Align::Left,
            );
        }
    }

    fn draw_buttons(&self) {
        let clock = self.clock;
        let playing = self.stage.is_some();
        if self.view.finished && !playing {
            return;
        }
        let planned = self.draft.any();
        let go = layout::GO;
        self.chrome.button(
            go,
            ORANGE,
            self.hover_button == Some(Button::Go),
            planned && !playing,
            true,
            clock,
        );
        // While a round plays, the same button skips it.
        let (glyph, colour) = if playing {
            (icon::SKIP, alpha(LAVENDER, 0.8))
        } else {
            (icon::PLAY, BANANA)
        };
        badge_scaled(
            &self.sprites,
            glyph,
            vec2(go.x + go.w / 2.0, go.y + go.h / 2.0),
            colour,
            3,
        );
        if !playing && !self.hazards.is_empty() {
            super::overlay::hazard(vec2(go.x + go.w - 8.0, go.y + 8.0), clock);
        }
        let sel = self.selected.is_some() && !playing;
        for (r, b, rows) in [
            (layout::UNDO, Button::Undo, icon::UNDO),
            (layout::WAIT, Button::Wait, icon::WAIT),
            (layout::CLEAR, Button::Clear, icon::WIPE),
        ] {
            self.chrome
                .button(r, LAVENDER, self.hover_button == Some(b), false, sel, clock);
            badge(
                &self.sprites,
                rows,
                vec2(r.x + r.w / 2.0, r.y + r.h / 2.0 - 0.5),
                if sel { ICE } else { alpha(LAVENDER, 0.4) },
                false,
            );
        }
    }

    /// Where the onboarding note's point is, on the canvas.
    pub(super) fn lesson_point(&self) -> Option<Vec2> {
        let (_, anchor) = self.lessons.current?;
        let board = self.scene_board();
        let cell = |h: wnrpg_core::Hex| self.cam.cell(h, f32::from(board.at(h).height));
        Some(match anchor {
            Anchor::Cell(h) => cell(h),
            Anchor::Token(id) => cell(self.view.token(id)?.at) + vec2(0.0, -14.0),
            Anchor::Go => vec2(layout::GO.x + layout::GO.w / 2.0, layout::GO.y),
            Anchor::Aspiration => vec2(
                layout::ASPIRE.x + layout::ASPIRE.w / 2.0,
                layout::ASPIRE.y + layout::ASPIRE.h,
            ),
            Anchor::Step(id, k) => {
                let row = self.crew_ids().iter().position(|c| *c == id)?;
                let r = tick_rect(row, k);
                vec2(r.x + r.w / 2.0, r.y)
            }
            Anchor::Playhead => {
                let x = layout::COL_X
                    + self
                        .stage
                        .as_ref()
                        .map_or(0.0, super::stage::Stage::playhead)
                        * layout::COL_W;
                vec2(x, layout::TIMELINE.y)
            }
        })
    }

    /// The onboarding note's card, sized to its words and placed beside
    /// what it points at.
    pub(super) fn lesson_rect(&self) -> Option<Rect> {
        let (lesson, anchor) = self.lessons.current?;
        let p = self.lesson_point()?;
        let s = self.text.card();
        let extra = lesson.demo().map_or(0.0, |_| demo::SIZE.y + 2.0);
        let w = (self.text.width(lesson.text(), s) + 12.0).max(if extra > 0.0 {
            demo::SIZE.x + 12.0
        } else {
            0.0
        });
        let h = line_height(s) + 9.0 + extra;
        // Above the point, a little to the right; inside the canvas.
        let x = (p.x + 6.0).min(396.0 - w).max(4.0);
        // ...and clear of any icon over the cell, or under what it is about
        // if there is no room above.
        let clear = match anchor {
            Anchor::Cell(_) | Anchor::Token(_) => 34.0,
            _ => 10.0,
        };
        let y = match p.y - h - clear {
            y if y < 4.0 => p.y + 14.0,
            y => y.min(layout::TIMELINE.y - 10.0 - h),
        };
        Some(Rect::new(x, y, w, h))
    }

    /// Lights up what the note is about: the step in the timeline and on
    /// the map, the button, the panel or the playhead.
    fn draw_lesson_zone(&self) {
        let Some((_, anchor)) = self.lessons.current else {
            return;
        };
        let pulse = 0.45 + 0.45 * (self.clock * 5.0).sin().abs();
        let glow = alpha(BANANA, pulse);
        let around = |r: Rect| {
            frame_lines(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, glow);
            rect(r.x, r.y, r.w, r.h, alpha(BANANA, 0.08 * pulse));
        };
        match anchor {
            Anchor::Go => around(layout::GO),
            Anchor::Aspiration => around(layout::ASPIRE),
            Anchor::Step(id, k) => {
                if let Some(row) = self.crew_ids().iter().position(|c| *c == id) {
                    around(tick_rect(row, k));
                }
                // ...and the same step on the map.
                if let Some(t) = self.view.token(id) {
                    let trail = self.draft.plan(id).trail(t.at);
                    if let Some(h) = trail.get(usize::from(k)) {
                        let board = self.scene_board();
                        super::overlay::cursor(&self.cam, board, *h, glow, self.clock);
                        let c = self.cam.cell(*h, f32::from(board.at(*h).height));
                        let from = tick_rect(row_of(&self.crew_ids(), id), k);
                        crate::kit::pixel::dotted(
                            c,
                            vec2(from.x + from.w / 2.0, from.y),
                            2.0,
                            3.0,
                            self.clock * 10.0,
                            alpha(BANANA, 0.5),
                        );
                    }
                }
            }
            Anchor::Playhead => {
                if let Some(stage) = &self.stage {
                    let col = (stage.playhead().floor() as u8).min(TICKS - 1);
                    let x = layout::COL_X + f32::from(col) * layout::COL_W;
                    around(Rect::new(
                        x + 1.0,
                        layout::TIMELINE.y + 5.0,
                        layout::COL_W - 2.0,
                        layout::TIMELINE.h - 9.0,
                    ));
                }
            }
            Anchor::Cell(h) => {
                super::overlay::spotlight(&self.cam, self.scene_board(), h, glow, self.clock);
            }
            Anchor::Token(id) => {
                if let Some(t) = self.view.token(id) {
                    super::overlay::spotlight(
                        &self.cam,
                        self.scene_board(),
                        t.at,
                        glow,
                        self.clock,
                    );
                }
            }
        }
        if let Some(p) = self.lesson_point() {
            super::overlay::hand(&self.sprites, p + vec2(2.0, 2.0), self.clock);
        }
    }

    /// Cards over everything: the note, a hover card, settings, the log,
    /// and the night's end.
    pub(super) fn draw_cards(&self) {
        let card_open = self.panel != Panel::None || self.view.finished && self.stage.is_none();
        // Details mode is "show me everything"; a note would only cover it.
        // Nor does it talk over the card for what is being pointed at.
        let card = self.hover_card();
        if !card_open && !self.details && self.menu.is_none() && card.is_none() {
            self.draw_lesson_zone();
            if let (Some((lesson, _)), Some(r), Some(p)) = (
                self.lessons.current,
                self.lesson_rect(),
                self.lesson_point(),
            ) {
                let edge = if r.y > p.y { r.y } else { r.y + r.h };
                let foot = vec2(p.x.clamp(r.x + 3.0, r.x + r.w - 3.0), edge);
                crate::kit::pixel::dotted(foot, p, 2.0, 2.0, self.clock * 8.0, alpha(BANANA, 0.8));
                self.chrome.panel(r, BANANA, self.clock);
                let s = self.text.card();
                self.text.put(
                    lesson.text(),
                    vec2(r.x + 6.0, r.y + 5.0 + CAP * f32::from(s)),
                    s,
                    ICE,
                    Align::Left,
                );
                if let Some(d) = lesson.demo() {
                    let area = Rect::new(
                        r.x + (r.w - demo::SIZE.x) / 2.0,
                        r.y + line_height(s) + 6.0,
                        demo::SIZE.x,
                        demo::SIZE.y,
                    );
                    demo::draw(d, area, self.lessons.age, &self.sprites);
                }
            }
        }
        if let Some((msg, age)) = &self.message {
            let a = (1.5 - age).clamp(0.0, 1.0);
            let w = self.text.width(msg, 1) + 10.0;
            rect(200.0 - w / 2.0, 219.0, w, 14.0, alpha(INK, 0.85 * a));
            self.text
                .put(msg, vec2(200.0, 230.0), 1, alpha(DANGER, a), Align::Centre);
        }
        match self.panel {
            Panel::Settings => self.draw_settings(),
            Panel::Log => self.draw_log(),
            Panel::None => {}
        }
        if self.view.finished && self.stage.is_none() {
            self.draw_summary();
        }
        if let Some(card) = card {
            self.card(&card);
        }
    }

    /// A hover card by the pointer.
    fn card(&self, card: &Card) {
        let s = self.text.card();
        let lines = self.text.wrap(&card.title, s, 180.0);
        let chips = card.statuses.len() as f32 * 11.0;
        let rows = card
            .rows
            .iter()
            .map(|(_, _, l)| self.text.width(l, s) + 12.0);
        let mut w = lines
            .iter()
            .map(|l| self.text.width(l, s))
            .chain(rows)
            .fold(chips, f32::max)
            + 10.0;
        let mut h = lines.len() as f32 * line_height(s) + 7.0;
        if !card.statuses.is_empty() {
            h += 12.0;
        }
        h += card.rows.len() as f32 * (line_height(s) + 1.0);
        if card.demo.is_some() {
            w = w.max(demo::SIZE.x + 10.0);
            h += demo::SIZE.y + 2.0;
        }
        let mut p = self.mouse + vec2(10.0, 10.0);
        p.x = p.x.min(396.0 - w).max(2.0);
        p.y = p.y.min(296.0 - h).max(2.0);
        if let Some(menu) = self.menu.as_ref().map(|m| self.menu_rect(m)) {
            // Beside the menu, not over the rest of what is on it.
            let right = menu.x + menu.w + 4.0;
            p.x = if right + w > 396.0 {
                menu.x - 4.0 - w
            } else {
                right
            };
            p.y = menu.y;
        }
        rect(p.x + 1.0, p.y + 1.0, w, h, alpha(INK, 0.8));
        rect(p.x, p.y, w, h, alpha(NIGHT, 0.97));
        frame_lines(p.x, p.y, w, h, alpha(mix(LAVENDER, card.colour, 0.5), 0.9));
        let mut y = p.y + 3.0;
        for l in &lines {
            self.text.put(
                l,
                vec2(p.x + 5.0, y + CAP * f32::from(s)),
                s,
                card.colour,
                Align::Left,
            );
            y += line_height(s);
        }
        for (rows, colour, words) in &card.rows {
            let tall = line_height(s) + 1.0;
            badge(
                &self.sprites,
                rows,
                vec2(p.x + 8.0, y + tall / 2.0 - 1.0),
                *colour,
                false,
            );
            self.text.put(
                words,
                vec2(p.x + 15.0, y + CAP * f32::from(s)),
                s,
                ICE,
                Align::Left,
            );
            y += tall;
        }
        if !card.statuses.is_empty() {
            y += 1.0;
            for (i, st) in card.statuses.iter().enumerate() {
                self.chip(
                    Rect::new(p.x + 5.0 + i as f32 * 11.0, y, 9.0, 9.0),
                    *st,
                    false,
                );
            }
            y += 12.0;
        }
        if let Some(d) = card.demo {
            demo::draw(
                d,
                Rect::new(
                    p.x + (w - demo::SIZE.x) / 2.0,
                    y,
                    demo::SIZE.x,
                    demo::SIZE.y,
                ),
                self.clock,
                &self.sprites,
            );
        }
    }

    fn close_button(&self) {
        self.chrome.button(
            CLOSE,
            LAVENDER,
            self.hover_button == Some(Button::Close),
            false,
            true,
            self.clock,
        );
        self.text.put(
            "x",
            vec2(CLOSE.x + CLOSE.w / 2.0, mid(CLOSE, 1)),
            1,
            ICE,
            Align::Centre,
        );
    }

    fn draw_settings(&self) {
        let r = layout::CARD;
        self.chrome.panel(r, CYAN, self.clock);
        badge(
            &self.sprites,
            icon::GEAR,
            vec2(r.x + 14.0, r.y + 13.0),
            BANANA,
            false,
        );
        self.close_button();
        let values = self.setting_values();
        for (i, name) in SETTINGS.iter().enumerate() {
            let row = setting_rect(i);
            if self.hover_button == Some(Button::Setting(i)) {
                rect(row.x, row.y, row.w, row.h, alpha(CYAN, 0.12));
            }
            frame_lines(row.x, row.y, row.w, row.h, alpha(VIOLET, 0.8));
            self.text
                .put(name, vec2(row.x + 5.0, mid(row, 1)), 1, ICE, Align::Left);
            self.text.put(
                &values[i],
                vec2(row.x + row.w - 5.0, mid(row, 1)),
                1,
                BANANA,
                Align::Right,
            );
        }
        if self.prefs.telegraphs != self.view.settings.telegraphs {
            self.text.put(
                "Foresight changes next night.",
                vec2(r.x + 10.0, r.y + r.h - 8.0),
                1,
                alpha(LAVENDER, 0.9),
                Align::Left,
            );
        }
    }

    fn draw_log(&self) {
        let r = layout::CARD;
        self.chrome.panel(r, LAVENDER, self.clock);
        badge(
            &self.sprites,
            icon::LOG,
            vec2(r.x + 14.0, r.y + 13.0),
            BANANA,
            false,
        );
        self.close_button();
        let s = self.text.card();
        let mut lines: Vec<String> = Vec::new();
        for l in self.log.iter().rev().take(40) {
            for w in self.text.wrap(l, s, r.w - 20.0).into_iter().rev() {
                lines.push(w);
            }
        }
        let top = r.y + 26.0;
        let max = ((r.y + r.h - 6.0 - top) / line_height(s)) as usize;
        for (i, l) in lines.iter().take(max).rev().enumerate() {
            self.text.put(
                l,
                vec2(
                    r.x + 10.0,
                    top + CAP * f32::from(s) + i as f32 * line_height(s),
                ),
                s,
                ICE,
                Align::Left,
            );
        }
    }

    /// The night's notable numbers, beyond the four lines.
    fn summary_notes(&self) -> Vec<String> {
        let t = &self.view.tally;
        let mut notes = Vec::new();
        for (n, what) in [
            (t.rams, "Tram hits"),
            (t.moths_burnt, "Moths burnt"),
            (t.befriended, "Friends"),
            (t.angered, "Grudges"),
            (t.staggers, "Plans broken"),
        ] {
            if n > 0 {
                notes.push(format!("{what} {n}"));
            }
        }
        notes
    }

    /// The card and its two buttons, sized to the night's contents.
    fn summary_layout(&self) -> (Rect, Rect, Rect) {
        let marks = if self.view.ledger.marks.is_empty() {
            0.0
        } else {
            18.0
        };
        let notes = self.summary_notes().len() as f32 * line_height(1);
        let h = 40.0 + marks + 22.0 + notes + 8.0 + 20.0 + 10.0;
        let r = Rect::new(
            200.0 - SUMMARY_W / 2.0,
            (130.0 - h / 2.0).max(30.0),
            SUMMARY_W,
            h,
        );
        let by = r.y + r.h - 28.0;
        (
            r,
            Rect::new(r.x + 14.0, by, 92.0, 20.0),
            Rect::new(r.x + r.w - 106.0, by, 92.0, 20.0),
        )
    }

    fn draw_summary(&self) {
        let (r, again, flip) = self.summary_layout();
        self.chrome.panel(r, BANANA, self.clock);
        let crew_up = self.view.crew().any(wnrpg_lantern::token::Token::active);
        let title = if crew_up { "DAWN" } else { "LIGHTS OUT" };
        self.text.put(
            title,
            vec2(r.x + r.w / 2.0, r.y + 30.0),
            3,
            BANANA,
            Align::Centre,
        );
        let mut y = r.y + 40.0;
        // The marks, as their icons.
        let marks = &self.view.ledger.marks;
        if !marks.is_empty() {
            let n = marks.len().min(10) as f32;
            for (i, m) in marks.iter().take(10).enumerate() {
                let c = vec2(r.x + r.w / 2.0 - (n - 1.0) * 8.0 + i as f32 * 16.0, y + 8.0);
                badge(
                    &self.sprites,
                    line_icon(m.line),
                    c,
                    line_colour(m.line),
                    true,
                );
            }
            y += 18.0;
        }
        // What the night came to: one icon and number per line.
        let l = &self.view.ledger;
        for (i, line) in Line::ALL.into_iter().enumerate() {
            let x = r.x + 30.0 + i as f32 * 46.0;
            badge(
                &self.sprites,
                line_icon(line),
                vec2(x, y + 9.0),
                line_colour(line),
                false,
            );
            self.text.put(
                &format!("{}", l.progress[line.index()]),
                vec2(x + 8.0, y + 12.0),
                1,
                ICE,
                Align::Left,
            );
        }
        y += 22.0;
        for s in self.summary_notes() {
            self.text.put(
                &s,
                vec2(r.x + r.w / 2.0, y + CAP),
                1,
                alpha(LAVENDER, 0.95),
                Align::Centre,
            );
            y += line_height(1);
        }
        self.chrome.button(
            again,
            ORANGE,
            self.hover_button == Some(Button::Again),
            true,
            true,
            self.clock,
        );
        self.text.put(
            "Again",
            vec2(again.x + again.w / 2.0, mid(again, 1)),
            1,
            BANANA,
            Align::Centre,
        );
        self.chrome.button(
            flip,
            LAVENDER,
            self.hover_button == Some(Button::AgainFlipped),
            false,
            true,
            self.clock,
        );
        let label = if self.view.settings.telegraphs {
            "Foresight off"
        } else {
            "Foresight on"
        };
        self.text.put(
            label,
            vec2(flip.x + flip.w / 2.0, mid(flip, 1)),
            1,
            ICE,
            Align::Centre,
        );
    }

    pub(super) fn setting_values(&self) -> [String; 7] {
        let on = |b: bool| if b { "on" } else { "off" }.to_owned();
        [
            on(self.prefs.telegraphs),
            format!("{}x", self.prefs.speed),
            on(self.prefs.reduced_motion),
            on(self.prefs.large_text),
            on(self.lessons.enabled),
            match self.prefs.volume {
                v if v <= 0.01 => "off".to_owned(),
                v if v < 0.6 => "quiet".to_owned(),
                _ => "on".to_owned(),
            },
            on(self.prefs.omniscient),
        ]
    }

    /// The crew, in joining order.
    pub(super) fn crew_ids(&self) -> Vec<TokenId> {
        let mut crew: Vec<_> = self
            .view
            .crew()
            .map(|t| (super::world::crew_index(t.kind), t.id))
            .collect();
        crew.sort_unstable();
        crew.into_iter().map(|(_, id)| id).collect()
    }
}

fn row_of(ids: &[TokenId], id: TokenId) -> usize {
    ids.iter().position(|c| *c == id).unwrap_or(0)
}

/// A line's colour.
#[must_use]
pub const fn line_colour(line: Line) -> Color {
    match line {
        Line::Keeper => ORANGE,
        Line::Hauler => BANANA,
        Line::Friend => CYAN,
        Line::Warden => crate::kit::palette::LEAF,
    }
}

/// A line's icon.
#[must_use]
pub const fn line_icon(line: Line) -> crate::kit::pixel::Rows {
    match line {
        Line::Keeper => icon::KEEPER,
        Line::Hauler => icon::HAULER,
        Line::Friend => icon::FRIEND,
        Line::Warden => icon::WARDEN,
    }
}

/// What each of the crew can do that nobody else can.
#[must_use]
pub fn trade(kind: Kind) -> Vec<(Rows, Color, String)> {
    let rows: &[(Rows, Color, &str)] = match kind {
        Kind::Lamplighter => &[
            (icon::LIGHT, ORANGE, "Lights lanterns"),
            (icon::BURN, ORANGE, "Burns briar"),
        ],
        Kind::Hauler => &[
            (icon::HEAVE, MAGENTA, "Heaves people 2 cells"),
            (
                icon::CLEAR,
                crate::kit::palette::LEAF,
                "Clears briar by hand",
            ),
        ],
        Kind::Surveyor => &[
            (icon::SWITCH, ICE, "Throws switches from 3 away"),
            (icon::WHISTLE, ICE, "Whistles moths off"),
            (icon::EYE, ICE, "Sees farthest"),
        ],
        _ => &[],
    };
    rows.iter()
        .map(|(i, c, s)| (*i, *c, (*s).to_owned()))
        .collect()
}
