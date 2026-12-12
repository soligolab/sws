//! The layout of the bar chart, shared by the web and the LVGL panel (plan
//! `docs/plans/2026-12-10-grafici-trend-e-barre.md`, phase B1).
//!
//! Twin: `sws-editor/src/canvas/barChart/barLayout.ts`. Both run the cases of
//! `tests/fixtures/bar-layout.json`. Pure geometry: the plot area, the axes,
//! the ticks, the bars with their value and name, the thresholds and the
//! legend, relative to the corner of the object. The renderers (`BarChart.tsx`,
//! LVGL `barre.rs`) only draw what this gives.
//!
//! The bands that hold text follow the font size, with the formulas the panel
//! already used (22-10-2026): 18 + font under the columns, 25 + minor font for
//! the ticks, minor font + 4 for a legend row. With the font size 10 they are
//! the numbers the web had (28, 34, 13).
//!
//! Scales (decision Q28, 12-09-2026): side by side, each series has its own
//! scale (`min`/`max`, default 0..100); stacked, one shared scale. Ticks, the
//! zero line and the thresholds show only when one scale describes all bars.

use serde::{Deserialize, Serialize};

use crate::geometria_testo::corpo_secondario;
use crate::trend_measures::to_fixed;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutSeries {
    pub label: String,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    pub w: f64,
    pub h: f64,
    pub series: Vec<LayoutSeries>,
    /// One per series. A missing or non-finite value counts as 0.
    pub values: Vec<f64>,
    pub horizontal: bool,
    pub stacked: bool,
    /// Fraction of the slot left empty, kept in 0..0.9.
    pub gap: f64,
    pub show_values: bool,
    pub show_labels: bool,
    pub show_thresholds: bool,
    pub show_legend: bool,
    /// Number of ticks on the value axis; below 2, no ticks.
    pub ticks: u32,
    pub decimals: usize,
    pub unit: String,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub warn_low: Option<f64>,
    #[serde(default)]
    pub warn_high: Option<f64>,
    #[serde(default)]
    pub alarm_low: Option<f64>,
    #[serde(default)]
    pub alarm_high: Option<f64>,
    pub has_y_title: bool,
    pub font_size: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Anchor {
    Start,
    Middle,
    End,
}

/// What a text is: it gives the colour (and on the bar, the weight).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextRole {
    Value,
    OnBar,
    Label,
    Tick,
    Legend,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub x: f64,
    /// The baseline.
    pub y: f64,
    pub text: String,
    pub anchor: Anchor,
    pub size: f64,
    pub role: TextRole,
}

/// A bar (a segment, when stacked), with its value and its name under it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bar {
    pub index: usize,
    pub rect: Rect,
    pub radius: f64,
    pub value: Option<Text>,
    pub label: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThresholdKind {
    Warn,
    Alarm,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Threshold {
    pub kind: ThresholdKind,
    pub line: Line,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LegendItem {
    pub index: usize,
    pub swatch: Rect,
    pub text: Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TitlePoint {
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    pub plot: Rect,
    /// The value axis, then the zero line when there is one scale.
    pub axes: Vec<Line>,
    pub grid: Vec<Line>,
    pub ticks: Vec<Text>,
    pub bars: Vec<Bar>,
    pub thresholds: Vec<Threshold>,
    pub legend: Vec<LegendItem>,
    /// The centre of the Y title (`bar_y_label`), turned by −90°.
    pub y_title: Option<TitlePoint>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Scale {
    lo: f64,
    hi: f64,
}

impl Scale {
    fn frac(&self, v: f64) -> f64 {
        let span = if self.hi - self.lo == 0.0 {
            1.0
        } else {
            self.hi - self.lo
        };
        ((v - self.lo) / span).clamp(0.0, 1.0)
    }
}

/// The scale of one series side by side: its `min`/`max`, default 0..100.
fn series_scale(s: &LayoutSeries) -> Scale {
    let (lo, hi) = (s.min.unwrap_or(0.0), s.max.unwrap_or(100.0));
    if hi > lo {
        Scale { lo, hi }
    } else {
        Scale { lo: 0.0, hi: 100.0 }
    }
}

fn text(x: f64, y: f64, t: String, anchor: Anchor, size: f64, role: TextRole) -> Text {
    Text {
        x,
        y,
        text: t,
        anchor,
        size,
        role,
    }
}

pub fn layout(c: &Input) -> Layout {
    let corpo = c.font_size;
    let minor = corpo_secondario(corpo);
    let n = c.series.len();
    let vals: Vec<f64> = (0..n)
        .map(|i| {
            c.values
                .get(i)
                .copied()
                .filter(|v| v.is_finite())
                .unwrap_or(0.0)
        })
        .collect();
    let total: f64 = vals.iter().sum();
    let data_lo = vals.iter().copied().fold(0.0_f64, f64::min);
    let stacked_scale = Scale {
        lo: c.min.unwrap_or(data_lo.min(0.0)),
        hi: c.max.unwrap_or(total.max(1.0)),
    };
    let common = if c.stacked {
        Some(stacked_scale)
    } else if n == 0 {
        None
    } else {
        let first = series_scale(&c.series[0]);
        c.series
            .iter()
            .all(|s| series_scale(s) == first)
            .then_some(first)
    };

    let legend_row = minor + 4.0;
    let legend_h = if c.show_legend {
        n.div_ceil(2) as f64 * legend_row + 4.0
    } else {
        0.0
    };
    let ticks_visible = c.ticks > 1 && common.is_some();
    let pad_t = 20.0;
    let pad_b = (if !c.horizontal && c.show_labels {
        18.0 + corpo
    } else {
        8.0
    }) + legend_h;
    let pad_l = (if !c.horizontal && ticks_visible {
        25.0 + minor
    } else {
        8.0
    }) + if c.horizontal && c.show_labels {
        42.0
    } else {
        0.0
    };
    let pad_r = 8.0;
    let plot_w = (c.w - pad_l - pad_r).max(10.0);
    let plot_h = (c.h - pad_t - pad_b).max(10.0);
    let slot = (if c.horizontal { plot_h } else { plot_w })
        / if c.stacked { 1.0 } else { n.max(1) as f64 };
    let bar_w = slot * (1.0 - c.gap.clamp(0.0, 0.9));
    let (base_x, base_y) = (pad_l, pad_t);
    let axis_y = base_y + plot_h;

    let mut out = Layout {
        plot: Rect {
            x: base_x,
            y: base_y,
            w: plot_w,
            h: plot_h,
        },
        axes: vec![Line {
            x0: base_x,
            y0: base_y,
            x1: base_x,
            y1: axis_y,
        }],
        grid: Vec::new(),
        ticks: Vec::new(),
        bars: Vec::new(),
        thresholds: Vec::new(),
        legend: Vec::new(),
        y_title: c.has_y_title.then_some(TitlePoint {
            x: 10.0,
            y: base_y + plot_h / 2.0,
            size: corpo,
        }),
    };

    if let Some(sc) = common {
        let zf = sc.frac(0.0);
        out.axes.push(if c.horizontal {
            let zx = base_x + plot_w * zf;
            Line {
                x0: zx,
                y0: base_y,
                x1: zx,
                y1: axis_y,
            }
        } else {
            let zy = axis_y - plot_h * zf;
            Line {
                x0: base_x,
                y0: zy,
                x1: base_x + plot_w,
                y1: zy,
            }
        });
    }

    if let (true, Some(sc)) = (ticks_visible, common) {
        for i in 0..c.ticks {
            let f = i as f64 / (c.ticks - 1) as f64;
            let v = sc.lo + f * (sc.hi - sc.lo);
            let t = to_fixed(v, if v.abs() < 10.0 { c.decimals } else { 0 });
            if c.horizontal {
                let tx = base_x + plot_w * f;
                out.grid.push(Line {
                    x0: tx,
                    y0: base_y,
                    x1: tx,
                    y1: axis_y + 3.0,
                });
                out.ticks.push(text(
                    tx,
                    axis_y + minor + 3.0,
                    t,
                    Anchor::Middle,
                    minor,
                    TextRole::Tick,
                ));
            } else {
                let ty = axis_y - plot_h * f;
                out.grid.push(Line {
                    x0: base_x - 3.0,
                    y0: ty,
                    x1: base_x + plot_w,
                    y1: ty,
                });
                out.ticks.push(text(
                    base_x - 5.0,
                    ty + 3.0,
                    t,
                    Anchor::End,
                    minor,
                    TextRole::Tick,
                ));
            }
        }
    }

    for (i, s) in c.series.iter().enumerate() {
        let v = vals[i];
        let val_text = format!("{}{}", to_fixed(v, c.decimals), c.unit);
        if c.stacked {
            // One bar made of the segments, from the base: the shared scale.
            let before: f64 = vals[..i].iter().sum();
            let (f0, f1) = (stacked_scale.frac(before), stacked_scale.frac(before + v));
            if c.horizontal {
                let x0 = base_x + plot_w * f0.min(f1);
                let seg_w = plot_w * (f1 - f0).abs();
                let by = base_y + (plot_h - bar_w) / 2.0;
                out.bars.push(Bar {
                    index: i,
                    rect: Rect {
                        x: x0,
                        y: by,
                        w: seg_w,
                        h: bar_w,
                    },
                    radius: 0.0,
                    value: (c.show_values && seg_w > 26.0).then(|| {
                        text(
                            x0 + seg_w / 2.0,
                            by + bar_w / 2.0 + 4.0,
                            val_text.clone(),
                            Anchor::Middle,
                            corpo,
                            TextRole::OnBar,
                        )
                    }),
                    label: None,
                });
            } else {
                let y0 = axis_y - plot_h * f0.max(f1);
                let seg_h = plot_h * (f1 - f0).abs();
                let bx = base_x + (plot_w - bar_w) / 2.0;
                out.bars.push(Bar {
                    index: i,
                    rect: Rect {
                        x: bx,
                        y: y0,
                        w: bar_w,
                        h: seg_h,
                    },
                    radius: 0.0,
                    value: (c.show_values && seg_h > 12.0).then(|| {
                        text(
                            bx + bar_w / 2.0,
                            y0 + seg_h / 2.0 + 4.0,
                            val_text.clone(),
                            Anchor::Middle,
                            corpo,
                            TextRole::OnBar,
                        )
                    }),
                    label: None,
                });
            }
            continue;
        }
        // Side by side: one bar per series, from the zero of its own scale.
        let sc = series_scale(s);
        let (fv, zf) = (sc.frac(v), sc.frac(0.0));
        if c.horizontal {
            let (vx, zx) = (base_x + plot_w * fv, base_x + plot_w * zf);
            let (bx, bw) = (vx.min(zx), (vx - zx).abs());
            let by = base_y + i as f64 * slot + (slot - bar_w) / 2.0;
            let ty = by + bar_w / 2.0 + 4.0;
            out.bars.push(Bar {
                index: i,
                rect: Rect {
                    x: bx,
                    y: by,
                    w: bw,
                    h: bar_w,
                },
                radius: 2.0,
                value: c.show_values.then(|| {
                    if v < 0.0 {
                        text(
                            bx - 3.0,
                            ty,
                            val_text.clone(),
                            Anchor::End,
                            corpo,
                            TextRole::Value,
                        )
                    } else {
                        text(
                            bx + bw + 3.0,
                            ty,
                            val_text.clone(),
                            Anchor::Start,
                            corpo,
                            TextRole::Value,
                        )
                    }
                }),
                label: c.show_labels.then(|| {
                    text(
                        4.0,
                        ty,
                        s.label.clone(),
                        Anchor::Start,
                        corpo,
                        TextRole::Label,
                    )
                }),
            });
        } else {
            let bx = base_x + i as f64 * slot + (slot - bar_w) / 2.0;
            let (vy, zy) = (axis_y - plot_h * fv, axis_y - plot_h * zf);
            let (by, bh) = (vy.min(zy), (vy - zy).abs());
            let value_y = if v < 0.0 {
                by + bh + 11.0
            } else {
                (by - 3.0).max(base_y + 10.0)
            };
            out.bars.push(Bar {
                index: i,
                rect: Rect {
                    x: bx,
                    y: by,
                    w: bar_w,
                    h: bh,
                },
                radius: 2.0,
                value: c.show_values.then(|| {
                    text(
                        bx + bar_w / 2.0,
                        value_y,
                        val_text.clone(),
                        Anchor::Middle,
                        corpo,
                        TextRole::Value,
                    )
                }),
                label: c.show_labels.then(|| {
                    text(
                        bx + bar_w / 2.0,
                        axis_y + corpo + 4.0,
                        s.label.clone(),
                        Anchor::Middle,
                        corpo,
                        TextRole::Label,
                    )
                }),
            });
        }
    }

    // Thresholds: one scale only, and strictly inside it (on the edge a dashed
    // line would look like the edge itself).
    if let (true, Some(sc)) = (c.show_thresholds, common) {
        for (v, kind) in [
            (c.warn_high, ThresholdKind::Warn),
            (c.alarm_high, ThresholdKind::Alarm),
            (c.warn_low, ThresholdKind::Warn),
            (c.alarm_low, ThresholdKind::Alarm),
        ] {
            let Some(v) = v.filter(|v| *v > sc.lo && *v < sc.hi) else {
                continue;
            };
            let f = sc.frac(v);
            let line = if c.horizontal {
                let x = base_x + plot_w * f;
                Line {
                    x0: x,
                    y0: base_y,
                    x1: x,
                    y1: axis_y,
                }
            } else {
                let y = axis_y - plot_h * f;
                Line {
                    x0: base_x,
                    y0: y,
                    x1: base_x + plot_w,
                    y1: y,
                }
            };
            out.thresholds.push(Threshold { kind, line });
        }
    }

    // The legend: two columns under the chart.
    if c.show_legend {
        for (i, s) in c.series.iter().enumerate() {
            let lx = 6.0 + (i % 2) as f64 * (c.w / 2.0);
            let ly = c.h - legend_h + 2.0 + (i / 2) as f64 * legend_row;
            out.legend.push(LegendItem {
                index: i,
                swatch: Rect {
                    x: lx,
                    y: ly,
                    w: 8.0,
                    h: 8.0,
                },
                text: text(
                    lx + 12.0,
                    ly + 7.0,
                    s.label.clone(),
                    Anchor::Start,
                    minor,
                    TextRole::Legend,
                ),
            });
        }
    }
    out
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
            serde_json::from_str(include_str!("../../../../tests/fixtures/bar-layout.json"))
                .unwrap();
        assert!(fx.cases.len() >= 8);
        for k in fx.cases {
            let got = serde_json::to_value(layout(&k.input)).unwrap();
            if let Err(e) = same(&got, &k.layout, "layout") {
                panic!("{}: {e}", k.name);
            }
        }
    }

    #[test]
    fn a_value_that_is_not_a_number_counts_as_zero() {
        let mut c: Input = serde_json::from_value(serde_json::json!({
            "w": 240.0, "h": 180.0, "series": [{"label": "A"}], "values": [0.0],
            "horizontal": false, "stacked": false, "gap": 0.2, "showValues": true, "showLabels": true,
            "showThresholds": true, "showLegend": false, "ticks": 0, "decimals": 1, "unit": "",
            "hasYTitle": false, "fontSize": 10.0
        }))
        .unwrap();
        let zero = layout(&c);
        c.values = vec![f64::NAN];
        assert_eq!(layout(&c), zero);
        c.values = vec![];
        assert_eq!(layout(&c), zero);
    }
}
