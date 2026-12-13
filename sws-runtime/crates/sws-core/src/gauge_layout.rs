//! The layout of the gauge, shared by the web and the LVGL panel (plan
//! `docs/plans/2026-12-12-revisione-gauge.md`, phase 1).
//!
//! Twin: `sws-editor/src/canvas/gauge/gaugeLayout.ts`. Both run the cases of
//! `tests/fixtures/gauge-layout.json`. Pure geometry: the arcs, the ticks, the
//! needle, the hub and the texts, relative to the corner of the object, in the
//! order of drawing. The renderers (`Gauge.tsx`, LVGL `gauge.rs`) only draw
//! what this gives.
//!
//! Without the new fields of phase 2 the layout is the web gauge of before
//! (12-12-2026): centre at 0.62 of the height, radius `min(0.38·w, 0.52·h)`,
//! a track of 10 px, a needle of 2 px. Phase 1 adds «?» for a value that is
//! not known, the mark of a value out of the scale, the true decimals, and
//! the flips inside the layout (the texts do not turn upside down). Before,
//! the panel drew an `lv_meter` that rounded the scale and the value to
//! integers, on a square of side `min(w, h)`.
//!
//! An angle is in degrees from north, clockwise. An arc goes clockwise from
//! `start` to `end`, with `start <= end`. A text `y` is its baseline.

use serde::{Deserialize, Serialize};

use crate::geometria_testo::{corpo_annotazione, corpo_secondario};
use crate::trend_measures::to_fixed;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub from: f64,
    pub to: f64,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    pub w: f64,
    pub h: f64,
    pub min: f64,
    pub max: f64,
    /// The value of the tag; `None` when it was never received or is not a
    /// number.
    #[serde(default)]
    pub value: Option<f64>,
    /// The value of `gauge_sp_tag`; `None` when there is none.
    #[serde(default)]
    pub setpoint: Option<f64>,
    #[serde(default)]
    pub start_angle: Option<f64>,
    #[serde(default)]
    pub end_angle: Option<f64>,
    #[serde(default)]
    pub flip_h: bool,
    #[serde(default)]
    pub flip_v: bool,
    /// `gauge_ticks`: the number of numbered ticks; 0 or 1: only min and max.
    #[serde(default)]
    pub ticks: Option<f64>,
    #[serde(default)]
    pub zones: Vec<Zone>,
    #[serde(default)]
    pub warn_low: Option<f64>,
    #[serde(default)]
    pub warn_high: Option<f64>,
    #[serde(default)]
    pub alarm_low: Option<f64>,
    #[serde(default)]
    pub alarm_high: Option<f64>,
    /// `fill`, the colour of the value arc; absent `#22c55e`.
    #[serde(default)]
    pub fill: Option<String>,
    /// `stroke` as the engine draws it (with the project colours).
    pub needle_color: String,
    /// `gauge_sp_color`; absent `#f59e0b`.
    #[serde(default)]
    pub sp_color: Option<String>,
    /// The `color` of the object, explicit only: unit, label and numbers.
    #[serde(default)]
    pub color: Option<String>,
    /// `color` as the engine draws it (the automatic tone of the page).
    pub value_color: String,
    /// `decimals`; absent 1.
    #[serde(default)]
    pub decimals: Option<f64>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    /// `show_value`; absent true.
    #[serde(default)]
    pub show_value: Option<bool>,
    #[serde(default)]
    pub font_size: Option<f64>,
    #[serde(default)]
    pub unit_font_size: Option<f64>,
    #[serde(default)]
    pub label_font_size: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Cap {
    Round,
    Butt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShapeRole {
    Track,
    Zone,
    Value,
    Tick,
    Threshold,
    Setpoint,
    Needle,
    Hub,
    Hole,
    OutOfRange,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Shape {
    Arc {
        role: ShapeRole,
        cx: f64,
        cy: f64,
        r: f64,
        start: f64,
        end: f64,
        width: f64,
        color: String,
        opacity: f64,
        cap: Cap,
    },
    Line {
        role: ShapeRole,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        width: f64,
        color: String,
        cap: Cap,
    },
    Circle {
        role: ShapeRole,
        cx: f64,
        cy: f64,
        r: f64,
        color: String,
    },
    Polygon {
        role: ShapeRole,
        /// x0, y0, x1, y1, …
        points: Vec<f64>,
        color: String,
    },
}

impl Shape {
    pub fn role(&self) -> ShapeRole {
        match self {
            Shape::Arc { role, .. }
            | Shape::Line { role, .. }
            | Shape::Circle { role, .. }
            | Shape::Polygon { role, .. } => *role,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextRole {
    Tick,
    Min,
    Max,
    Value,
    Unknown,
    Unit,
    Label,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Anchor {
    Start,
    Middle,
    End,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub role: TextRole,
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub anchor: Anchor,
    pub size: f64,
    pub bold: bool,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    /// In the order of drawing.
    pub shapes: Vec<Shape>,
    /// Drawn over the shapes.
    pub texts: Vec<Text>,
}

/// The fixed colours of the classic gauge (the web of before). Twin of
/// `GAUGE_COLORS`.
pub mod colors {
    pub const TRACK: &str = "#334155";
    pub const FILL: &str = "#22c55e";
    pub const TICK: &str = "#64748b";
    pub const NUMBER: &str = "#64748b";
    pub const TEXT: &str = "#94a3b8";
    pub const UNKNOWN: &str = "#94a3b8";
    pub const HOLE: &str = "#0f172a";
    pub const SETPOINT: &str = "#f59e0b";
    pub const WARN: &str = "#eab308";
    pub const ALARM: &str = "#ef4444";
}

const TRACK_WIDTH: f64 = 10.0;
const ZONE_OPACITY: f64 = 0.55;

fn is_integer(v: f64) -> bool {
    v.is_finite() && v.fract() == 0.0
}

/// The text of a scale number: an integer as it is, otherwise as JS writes
/// it. Twin of `gaugeNumberText`.
pub fn number_text(v: f64) -> String {
    if is_integer(v) {
        to_fixed(v, 0)
    } else {
        format!("{v}")
    }
}

/// The colour of a value against the thresholds, or `None`. Twin of
/// `thresholdColor` in `SvgCanvas.tsx`.
fn threshold_color(v: f64, i: &Input) -> Option<&'static str> {
    if i.alarm_high.is_some_and(|t| v >= t) || i.alarm_low.is_some_and(|t| v <= t) {
        return Some(colors::ALARM);
    }
    if i.warn_high.is_some_and(|t| v >= t) || i.warn_low.is_some_and(|t| v <= t) {
        return Some(colors::WARN);
    }
    None
}

fn finite(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite())
}

pub fn layout(i: &Input) -> Layout {
    let (w, h) = (i.w, i.h);
    let cx = w / 2.0;
    let cy = h * 0.62;
    let r = (w * 0.38).min(h * 0.52);
    let start_a = i.start_angle.unwrap_or(-135.0);
    let end_a = i.end_angle.unwrap_or(135.0);
    let sweep = end_a - start_a;
    let (min, max) = (i.min, i.max);
    let span = max - min;
    let frac = |v: f64| {
        if span == 0.0 {
            0.0
        } else {
            ((v - min) / span).clamp(0.0, 1.0)
        }
    };
    let angle_of = |v: f64| start_a + frac(v) * sweep;
    let polar = |rr: f64, a: f64| {
        let rad = (a - 90.0) * std::f64::consts::PI / 180.0;
        (cx + rr * rad.cos(), cy + rr * rad.sin())
    };
    let label_size = i.label_font_size.unwrap_or(11.0);
    let value_size = i.font_size.unwrap_or(20.0);
    let unit_size = i.unit_font_size.unwrap_or(11.0);
    let decimals = i.decimals.unwrap_or(1.0).round().clamp(0.0, 10.0) as usize;
    let mut shapes: Vec<Shape> = Vec::new();
    let mut texts: Vec<Text> = Vec::new();

    let arc = |shapes: &mut Vec<Shape>,
               role: ShapeRole,
               a: f64,
               b: f64,
               color: &str,
               opacity: f64,
               cap: Cap| {
        if a == b {
            return;
        }
        let (start, end) = if a < b { (a, b) } else { (b, a) };
        shapes.push(Shape::Arc {
            role,
            cx,
            cy,
            r,
            start,
            end,
            width: TRACK_WIDTH,
            color: color.to_string(),
            opacity,
            cap,
        });
    };
    #[allow(clippy::too_many_arguments)]
    let radial = |shapes: &mut Vec<Shape>,
                  role: ShapeRole,
                  a: f64,
                  r1: f64,
                  r2: f64,
                  width: f64,
                  color: &str,
                  cap: Cap| {
        let (x1, y1) = polar(r1, a);
        let (x2, y2) = polar(r2, a);
        shapes.push(Shape::Line {
            role,
            x1,
            y1,
            x2,
            y2,
            width,
            color: color.to_string(),
            cap,
        });
    };

    let known = finite(i.value);
    let value = known.unwrap_or(0.0);
    let arc_color: String = known
        .and_then(|v| threshold_color(v, i))
        .map(str::to_string)
        .or_else(|| i.fill.clone())
        .unwrap_or_else(|| colors::FILL.to_string());
    let number_color = i.color.clone().unwrap_or_else(|| colors::NUMBER.into());
    let text_color = i.color.clone().unwrap_or_else(|| colors::TEXT.into());

    // The track, the zones over it, then the ticks with their numbers.
    arc(
        &mut shapes,
        ShapeRole::Track,
        start_a,
        end_a,
        colors::TRACK,
        1.0,
        Cap::Round,
    );
    for z in &i.zones {
        if !z.from.is_finite() || !z.to.is_finite() {
            continue;
        }
        arc(
            &mut shapes,
            ShapeRole::Zone,
            angle_of(z.from),
            angle_of(z.to),
            &z.color,
            ZONE_OPACITY,
            Cap::Butt,
        );
    }
    let ticks = i.ticks.unwrap_or(0.0).round();
    if ticks > 1.0 {
        let n = ticks as usize;
        for k in 0..n {
            let f = k as f64 / (n - 1) as f64;
            let a = start_a + f * sweep;
            let v = min + f * span;
            radial(
                &mut shapes,
                ShapeRole::Tick,
                a,
                r - 7.0,
                r + 1.0,
                1.0,
                colors::TICK,
                Cap::Butt,
            );
            let (x, y) = polar(r + 13.0, a);
            texts.push(Text {
                role: TextRole::Tick,
                x,
                y: y + 3.0,
                text: if is_integer(v) {
                    to_fixed(v, 0)
                } else {
                    to_fixed(v, 1)
                },
                anchor: Anchor::Middle,
                size: corpo_annotazione(label_size),
                bold: false,
                color: number_color.clone(),
            });
        }
    }

    // The value arc, from the start of the scale to the value.
    let pct = frac(value);
    let value_angle = start_a + pct * sweep;
    if known.is_some() && pct > 0.0 {
        arc(
            &mut shapes,
            ShapeRole::Value,
            start_a,
            value_angle,
            &arc_color,
            1.0,
            Cap::Round,
        );
    }

    // The mark of a value out of the scale: a small triangle after the end of
    // the arc that the value passed, in the colour of the arc.
    if known.is_some() && span != 0.0 && (value > min.max(max) || value < min.min(max)) {
        let at_end = (value > max) == (max > min);
        let a = if at_end { end_a } else { start_a };
        let s = if sweep == 0.0 { 1.0 } else { sweep.signum() };
        let dir = if at_end { 1.0 } else { -1.0 } * s;
        let rad = a * std::f64::consts::PI / 180.0;
        let (tx, ty) = (rad.cos() * dir, rad.sin() * dir);
        let (nx, ny) = (rad.sin(), -rad.cos());
        let (ex, ey) = polar(r, a);
        let base = TRACK_WIDTH / 2.0 + 3.0;
        let (bx, by) = (ex + tx * base, ey + ty * base);
        let (px, py) = (bx + tx * 7.0, by + ty * 7.0);
        shapes.push(Shape::Polygon {
            role: ShapeRole::OutOfRange,
            points: vec![
                bx + nx * 4.5,
                by + ny * 4.5,
                px,
                py,
                bx - nx * 4.5,
                by - ny * 4.5,
            ],
            color: arc_color.clone(),
        });
    }

    // The ticks of the thresholds.
    for (v, c) in [
        (i.warn_low, colors::WARN),
        (i.warn_high, colors::WARN),
        (i.alarm_low, colors::ALARM),
        (i.alarm_high, colors::ALARM),
    ] {
        if let Some(v) = finite(v) {
            radial(
                &mut shapes,
                ShapeRole::Threshold,
                angle_of(v),
                r - 8.0,
                r + 2.0,
                2.0,
                c,
                Cap::Butt,
            );
        }
    }

    // The setpoint: a short segment across the arc.
    if let Some(sp) = finite(i.setpoint) {
        radial(
            &mut shapes,
            ShapeRole::Setpoint,
            angle_of(sp),
            r - 12.0,
            r + 6.0,
            2.5,
            i.sp_color.as_deref().unwrap_or(colors::SETPOINT),
            Cap::Round,
        );
    }

    // The needle and the hub. A value not known has no needle.
    if known.is_some() {
        let (x2, y2) = polar(r * 0.82, value_angle);
        let (x1, y1) = polar(r * 0.12, value_angle + 180.0);
        shapes.push(Shape::Line {
            role: ShapeRole::Needle,
            x1,
            y1,
            x2,
            y2,
            width: 2.0,
            color: i.needle_color.clone(),
            cap: Cap::Round,
        });
    }
    shapes.push(Shape::Circle {
        role: ShapeRole::Hub,
        cx,
        cy,
        r: 6.0,
        color: i.needle_color.clone(),
    });
    shapes.push(Shape::Circle {
        role: ShapeRole::Hole,
        cx,
        cy,
        r: 3.0,
        color: colors::HOLE.into(),
    });

    // Min and max under the ends of the arc, when there are no ticks. Before,
    // `gauge_ticks: 1` drew neither the ticks nor min and max.
    if ticks.is_nan() || ticks <= 1.0 {
        for (role, a, v) in [(TextRole::Min, start_a, min), (TextRole::Max, end_a, max)] {
            let (x, y) = polar(r + 14.0, a);
            texts.push(Text {
                role,
                x,
                y: y + 4.0,
                text: number_text(v),
                anchor: Anchor::Middle,
                size: corpo_secondario(label_size),
                bold: false,
                color: number_color.clone(),
            });
        }
    }

    // The value, the unit under it, the label at the top.
    if i.show_value != Some(false) {
        texts.push(Text {
            role: if known.is_some() {
                TextRole::Value
            } else {
                TextRole::Unknown
            },
            x: cx,
            y: cy + r * 0.35,
            text: match known {
                Some(v) => to_fixed(v, decimals),
                None => "?".into(),
            },
            anchor: Anchor::Middle,
            size: value_size,
            bold: true,
            color: if known.is_some() {
                i.value_color.clone()
            } else {
                colors::UNKNOWN.into()
            },
        });
        if let Some(u) = i.unit.as_deref().filter(|u| !u.is_empty()) {
            texts.push(Text {
                role: TextRole::Unit,
                x: cx,
                y: cy + r * 0.35 + (unit_size * 1.45).round(),
                text: u.to_string(),
                anchor: Anchor::Middle,
                size: unit_size,
                bold: false,
                color: text_color.clone(),
            });
        }
    }
    if let Some(l) = i.label.as_deref().filter(|l| !l.is_empty()) {
        texts.push(Text {
            role: TextRole::Label,
            x: cx,
            y: label_size + 3.0,
            text: l.to_string(),
            anchor: Anchor::Middle,
            size: label_size,
            bold: false,
            color: text_color,
        });
    }

    let out = Layout {
        cx,
        cy,
        r,
        shapes,
        texts,
    };
    if i.flip_h || i.flip_v {
        mirror(out, w, h, i.flip_h, i.flip_v)
    } else {
        out
    }
}

/// The flips (`flip_h`, `flip_v`): the shapes as in a mirror, the texts at
/// the mirrored place but not upside down. Around the vertical axis an angle
/// from north becomes its opposite, around the horizontal one `180 − a`; a
/// mirror turns the direction of an arc, so its two ends change place. Before
/// phase 1 the panel did this in `angoli_gauge`.
fn mirror(l: Layout, w: f64, h: f64, fh: bool, fv: bool) -> Layout {
    let mx = |x: f64| if fh { w - x } else { x };
    let my = |y: f64| if fv { h - y } else { y };
    let ma = |a: f64| {
        let mut r = a;
        if fh {
            r = -r;
        }
        if fv {
            r = 180.0 - r;
        }
        r
    };
    let shapes = l
        .shapes
        .into_iter()
        .map(|s| match s {
            Shape::Arc {
                role,
                cx,
                cy,
                r,
                start,
                end,
                width,
                color,
                opacity,
                cap,
            } => {
                // One mirror turns the direction, two give a half turn.
                let (a, b) = if fh != fv {
                    (ma(end), ma(start))
                } else {
                    (ma(start), ma(end))
                };
                // Keep `start` in [-180, 180), with `start <= end` as before.
                let shift = ((a + 180.0) / 360.0).floor() * 360.0;
                Shape::Arc {
                    role,
                    cx: mx(cx),
                    cy: my(cy),
                    r,
                    start: a - shift,
                    end: b - shift,
                    width,
                    color,
                    opacity,
                    cap,
                }
            }
            Shape::Line {
                role,
                x1,
                y1,
                x2,
                y2,
                width,
                color,
                cap,
            } => Shape::Line {
                role,
                x1: mx(x1),
                y1: my(y1),
                x2: mx(x2),
                y2: my(y2),
                width,
                color,
                cap,
            },
            Shape::Circle {
                role,
                cx,
                cy,
                r,
                color,
            } => Shape::Circle {
                role,
                cx: mx(cx),
                cy: my(cy),
                r,
                color,
            },
            Shape::Polygon {
                role,
                points,
                color,
            } => Shape::Polygon {
                role,
                points: points
                    .iter()
                    .enumerate()
                    .map(|(k, v)| if k % 2 == 0 { mx(*v) } else { my(*v) })
                    .collect(),
                color,
            },
        })
        .collect();
    let texts = l
        .texts
        .into_iter()
        .map(|t| Text {
            x: mx(t.x),
            // The middle of the text goes to the mirrored place: about 0.35
            // of the size over the baseline.
            y: if fv { h - t.y + 0.7 * t.size } else { t.y },
            anchor: match (fh, t.anchor) {
                (true, Anchor::Start) => Anchor::End,
                (true, Anchor::End) => Anchor::Start,
                (_, a) => a,
            },
            ..t
        })
        .collect();
    Layout {
        cx: mx(l.cx),
        cy: my(l.cy),
        r: l.r,
        shapes,
        texts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[derive(Deserialize)]
    struct Case {
        name: String,
        input: Input,
        layout: Value,
    }

    #[derive(Deserialize)]
    struct Fixture {
        cases: Vec<Case>,
    }

    /// The two values are the same JSON, with numbers within 1e-6.
    fn same(a: &Value, b: &Value, path: &str) -> Result<(), String> {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => {
                let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
                if (x - y).abs() <= 1e-6 {
                    Ok(())
                } else {
                    Err(format!("{path}: {x} != {y}"))
                }
            }
            (Value::Array(x), Value::Array(y)) => {
                if x.len() != y.len() {
                    return Err(format!("{path}: {} items != {}", x.len(), y.len()));
                }
                x.iter()
                    .zip(y)
                    .enumerate()
                    .try_for_each(|(i, (p, q))| same(p, q, &format!("{path}[{i}]")))
            }
            (Value::Object(x), Value::Object(y)) => {
                let mut keys: Vec<&String> = x.keys().chain(y.keys()).collect();
                keys.sort();
                keys.dedup();
                keys.into_iter().try_for_each(|k| {
                    same(
                        x.get(k).unwrap_or(&Value::Null),
                        y.get(k).unwrap_or(&Value::Null),
                        &format!("{path}.{k}"),
                    )
                })
            }
            _ if a == b => Ok(()),
            _ => Err(format!("{path}: {a} != {b}")),
        }
    }

    #[test]
    fn the_cases_of_the_fixture() {
        let fx: Fixture =
            serde_json::from_str(include_str!("../../../../tests/fixtures/gauge-layout.json"))
                .unwrap();
        assert!(fx.cases.len() >= 15);
        for k in fx.cases {
            let got = serde_json::to_value(layout(&k.input)).unwrap();
            if let Err(e) = same(&got, &k.layout, "layout") {
                panic!("{}: {e}", k.name);
            }
        }
    }

    fn base() -> Input {
        Input {
            w: 160.0,
            h: 140.0,
            min: 0.0,
            max: 100.0,
            value: Some(42.5),
            needle_color: "#e2e8f0".into(),
            value_color: "#e2e8f0".into(),
            ..Default::default()
        }
    }

    fn text(l: &Layout, role: TextRole) -> Option<String> {
        l.texts
            .iter()
            .find(|t| t.role == role)
            .map(|t| t.text.clone())
    }

    #[test]
    fn the_value_has_the_true_decimals() {
        let l = layout(&Input {
            min: 49.0,
            max: 51.0,
            value: Some(50.3),
            ..base()
        });
        assert_eq!(text(&l, TextRole::Value).as_deref(), Some("50.3"));
        assert_eq!(text(&l, TextRole::Min).as_deref(), Some("49"));
    }

    #[test]
    fn a_value_not_known_is_a_question_mark_without_needle() {
        let l = layout(&Input {
            value: Some(f64::NAN),
            ..base()
        });
        assert_eq!(text(&l, TextRole::Unknown).as_deref(), Some("?"));
        assert!(!l.shapes.iter().any(|s| s.role() == ShapeRole::Needle));
        assert_eq!(
            l,
            layout(&Input {
                value: None,
                ..base()
            })
        );
    }

    fn arc_of(l: &Layout, role: ShapeRole) -> Option<(f64, f64)> {
        l.shapes.iter().find_map(|s| match s {
            Shape::Arc {
                role: r,
                start,
                end,
                ..
            } if *r == role => Some((*start, *end)),
            _ => None,
        })
    }

    #[test]
    fn a_mirror_moves_an_arc_that_is_not_symmetric() {
        // From noon to 3 o'clock (0…90): mirrored around the vertical axis it
        // goes from 9 o'clock to noon (−90…0); around the horizontal one,
        // `180 − a`, from 3 to 6 o'clock (90…180). Before phase 1 the panel
        // did this in `angoli_gauge`.
        let quarter = Input {
            start_angle: Some(0.0),
            end_angle: Some(90.0),
            ..base()
        };
        let track = |fh, fv| {
            arc_of(
                &layout(&Input {
                    flip_h: fh,
                    flip_v: fv,
                    ..quarter.clone()
                }),
                ShapeRole::Track,
            )
        };
        assert_eq!(track(false, false), Some((0.0, 90.0)));
        assert_eq!(track(true, false), Some((-90.0, 0.0)));
        assert_eq!(track(false, true), Some((90.0, 180.0)));
        assert_eq!(track(true, true), Some((-180.0, -90.0)));
    }

    #[test]
    fn one_mirror_turns_the_direction_two_do_not() {
        // The value arc starts at the end of the minimum. A symmetric arc
        // mirrored once does not move, but the minimum goes to the other end.
        let v = |fh, fv| {
            arc_of(
                &layout(&Input {
                    flip_h: fh,
                    flip_v: fv,
                    value: Some(25.0),
                    ..base()
                }),
                ShapeRole::Value,
            )
            .unwrap()
        };
        let (s, e) = v(false, false);
        assert_eq!((s, e), (-135.0, -67.5));
        assert_eq!(v(true, false), (67.5, 135.0));
        // Two mirrors are a half turn: the value arc turns by 180°.
        assert_eq!(v(true, true), (45.0, 112.5));
    }

    #[test]
    fn the_scale_numbers() {
        assert_eq!(number_text(50.0), "50");
        assert_eq!(number_text(-0.0), "0");
        assert_eq!(number_text(49.5), "49.5");
    }
}
