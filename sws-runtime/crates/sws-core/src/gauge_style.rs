//! The default of each drawing field of the gauge, by style (phases 2 and 3
//! of `docs/plans/2026-12-12-revisione-gauge.md`).
//!
//! A field that is absent in the project takes the value of the style, and the
//! properties panel shows it in grey: changing the style does not write
//! anything in the file (the model of the slider).
//!
//! Phase 3 adds the arc and the ring: the value large in the centre, no
//! needle, the marks of the thresholds out of the track, the warning sign.
//! Some of their colours are «auto»: they follow the luminance of the page
//! background (dark or light page), as the text of the objects does (Q18).
//! Twin: `sws-editor/src/canvas/gauge/gaugeStyle.ts`. Both run the `styles`
//! cases of `tests/fixtures/gauge-layout.json`.

use serde::{Deserialize, Serialize};

/// The style of `gauge_style`. Twin of `GaugeStyleName`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleName {
    Classic,
    Arc,
    Ring,
}

impl StyleName {
    /// An unknown or absent text is the classic. Twin of `gaugeStyleName`.
    pub fn of(style: Option<&str>) -> Self {
        match style {
            Some("arc") => Self::Arc,
            Some("ring") => Self::Ring,
            _ => Self::Classic,
        }
    }
}

/// Where the marks of the thresholds and the setpoint go: across the track
/// (classic) or out of it. Twin of `GaugeMarks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Marks {
    Across,
    Outside,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CapName {
    Round,
    Flat,
}

impl CapName {
    /// The value of `gauge_track_cap`; another text: `None` (the style).
    pub fn from_field(v: Option<&str>) -> Option<Self> {
        match v? {
            "round" => Some(Self::Round),
            "flat" => Some(Self::Flat),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NeedleShape {
    Line,
    Tapered,
    Triangle,
    None,
}

impl NeedleShape {
    /// The value of `gauge_needle_shape`; another text: `None` (the style).
    pub fn from_field(v: Option<&str>) -> Option<Self> {
        match v? {
            "line" => Some(Self::Line),
            "tapered" => Some(Self::Tapered),
            "triangle" => Some(Self::Triangle),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ValuePosition {
    Below,
    Center,
}

impl ValuePosition {
    /// The value of `gauge_value_position`; another text: `None` (the style).
    pub fn from_field(v: Option<&str>) -> Option<Self> {
        match v? {
            "below" => Some(Self::Below),
            "center" => Some(Self::Center),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LabelPosition {
    Top,
    Bottom,
}

impl LabelPosition {
    /// The value of `gauge_label_position`; another text: `None` (the style).
    pub fn from_field(v: Option<&str>) -> Option<Self> {
        match v? {
            "top" => Some(Self::Top),
            "bottom" => Some(Self::Bottom),
            _ => None,
        }
    }
}

/// Twin of `GaugeStyleDefaults`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Defaults {
    pub start_angle: f64,
    pub end_angle: f64,
    /// Px.
    pub track_thickness: f64,
    pub track_cap: CapName,
    pub track_color: String,
    /// 0-100.
    pub zone_opacity: f64,
    pub needle_shape: NeedleShape,
    /// Px.
    pub needle_width: f64,
    /// Percent of the radius.
    pub needle_length: f64,
    /// Px, the radius of the hub; 0: no hub.
    pub hub_size: f64,
    /// Minor ticks between two major ones.
    pub minor_ticks: f64,
    /// Px; the minor ticks are half as long.
    pub tick_length: f64,
    /// Px.
    pub tick_width: f64,
    pub tick_color: String,
    pub tick_labels: bool,
    /// `None`: no dial.
    pub dial_color: Option<String>,
    /// `None`: no bezel.
    pub bezel_color: Option<String>,
    /// Px.
    pub bezel_width: f64,
    pub value_position: ValuePosition,
    pub label_position: LabelPosition,
    // Not fields: what the style does.
    /// The unit and the label, without `color`.
    pub text_color: String,
    /// The numbers of the scale, without `color`.
    pub number_color: String,
    pub marks: Marks,
    /// A triangle with «!» over the value, in warning and in alarm: the
    /// meaning is not only in the colour (ISA-101).
    pub warn_sign: bool,
}

/// A value at 0.1 px, as `Math.round(v * 10) / 10` of the twin: the default
/// of a size that follows the radius.
fn tenth(v: f64) -> f64 {
    (v * 10.0 + 0.5).floor() / 10.0
}

/// The defaults of a style for a gauge of radius `r`, on a dark or a light
/// page. Twin of `gaugeStyleDefaults`.
pub fn defaults(style: Option<&str>, r: f64, dark_page: bool) -> Defaults {
    let classic = Defaults {
        start_angle: -135.0,
        end_angle: 135.0,
        track_thickness: 10.0,
        track_cap: CapName::Round,
        track_color: "#334155".into(),
        zone_opacity: 55.0,
        needle_shape: NeedleShape::Line,
        needle_width: 2.0,
        needle_length: 82.0,
        hub_size: 6.0,
        minor_ticks: 0.0,
        tick_length: 8.0,
        tick_width: 1.0,
        tick_color: "#64748b".into(),
        tick_labels: true,
        dial_color: None,
        bezel_color: None,
        bezel_width: 0.0,
        value_position: ValuePosition::Below,
        label_position: LabelPosition::Top,
        text_color: "#94a3b8".into(),
        number_color: "#64748b".into(),
        marks: Marks::Across,
        warn_sign: false,
    };
    let name = StyleName::of(style);
    if name == StyleName::Classic {
        return classic;
    }
    let tone = |dark: &str, light: &str| if dark_page { dark } else { light }.to_string();
    let modern = Defaults {
        start_angle: -120.0,
        end_angle: 120.0,
        track_thickness: tenth(0.24 * r),
        track_color: tone("#1e293b", "#cbd5e1"),
        needle_shape: NeedleShape::None,
        hub_size: 0.0,
        tick_color: tone("#94a3b8", "#475569"),
        value_position: ValuePosition::Center,
        label_position: LabelPosition::Bottom,
        text_color: tone("#94a3b8", "#475569"),
        number_color: tone("#94a3b8", "#475569"),
        marks: Marks::Outside,
        warn_sign: true,
        ..classic
    };
    if name == StyleName::Arc {
        return modern;
    }
    // The ring: a full turn, so min and max would be at the same place.
    Defaults {
        start_angle: 0.0,
        end_angle: 360.0,
        track_thickness: tenth(0.2 * r),
        track_cap: CapName::Flat,
        tick_labels: false,
        ..modern
    }
}

/// The centre and the radius of the scale. Twin of `GaugeGeometry`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
}

/// The centre and the radius of the scale in a box of w × h. `label_top` and
/// `label_bottom` are the heights of the band of a label at that side (0: no
/// label there). The classic does not look at them: it is the web gauge of
/// before. The arc keeps a label at the bottom in the gap between its ends;
/// the ring keeps the label out of its circle. Twin of `gaugeGeometry`.
pub fn geometry(
    style: Option<&str>,
    w: f64,
    h: f64,
    label_top: f64,
    label_bottom: f64,
) -> Geometry {
    let cx = w / 2.0;
    match StyleName::of(style) {
        StyleName::Classic => Geometry {
            cx,
            cy: h * 0.62,
            r: (w * 0.38).min(h * 0.52),
        },
        StyleName::Arc => {
            let area_h = (h - label_top).max(1.0);
            Geometry {
                cx,
                cy: label_top + area_h * 0.58,
                r: (w * 0.38).min(area_h * 0.44).max(1.0),
            }
        }
        StyleName::Ring => {
            let area_h = (h - label_top - label_bottom).max(1.0);
            Geometry {
                cx,
                cy: label_top + area_h / 2.0,
                r: (w * 0.36)
                    .min(h * 0.36)
                    .min((area_h / 2.0 - 2.0) / 1.1)
                    .max(1.0),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Case {
        style: Option<String>,
        r: f64,
        #[serde(rename = "darkPage")]
        dark_page: bool,
        defaults: Defaults,
    }

    #[derive(Deserialize)]
    struct Fixture {
        styles: Vec<Case>,
    }

    #[test]
    fn the_styles_of_the_fixture() {
        let fx: Fixture =
            serde_json::from_str(include_str!("../../../../tests/fixtures/gauge-layout.json"))
                .unwrap();
        assert!(!fx.styles.is_empty());
        for k in fx.styles {
            assert_eq!(
                defaults(k.style.as_deref(), k.r, k.dark_page),
                k.defaults,
                "style {:?}, r {}, dark {}",
                k.style,
                k.r,
                k.dark_page
            );
        }
    }

    #[test]
    fn the_fields_read_only_known_values() {
        assert_eq!(CapName::from_field(Some("flat")), Some(CapName::Flat));
        assert_eq!(CapName::from_field(Some("square")), None);
        assert_eq!(
            NeedleShape::from_field(Some("none")),
            Some(NeedleShape::None)
        );
        assert_eq!(NeedleShape::from_field(None), None);
        assert_eq!(
            ValuePosition::from_field(Some("center")),
            Some(ValuePosition::Center)
        );
        assert_eq!(
            LabelPosition::from_field(Some("bottom")),
            Some(LabelPosition::Bottom)
        );
    }
}
