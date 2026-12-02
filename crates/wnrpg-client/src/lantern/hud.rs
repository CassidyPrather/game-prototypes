//! The interface around the map: the night's gauge, the posted
//! aspiration, the timeline of everyone's ticks, the buttons, and the
//! cards that open over it all (settings, the log, the night's end).
//!
//! [`layout`] is the one source of rectangles: drawing and hit-testing
//! both read it, so what is drawn is what is clicked.

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, vec2};
use wnrpg_core::plan::Step;
use wnrpg_lantern::run::{ROUNDS, TICKS};
use wnrpg_lantern::story::Line;
use wnrpg_lantern::token::Kind;

use super::art::{self, icon};
use super::overlay::{action_colour, action_icon, badge};
use super::{LanternLine, Panel};
use crate::kit::chrome::{frame_lines, hex_pip, sparkle};
use crate::kit::palette::{
    BANANA, CYAN, DANGER, ICE, INK, LAVENDER, MAGENTA, NIGHT, ORANGE, VIOLET, alpha, mix,
};
use crate::kit::pixel::rect;
use crate::kit::text::{Align, line_height};

/// Every rectangle on the interface, in canvas pixels.
pub mod layout {
    use macroquad::math::{Rect, Vec2, vec2};

    pub const MAP_CENTRE: Vec2 = vec2(200.0, 126.0);
    pub const HEX: f32 = 13.0;

    pub const GAUGE: Rect = Rect {
        x: 4.0,
        y: 4.0,
        w: 118.0,
        h: 24.0,
    };
    pub const ASPIRE: Rect = Rect {
        x: 236.0,
        y: 4.0,
        w: 160.0,
        h: 36.0,
    };
    pub const TOOLS_Y: f32 = 31.0;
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
        x: 70.0,
        y: 40.0,
        w: 260.0,
        h: 190.0,
    };
    pub const LESSON: Rect = Rect {
        x: 4.0,
        y: 50.0,
        w: 128.0,
        h: 46.0,
    };
}

/// Something on the interface that can be pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    TurnLeft,
    TurnRight,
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
}

impl Button {
    /// What it is called, for the hover card.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TurnLeft => "Turn the map (Q)",
            Self::TurnRight => "Turn the map (E)",
            Self::Settings => "Settings (O)",
            Self::Log => "What happened (L)",
            Self::Go => "Go: play the round (Space)",
            Self::Undo => "Take back a step (Backspace, right click)",
            Self::Wait => "Wait a tick (X)",
            Self::Clear => "Clear this plan (C)",
            Self::Row(_) => "Select (Tab, 1-3)",
            Self::Setting(_) | Self::Close | Self::Lesson => "",
            Self::Again => "Another night (Enter)",
            Self::AgainFlipped => "Another night, telegraphs switched",
        }
    }
}

/// Settings rows, in order.
pub const SETTINGS: [&str; 7] = [
    "Telegraphs (next night)",
    "Playback speed",
    "Reduced motion",
    "Large text",
    "Hints",
    "Sound",
    "GM eye (see everything)",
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

fn setting_rect(i: usize) -> Rect {
    Rect::new(
        layout::CARD.x + 10.0,
        layout::CARD.y + 34.0 + i as f32 * 17.0,
        layout::CARD.w - 20.0,
        15.0,
    )
}

const AGAIN: Rect = Rect {
    x: 104.0,
    y: 196.0,
    w: 92.0,
    h: 22.0,
};
const AGAIN_FLIP: Rect = Rect {
    x: 204.0,
    y: 196.0,
    w: 92.0,
    h: 22.0,
};
const CLOSE: Rect = Rect {
    x: 312.0,
    y: 44.0,
    w: 14.0,
    h: 13.0,
};

impl LanternLine {
    /// The button under a canvas point.
    #[must_use]
    pub(super) fn button_at(&self, p: Vec2) -> Option<Button> {
        let finished = self.view.finished && self.stage.is_none();
        if finished {
            if AGAIN.contains(p) {
                return Some(Button::Again);
            }
            if AGAIN_FLIP.contains(p) {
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
        if self.lessons.current.is_some() && self.lesson_rect().contains(p) {
            return Some(Button::Lesson);
        }
        let tools = [
            Button::TurnLeft,
            Button::TurnRight,
            Button::Settings,
            Button::Log,
        ];
        for (i, b) in tools.into_iter().enumerate() {
            if tool_rect(i).contains(p) {
                return Some(b);
            }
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
        (0..self.crew_ids().len())
            .find(|i| row_rect(*i).contains(p))
            .map(Button::Row)
    }

    /// The onboarding note's card, as tall as its words.
    pub(super) fn lesson_rect(&self) -> Rect {
        let mut r = layout::LESSON;
        if let Some((lesson, _)) = self.lessons.current {
            let n = self.text.wrap(lesson.text(), 5.2, r.w - 12.0).len();
            r.h = 10.0 + n as f32 * line_height(5.2);
        }
        r
    }

    /// The canvas point the ledger sits at, for stars to fly to.
    #[must_use]
    pub(super) const fn ledger_point() -> Vec2 {
        vec2(layout::ASPIRE.x + 12.0, layout::ASPIRE.y + 12.0)
    }

    pub(super) fn draw_hud(&self) {
        let clock = self.clock;
        self.draw_gauge();
        self.draw_aspiration();
        let tools = [
            (Button::TurnLeft, icon::TURN_L),
            (Button::TurnRight, icon::TURN_R),
            (Button::Settings, icon::GEAR),
            (Button::Log, icon::LOG),
        ];
        for (i, (b, rows)) in tools.into_iter().enumerate() {
            let r = tool_rect(i);
            self.chrome.button(
                r,
                LAVENDER,
                self.hover_button == Some(b),
                false,
                true,
                clock,
            );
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
        self.text.put(
            "Night",
            vec2(r.x + 6.0, r.y + 15.0),
            6.0,
            BANANA,
            Align::Left,
        );
        let round = self.view.round.min(ROUNDS);
        for i in 1..=ROUNDS {
            let c = vec2(r.x + 36.0 + f32::from(i - 1) * 9.0, r.y + 12.5);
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
        }
        // Storm marks: every third round the night worsens.
        for i in [3u8, 6, 9] {
            let c = vec2(r.x + 36.0 + f32::from(i - 1) * 9.0, r.y + 19.5);
            rect(
                c.x - 1.0,
                c.y,
                3.0,
                1.0,
                alpha(MAGENTA, if round >= i { 0.9 } else { 0.35 }),
            );
        }
    }

    fn draw_aspiration(&self) {
        let r = layout::ASPIRE;
        let ledger = &self.view.ledger;
        let accent = ledger.focus.map_or(LAVENDER, line_colour);
        self.chrome.panel(r, accent, self.clock);
        let marks = ledger.marks.len();
        // Marks, as stars along the top.
        for i in 0..marks.min(12) {
            sparkle(
                vec2(r.x + r.w - 8.0 - i as f32 * 7.0, r.y + 8.0),
                2.0,
                BANANA,
            );
        }
        if let Some((line, target)) = ledger.posted() {
            badge(
                &self.sprites,
                line_icon(line),
                vec2(r.x + 12.0, r.y + 14.0),
                line_colour(line),
                true,
            );
            let text = line.aspiration(target);
            let lines = self.text.wrap(&text, 5.5, r.w - 30.0);
            for (i, l) in lines.iter().take(2).enumerate() {
                self.text.put(
                    l,
                    vec2(r.x + 24.0, r.y + 14.0 + i as f32 * line_height(5.5)),
                    5.5,
                    mix(ICE, line_colour(line), 0.15),
                    Align::Left,
                );
            }
            let have = ledger.progress[line.index()];
            for i in 0..target {
                let c = vec2(r.x + 26.0 + f32::from(i) * 7.0, r.y + r.h - 6.0);
                hex_pip(c, 2.5, i < have, line_colour(line));
            }
        } else {
            self.text.put(
                "The night is listening.",
                vec2(r.x + 8.0, r.y + 18.0),
                5.5,
                alpha(LAVENDER, 0.9),
                Align::Left,
            );
            self.text.put(
                "Do what seems worth doing.",
                vec2(r.x + 8.0, r.y + 26.0),
                5.0,
                alpha(LAVENDER, 0.7),
                Align::Left,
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
                vec2(x + layout::COL_W / 2.0, r.y + 11.0),
                5.0,
                alpha(LAVENDER, 0.9),
                Align::Centre,
            );
            rect(x, r.y + 6.0, 1.0, r.h - 10.0, alpha(VIOLET, 0.6));
        }
        let ids = self.crew_ids();
        for (i, id) in ids.iter().enumerate() {
            let Some(t) = self.view.token(*id) else {
                continue;
            };
            let row = row_rect(i);
            let colour = art::crew_colour(super::world::crew_index(t.kind));
            let selected = self.selected == Some(*id);
            if selected {
                rect(row.x, row.y, row.w, row.h, alpha(colour, 0.14));
                frame_lines(row.x, row.y, row.w, row.h, alpha(colour, 0.6));
            }
            hex_pip(vec2(row.x + 6.0, row.y + 7.0), 4.0, true, colour);
            let status = if t.asleep {
                " (asleep)"
            } else if t.down {
                " (down)"
            } else {
                ""
            };
            self.text.put(
                &format!("{}{status}", t.kind.name()),
                vec2(row.x + 13.0, row.y + 9.5),
                5.2,
                if t.active() {
                    ICE
                } else {
                    alpha(LAVENDER, 0.7)
                },
                Align::Left,
            );
            for h in 0..t.kind.max_hp() {
                hex_pip(
                    vec2(row.x + 14.0 + f32::from(h) * 5.0, row.y + 12.5),
                    1.8,
                    h < t.hp,
                    if h < t.hp { colour } else { INK },
                );
            }
            if t.carrying {
                badge(
                    &self.sprites,
                    icon::HAULER,
                    vec2(row.x + 66.0, row.y + 7.5),
                    BANANA,
                    false,
                );
            }
            let plan = self.draft.plan(*id);
            let shown = self
                .stage
                .as_ref()
                .and_then(|s| s.ghosts.get(id).map(|_| ()))
                .is_some();
            let _ = shown;
            for k in 0..TICKS {
                let x = layout::COL_X + f32::from(k) * layout::COL_W;
                let cell = Rect::new(x + 2.0, row.y + 1.0, layout::COL_W - 4.0, row.h - 3.0);
                let c = vec2(cell.x + cell.w / 2.0, cell.y + cell.h / 2.0);
                let cut = self
                    .stage
                    .as_ref()
                    .and_then(|s| s.cut.get(id))
                    .is_some_and(|tk| k > *tk);
                match plan.at(k) {
                    Some(Step::Move(d)) => {
                        let dir = self.cam.screen_dir(*d);
                        let a = if cut { 0.25 } else { 1.0 };
                        rect(cell.x, cell.y, cell.w, cell.h, alpha(colour, 0.12 * a));
                        let tip = c + dir * 5.0;
                        crate::kit::pixel::line(c - dir * 5.0, tip, alpha(colour, a));
                        let side = vec2(-dir.y, dir.x);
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
                    Some(Step::Act(a)) => {
                        rect(
                            cell.x,
                            cell.y,
                            cell.w,
                            cell.h,
                            alpha(action_colour(*a), if cut { 0.06 } else { 0.18 }),
                        );
                        badge(
                            &self.sprites,
                            action_icon(*a),
                            c + vec2(-10.0, 0.0),
                            action_colour(*a),
                            false,
                        );
                        self.text.put(
                            a.name(),
                            c + vec2(-4.0, 2.0),
                            4.6,
                            if cut { alpha(ICE, 0.35) } else { ICE },
                            Align::Left,
                        );
                    }
                    Some(Step::Wait) => {
                        badge(
                            &self.sprites,
                            icon::WAIT,
                            c,
                            alpha(LAVENDER, if cut { 0.3 } else { 0.9 }),
                            false,
                        );
                    }
                    None => {
                        crate::kit::pixel::dot(c, alpha(LAVENDER, 0.4));
                    }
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
        if ids.is_empty() {
            self.text.put(
                "No one awake.",
                vec2(r.x + 10.0, r.y + 30.0),
                6.0,
                LAVENDER,
                Align::Left,
            );
        }
        // The playhead during playback.
        if let Some(stage) = &self.stage {
            let x = layout::COL_X + stage.playhead() * layout::COL_W;
            rect(x, r.y + 5.0, 1.0, r.h - 8.0, BANANA);
            sparkle(vec2(x, r.y + 5.0), 2.0, BANANA);
        }
    }

    fn draw_buttons(&self) {
        let clock = self.clock;
        let playing = self.stage.is_some();
        let finished = self.view.finished && !playing;
        if finished {
            return;
        }
        let planned = self.draft.any();
        let go = layout::GO;
        self.chrome.button(
            go,
            ORANGE,
            self.hover_button == Some(Button::Go),
            planned && !playing,
            !playing,
            clock,
        );
        let label = if playing { "Playing…" } else { "Go" };
        self.text.put(
            label,
            vec2(go.x + go.w / 2.0, go.y + 20.0),
            9.0,
            if playing {
                alpha(LAVENDER, 0.7)
            } else {
                BANANA
            },
            Align::Centre,
        );
        if !playing && !self.hazards.is_empty() {
            super::overlay::hazard(vec2(go.x + go.w - 8.0, go.y + 8.0), clock);
        }
        let sel = self.selected.is_some() && !playing;
        for (r, b, rows) in [
            (layout::UNDO, Button::Undo, icon::TURN_L),
            (layout::WAIT, Button::Wait, icon::WAIT),
            (layout::CLEAR, Button::Clear, icon::SPIKE),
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

    /// Cards over everything: the lesson, a hover card, settings, the
    /// log, and the night's end.
    pub(super) fn draw_cards(&self) {
        let finished = self.view.finished && self.stage.is_none();
        let card = if finished {
            Some(Rect::new(70.0, 46.0, 260.0, 180.0))
        } else if self.panel == Panel::None {
            None
        } else {
            Some(layout::CARD)
        };
        if let Some(r) = card {
            self.text.occlude(r);
        }
        if let Some((lesson, _)) = self.lessons.current.filter(|_| card.is_none()) {
            self.text.occlude(self.lesson_rect());
            let r = self.lesson_rect();
            self.chrome.panel(r, BANANA, self.clock);
            let lines = self.text.wrap(lesson.text(), 5.2, r.w - 12.0);
            for (i, l) in lines.iter().enumerate() {
                self.text.put(
                    l,
                    vec2(r.x + 6.0, r.y + 13.0 + i as f32 * line_height(5.2)),
                    5.2,
                    ICE,
                    Align::Left,
                );
            }
            if let Some(p) = self.lesson_anchor() {
                let from = vec2(r.x + r.w, r.y + r.h / 2.0);
                crate::kit::pixel::dotted(from, p, 2.0, 2.0, self.clock * 8.0, alpha(BANANA, 0.8));
                sparkle(p, 2.0 + (self.clock * 4.0).sin().abs(), BANANA);
            }
        }
        if let Some(text) = self.hover_text() {
            self.tooltip(&text);
        }
        if let Some((msg, age)) = &self.message {
            let a = (1.5 - age).clamp(0.0, 1.0);
            self.text.put(
                msg,
                vec2(200.0, 230.0),
                6.0,
                alpha(DANGER, a),
                Align::Centre,
            );
        }
        match self.panel {
            Panel::Settings => self.draw_settings(),
            Panel::Log => self.draw_log(),
            Panel::None => {}
        }
        if self.view.finished && self.stage.is_none() {
            self.draw_summary();
        }
    }

    fn tooltip(&self, text: &str) {
        let size = 5.2;
        let lines = self.text.wrap(text, size, 120.0);
        let w = lines
            .iter()
            .map(|l| self.text.width(l, size))
            .fold(0.0, f32::max)
            + 12.0;
        let h = lines.len() as f32 * line_height(size) + 8.0;
        let mut p = self.mouse + vec2(10.0, 10.0);
        p.x = p.x.min(396.0 - w);
        p.y = p.y.min(232.0 - h).max(2.0);
        self.text.occlude(Rect::new(p.x, p.y, w, h + 4.0));
        rect(p.x + 1.0, p.y + 1.0, w, h, alpha(INK, 0.8));
        rect(p.x, p.y, w, h, alpha(NIGHT, 0.96));
        frame_lines(p.x, p.y, w, h, alpha(LAVENDER, 0.9));
        for (i, l) in lines.iter().enumerate() {
            self.text.put(
                l,
                vec2(p.x + 6.0, p.y + 9.0 + i as f32 * line_height(size)),
                size,
                ICE,
                Align::Left,
            );
        }
    }

    fn draw_settings(&self) {
        let r = layout::CARD;
        self.chrome.panel(r, CYAN, self.clock);
        self.text.put(
            "Settings",
            vec2(r.x + 10.0, r.y + 20.0),
            8.0,
            BANANA,
            Align::Left,
        );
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
            vec2(CLOSE.x + 7.0, CLOSE.y + 9.5),
            6.0,
            ICE,
            Align::Centre,
        );
        let values = self.setting_values();
        for (i, name) in SETTINGS.iter().enumerate() {
            let row = setting_rect(i);
            let hot = self.hover_button == Some(Button::Setting(i));
            if hot {
                rect(row.x, row.y, row.w, row.h, alpha(CYAN, 0.12));
            }
            frame_lines(row.x, row.y, row.w, row.h, alpha(VIOLET, 0.8));
            self.text
                .put(name, vec2(row.x + 6.0, row.y + 10.5), 5.6, ICE, Align::Left);
            self.text.put(
                &values[i],
                vec2(row.x + row.w - 6.0, row.y + 10.5),
                5.6,
                BANANA,
                Align::Right,
            );
        }
        let note = if self.prefs.telegraphs == self.view.settings.telegraphs {
            "Telegraphs off: moths and scrappers keep their plans to themselves and can change their minds mid-round. You gain Watch; the Surveyor reads intentions up close."
        } else {
            "The telegraph change takes effect with the next night."
        };
        for (i, l) in self.text.wrap(note, 4.8, r.w - 20.0).iter().enumerate() {
            self.text.put(
                l,
                vec2(r.x + 10.0, r.y + 162.0 + i as f32 * line_height(4.8)),
                4.8,
                alpha(LAVENDER, 0.9),
                Align::Left,
            );
        }
    }

    fn draw_log(&self) {
        let r = layout::CARD;
        self.chrome.panel(r, LAVENDER, self.clock);
        self.text.put(
            "What happened",
            vec2(r.x + 10.0, r.y + 20.0),
            8.0,
            BANANA,
            Align::Left,
        );
        let size = 5.0;
        let mut lines: Vec<String> = Vec::new();
        for l in self.log.iter().rev().take(40) {
            for w in self.text.wrap(l, size, r.w - 20.0).into_iter().rev() {
                lines.push(w);
            }
        }
        let max = ((r.h - 34.0) / line_height(size)) as usize;
        for (i, l) in lines.iter().take(max).rev().enumerate() {
            self.text.put(
                l,
                vec2(r.x + 10.0, r.y + 34.0 + i as f32 * line_height(size)),
                size,
                ICE,
                Align::Left,
            );
        }
        if self.log.is_empty() {
            self.text.put(
                "Nothing yet. Press Go.",
                vec2(r.x + 10.0, r.y + 40.0),
                5.5,
                LAVENDER,
                Align::Left,
            );
        }
    }

    fn draw_summary(&self) {
        let r = Rect::new(70.0, 46.0, 260.0, 180.0);
        self.chrome.panel(r, BANANA, self.clock);
        let crew_up = self.view.crew().any(wnrpg_lantern::token::Token::active);
        let title = if crew_up { "Dawn" } else { "Lights out" };
        self.text.put(
            title,
            vec2(r.x + r.w / 2.0, r.y + 24.0),
            12.0,
            BANANA,
            Align::Centre,
        );
        let marks = &self.view.ledger.marks;
        let sub = match marks.len() {
            0 => "No marks tonight.".to_owned(),
            1 => "One mark.".to_owned(),
            n => format!("{n} marks."),
        };
        self.text.put(
            &sub,
            vec2(r.x + r.w / 2.0, r.y + 36.0),
            6.0,
            ICE,
            Align::Centre,
        );
        for (i, m) in marks.iter().take(10).enumerate() {
            let c = vec2(
                r.x + r.w / 2.0 - (marks.len().min(10) as f32 - 1.0) * 8.0 + i as f32 * 16.0,
                r.y + 50.0,
            );
            badge(
                &self.sprites,
                line_icon(m.line),
                c,
                line_colour(m.line),
                true,
            );
        }
        let t = &self.view.tally;
        let l = &self.view.ledger;
        let mut lines = vec![
            format!(
                "Lanterns burning at the end: {}",
                l.progress[Line::Keeper.index()]
            ),
            format!(
                "Crates hauled home: {}, given away: {}",
                l.progress[Line::Hauler.index()],
                l.progress[Line::Friend.index()]
            ),
            format!("Briar cleared: {}", l.progress[Line::Warden.index()]),
        ];
        if t.rams > 0 {
            lines.push(format!("Hit by the tram: {}", t.rams));
        }
        if t.moths_burnt > 0 {
            lines.push(format!("Moths that flew into fire: {}", t.moths_burnt));
        }
        if t.befriended > 0 || t.angered > 0 {
            lines.push(format!(
                "Scrappers befriended: {}, angered: {}",
                t.befriended, t.angered
            ));
        }
        if t.clashes > 0 {
            lines.push(format!(
                "Collisions in the night: {}, plans broken: {}",
                t.clashes, t.staggers
            ));
        }
        for (i, s) in lines.iter().enumerate() {
            self.text.put(
                s,
                vec2(r.x + 14.0, r.y + 72.0 + i as f32 * line_height(5.4)),
                5.4,
                ICE,
                Align::Left,
            );
        }
        let tip = if self.view.settings.telegraphs {
            "Try a night with telegraphs off: nobody shows their hand, minds change mid-round, and you can Watch."
        } else {
            "Telegraphs were off. Try them on to see what everyone means to do."
        };
        for (i, s) in self.text.wrap(tip, 4.8, r.w - 28.0).iter().enumerate() {
            self.text.put(
                s,
                vec2(r.x + 14.0, r.y + 128.0 + i as f32 * line_height(4.8)),
                4.8,
                alpha(LAVENDER, 0.9),
                Align::Left,
            );
        }
        self.chrome.button(
            AGAIN,
            ORANGE,
            self.hover_button == Some(Button::Again),
            true,
            true,
            self.clock,
        );
        self.text.put(
            "Another night",
            vec2(AGAIN.x + AGAIN.w / 2.0, AGAIN.y + 14.5),
            6.0,
            BANANA,
            Align::Centre,
        );
        self.chrome.button(
            AGAIN_FLIP,
            LAVENDER,
            self.hover_button == Some(Button::AgainFlipped),
            false,
            true,
            self.clock,
        );
        let flip = if self.view.settings.telegraphs {
            "...telegraphs off"
        } else {
            "...telegraphs on"
        };
        self.text.put(
            flip,
            vec2(AGAIN_FLIP.x + AGAIN_FLIP.w / 2.0, AGAIN_FLIP.y + 14.5),
            5.4,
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
    pub(super) fn crew_ids(&self) -> Vec<wnrpg_lantern::token::TokenId> {
        let mut crew: Vec<_> = self
            .view
            .crew()
            .map(|t| (super::world::crew_index(t.kind), t.id))
            .collect();
        crew.sort_unstable();
        crew.into_iter().map(|(_, id)| id).collect()
    }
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

/// What a kind is like, in a line, for the hover card.
#[must_use]
pub const fn kind_blurb(kind: Kind) -> &'static str {
    match kind {
        Kind::Lamplighter => "Carries a flame: lights lanterns, burns briar.",
        Kind::Hauler => "Strong: heaves two cells, clears briar by hand, carries at full speed.",
        Kind::Surveyor => "Sees far, throws switches from afar, whistles moths away.",
        Kind::Tram => "Keeps its schedule. Knocks aside anyone on the rails.",
        Kind::Moth => "Wants light, any light. Eats lanterns dry. Flies into fire.",
        Kind::Scrapper => "Wants salvage. Remembers kindness, and shoves.",
    }
}
