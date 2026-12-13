//! The default of each drawing field of the gauge, by style (phase 2 of
//! `docs/plans/2026-12-12-revisione-gauge.md`).
//!
//! A field that is absent in the project takes the value of the style, and the
//! properties panel shows it in grey: changing the style does not write
//! anything in the file (the model of the slider).
//!
//! Phase 2 knows only the classic style: the web gauge of before. Twin:
//! `sws-editor/src/canvas/gauge/gaugeStyle.ts`. Both run the `styles` cases of
//! `tests/fixtures/gauge-layout.json`.

use serde::{Deserialize, Serialize};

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
}

/// The defaults of a style for a gauge of radius `r` (the defaults of the
/// styles of the next phases depend on the radius). An unknown style is the
/// classic one. Twin of `gaugeStyleDefaults`.
pub fn defaults(_style: Option<&str>, _r: f64) -> Defaults {
    Defaults {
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Case {
        style: Option<String>,
        r: f64,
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
                defaults(k.style.as_deref(), k.r),
                k.defaults,
                "style {:?}, r {}",
                k.style,
                k.r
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
