//! The finger and the mouse on the trend: one state machine for the two engines
//! (plan `docs/plans/2026-12-10-grafici-trend-e-barre.md`, phase T1).
//!
//! Twin: `sws-editor/src/canvas/trendGesture.ts`. The cases are in
//! `tests/fixtures/trend-gestures.json` and both test suites read them: the
//! browser and the panel answer a gesture in the same way.
//!
//! The machine knows only pixels. The caller converts x to a time, draws the
//! reading and the zoom box, and changes the view. The rules:
//! - a tap pins the values window at that point; a tap far from the pinned line
//!   moves it there; a tap on the line (10 px) closes it;
//! - a finger drag reads the values; on release the window stays pinned;
//! - hold the finger still 500 ms, then drag: a zoom box;
//! - with a zoom, a drag pans (the mouse with Shift draws a zoom box);
//! - in markers mode a tap adds a marker, or removes the one under it.

use serde::Deserialize;

/// A move up to this distance on each axis is still a tap.
pub const MOVE_THRESHOLD_PX: f64 = 8.0;
/// Hold the finger still this long and the drag selects a zoom.
pub const HOLD_MS: u64 = 500;
/// The target of the finger is this much larger than the drawn line or button.
pub const FINGER_MARGIN_PX: f64 = 10.0;
/// The legend entries are text: a small margin only.
const LEGEND_MARGIN_PX: f64 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    fn contains(&self, x: f64, y: f64, m: f64) -> bool {
        x >= self.x - m && x <= self.x + self.w + m && y >= self.y - m && y <= self.y + self.h + m
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct LegendEntry {
    pub rect: Rect,
    pub index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Button {
    pub rect: Rect,
    pub id: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    /// The plot area: a tap outside it (and outside legend and buttons) does nothing.
    pub plot: Rect,
    pub legend: Vec<LegendEntry>,
    /// Buttons drawn in the chart (LVGL). On the web they are DOM buttons: empty.
    pub buttons: Vec<Button>,
    /// The x of the pinned window, or `None` when there is none or it is off the plot.
    pub pin_x: Option<f64>,
    pub marker_xs: Vec<f64>,
    pub markers_mode: bool,
    pub zoomed: bool,
    pub pan_enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PointerKind {
    #[default]
    Finger,
    Mouse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Idle,
    Pressed,
    Reading,
    Panning,
    Selecting,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct State {
    pub phase: Phase,
    pub x0: f64,
    pub y0: f64,
    pub x: f64,
    pub y: f64,
    pub t0: u64,
    pub kind: PointerKind,
    pub shift: bool,
}

impl State {
    /// A finger or a mouse button is down.
    pub fn down(&self) -> bool {
        self.phase != Phase::Idle
    }

    fn beyond(&self, x: f64, y: f64) -> bool {
        (x - self.x0).abs() > MOVE_THRESHOLD_PX || (y - self.y0).abs() > MOVE_THRESHOLD_PX
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    Down {
        x: f64,
        y: f64,
        t: u64,
        kind: PointerKind,
        #[serde(default)]
        shift: bool,
    },
    Move {
        x: f64,
        y: f64,
        t: u64,
    },
    Up {
        x: f64,
        y: f64,
        t: u64,
    },
    Tick {
        t: u64,
    },
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Effect {
    Read {
        x: f64,
    },
    ReadEnd,
    SelectBox {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
    },
    SelectEnd,
    Zoom {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        with_y: bool,
    },
    PanPreview {
        dx: f64,
    },
    PanCommit {
        dx: f64,
    },
    PanCancel,
    Pin {
        x: f64,
    },
    Unpin,
    Legend {
        index: usize,
    },
    Button {
        id: u32,
    },
    Marker {
        x: f64,
    },
    MarkerRemove {
        index: usize,
    },
}

/// What a tap at (x, y) does, in this order: legend, button, outside the plot,
/// marker, the pinned line, a new pin.
pub fn tap_at(x: f64, y: f64, c: &Context) -> Vec<Effect> {
    if let Some(l) = c
        .legend
        .iter()
        .find(|l| l.rect.contains(x, y, LEGEND_MARGIN_PX))
    {
        return vec![Effect::Legend { index: l.index }];
    }
    if let Some(b) = c
        .buttons
        .iter()
        .find(|b| b.rect.contains(x, y, FINGER_MARGIN_PX))
    {
        return vec![Effect::Button { id: b.id }];
    }
    if !c.plot.contains(x, y, 0.0) {
        return Vec::new();
    }
    if c.markers_mode {
        let mut best: Option<(usize, f64)> = None;
        for (i, mx) in c.marker_xs.iter().enumerate() {
            let d = (mx - x).abs();
            if d <= FINGER_MARGIN_PX && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        return match best {
            Some((index, _)) => vec![Effect::MarkerRemove { index }],
            None => vec![Effect::Marker { x }],
        };
    }
    if c.pin_x.is_some_and(|p| (x - p).abs() <= FINGER_MARGIN_PX) {
        return vec![Effect::Unpin];
    }
    vec![Effect::Pin { x }]
}

fn clamp_to_plot(x: f64, p: &Rect) -> f64 {
    x.max(p.x).min(p.x + p.w)
}

fn on_move(s: &State, x: f64, y: f64, t: u64, c: &Context) -> (State, Vec<Effect>) {
    let mut n = State { x, y, ..*s };
    let mut fx = Vec::new();
    match s.phase {
        Phase::Idle => return (*s, fx),
        Phase::Pressed => {
            if s.beyond(x, y) {
                let pan = c.zoomed && c.pan_enabled && !(s.kind == PointerKind::Mouse && s.shift);
                if pan {
                    n.phase = Phase::Panning;
                    if s.kind == PointerKind::Finger {
                        fx.push(Effect::ReadEnd);
                    }
                    fx.push(Effect::PanPreview { dx: x - s.x0 });
                } else if s.kind == PointerKind::Mouse {
                    n.phase = Phase::Selecting;
                    fx.push(Effect::SelectBox {
                        x0: s.x0,
                        y0: s.y0,
                        x1: x,
                        y1: y,
                    });
                } else {
                    n.phase = Phase::Reading;
                    fx.push(Effect::Read { x });
                }
            } else if s.kind == PointerKind::Finger {
                if t.saturating_sub(s.t0) >= HOLD_MS {
                    n.phase = Phase::Selecting;
                    fx.push(Effect::ReadEnd);
                    fx.push(Effect::SelectBox {
                        x0: s.x0,
                        y0: s.y0,
                        x1: x,
                        y1: y,
                    });
                } else {
                    fx.push(Effect::Read { x });
                }
            }
        }
        Phase::Reading => fx.push(Effect::Read { x }),
        Phase::Panning => fx.push(Effect::PanPreview { dx: x - s.x0 }),
        Phase::Selecting => fx.push(Effect::SelectBox {
            x0: s.x0,
            y0: s.y0,
            x1: x,
            y1: y,
        }),
    }
    (n, fx)
}

/// One event: the next state and what the caller must do, in order.
pub fn step(s: &State, e: &Event, c: &Context) -> (State, Vec<Effect>) {
    match *e {
        Event::Down {
            x,
            y,
            t,
            kind,
            shift,
        } => {
            let state = State {
                phase: Phase::Pressed,
                x0: x,
                y0: y,
                x,
                y,
                t0: t,
                kind,
                shift,
            };
            let fx = if kind == PointerKind::Finger {
                vec![Effect::Read { x }]
            } else {
                Vec::new()
            };
            (state, fx)
        }
        Event::Move { x, y, t } => on_move(s, x, y, t, c),
        Event::Tick { t } => {
            if s.phase == Phase::Pressed
                && s.kind == PointerKind::Finger
                && t.saturating_sub(s.t0) >= HOLD_MS
            {
                let n = State {
                    phase: Phase::Selecting,
                    ..*s
                };
                let fx = vec![
                    Effect::ReadEnd,
                    Effect::SelectBox {
                        x0: s.x0,
                        y0: s.y0,
                        x1: s.x,
                        y1: s.y,
                    },
                ];
                (n, fx)
            } else {
                (*s, Vec::new())
            }
        }
        Event::Up { x, y, t } => {
            if s.phase == Phase::Idle {
                return (*s, Vec::new());
            }
            // An up away from the last move counts as a move there first; only
            // its new state matters, not what it would draw.
            let m = if s.x != x || s.y != y {
                on_move(s, x, y, t, c).0
            } else {
                *s
            };
            let mut fx = Vec::new();
            match m.phase {
                Phase::Idle => {}
                Phase::Pressed => {
                    if m.kind == PointerKind::Finger {
                        fx.push(Effect::ReadEnd);
                    }
                    fx.extend(tap_at(m.x0, m.y0, c));
                }
                Phase::Reading => {
                    fx.push(Effect::ReadEnd);
                    if !c.markers_mode {
                        fx.push(Effect::Pin {
                            x: clamp_to_plot(m.x, &c.plot),
                        });
                    }
                }
                Phase::Panning => fx.push(Effect::PanCommit { dx: m.x - m.x0 }),
                Phase::Selecting => {
                    fx.push(Effect::SelectEnd);
                    if m.beyond(m.x, m.y) {
                        fx.push(Effect::Zoom {
                            x0: m.x0,
                            y0: m.y0,
                            x1: m.x,
                            y1: m.y,
                            with_y: (m.y - m.y0).abs() > MOVE_THRESHOLD_PX,
                        });
                    } else {
                        fx.extend(tap_at(m.x0, m.y0, c));
                    }
                }
            }
            (State::default(), fx)
        }
        Event::Cancel => {
            let mut fx = Vec::new();
            match s.phase {
                Phase::Reading => fx.push(Effect::ReadEnd),
                Phase::Pressed if s.kind == PointerKind::Finger => fx.push(Effect::ReadEnd),
                Phase::Panning => fx.push(Effect::PanCancel),
                Phase::Selecting => fx.push(Effect::SelectEnd),
                _ => {}
            }
            (State::default(), fx)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Case {
        name: String,
        #[serde(default)]
        context: Option<serde_json::Value>,
        events: Vec<Event>,
        effects: Vec<Vec<Effect>>,
        #[serde(rename = "final")]
        final_phase: Phase,
    }

    #[derive(Deserialize)]
    struct Fixture {
        base: serde_json::Value,
        cases: Vec<Case>,
    }

    #[test]
    fn the_cases_of_the_fixture() {
        let fx: Fixture = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/trend-gestures.json"
        ))
        .unwrap();
        for k in fx.cases {
            let mut ctx = fx.base.clone();
            if let (Some(serde_json::Value::Object(over)), serde_json::Value::Object(base)) =
                (k.context, &mut ctx)
            {
                for (key, v) in over {
                    base.insert(key, v);
                }
            }
            let ctx: Context = serde_json::from_value(ctx).unwrap();
            let mut state = State::default();
            let mut seen = Vec::new();
            for e in &k.events {
                let (s, fx) = step(&state, e, &ctx);
                state = s;
                seen.push(fx);
            }
            assert_eq!(seen, k.effects, "{}", k.name);
            assert_eq!(state.phase, k.final_phase, "{}", k.name);
        }
    }
}
