// The default of each drawing field of the gauge, by style (phase 2 of
// docs/plans/2026-12-12-revisione-gauge.md). A field that is absent in the
// project takes the value of the style, and the properties panel shows it in
// grey: changing the style does not write anything in the file (the model of
// the slider, `aspettoStile`).
//
// Phase 2 knows only the classic style: the web gauge of before. The twin is
// `sws-core/src/gauge_style.rs`; both run the `styles` cases of
// `tests/fixtures/gauge-layout.json`.

export type GaugeCapName = "round" | "flat";
export type GaugeNeedleShape = "line" | "tapered" | "triangle" | "none";
export type GaugeValuePosition = "below" | "center";
export type GaugeLabelPosition = "top" | "bottom";

export interface GaugeStyleDefaults {
  startAngle: number;
  endAngle: number;
  /** Px. */
  trackThickness: number;
  trackCap: GaugeCapName;
  trackColor: string;
  /** 0-100. */
  zoneOpacity: number;
  needleShape: GaugeNeedleShape;
  /** Px. */
  needleWidth: number;
  /** Percent of the radius. */
  needleLength: number;
  /** Px, the radius of the hub; 0: no hub. */
  hubSize: number;
  /** Minor ticks between two major ones. */
  minorTicks: number;
  /** Px; the minor ticks are half as long. */
  tickLength: number;
  /** Px. */
  tickWidth: number;
  tickColor: string;
  tickLabels: boolean;
  /** Null: no dial, no bezel. */
  dialColor: string | null;
  bezelColor: string | null;
  /** Px. */
  bezelWidth: number;
  valuePosition: GaugeValuePosition;
  labelPosition: GaugeLabelPosition;
}

/** The defaults of a style for a gauge of radius `r` (the defaults of the
 *  styles of the next phases depend on the radius). An unknown style is the
 *  classic one. */
export function gaugeStyleDefaults(_style: string | undefined, _r: number): GaugeStyleDefaults {
  return {
    startAngle: -135,
    endAngle: 135,
    trackThickness: 10,
    trackCap: "round",
    trackColor: "#334155",
    zoneOpacity: 55,
    needleShape: "line",
    needleWidth: 2,
    needleLength: 82,
    hubSize: 6,
    minorTicks: 0,
    tickLength: 8,
    tickWidth: 1,
    tickColor: "#64748b",
    tickLabels: true,
    dialColor: null,
    bezelColor: null,
    bezelWidth: 0,
    valuePosition: "below",
    labelPosition: "top",
  };
}
