// The layout of the gauge (phase 1 of docs/plans/2026-12-12-revisione-gauge.md).
//
// The browser and the panel draw the gauge from this layout: the web in SVG
// (`Gauge.tsx`), LVGL on a canvas (`sws-lvgl-viewer/src/gauge.rs`). The twin
// is `sws-core/src/gauge_layout.rs`; both run the cases of
// `tests/fixtures/gauge-layout.json`.
//
// Without the new fields of phase 2 the layout is the web gauge of before
// (12-12-2026, `SvgCanvas.tsx`): centre at 0.62 of the height, radius
// min(0.38·w, 0.52·h), a track of 10 px, a needle of 2 px. Phase 1 adds:
// «?» for a value that is not known, the mark of a value out of the scale,
// the true decimals, and the flips inside the layout (the texts do not turn
// upside down).
//
// Coordinates are relative to the corner of the object. An angle is in
// degrees from north, clockwise. An arc goes clockwise from `start` to `end`,
// with `start <= end`. A text `y` is its baseline.

import { corpoAnnotazione, corpoSecondario } from "../geometriaTesto";
import { toFixed } from "../trendMeasures";

export interface GaugeZone {
  from: number;
  to: number;
  color: string;
}

export interface GaugeInput {
  w: number;
  h: number;
  min: number;
  max: number;
  /** The value of the tag; null when it was never received or is not a number. */
  value: number | null;
  /** The value of `gauge_sp_tag`; null when there is none. */
  setpoint?: number | null;
  startAngle?: number;
  endAngle?: number;
  flipH?: boolean;
  flipV?: boolean;
  /** `gauge_ticks`: the number of numbered ticks; 0 or 1: only min and max. */
  ticks?: number;
  zones?: GaugeZone[];
  warnLow?: number;
  warnHigh?: number;
  alarmLow?: number;
  alarmHigh?: number;
  /** `fill`, the colour of the value arc; absent #22c55e. */
  fill?: string;
  /** `stroke` as the engine draws it (with the project colours). */
  needleColor: string;
  /** `gauge_sp_color`; absent #f59e0b. */
  spColor?: string;
  /** The `color` of the object, explicit only: unit, label and numbers. */
  color?: string;
  /** `color` as the engine draws it (the automatic tone of the page). */
  valueColor: string;
  /** `decimals`; absent 1. */
  decimals?: number;
  unit?: string;
  label?: string;
  /** `show_value`; absent true. */
  showValue?: boolean;
  fontSize?: number;
  unitFontSize?: number;
  labelFontSize?: number;
}

export type GaugeCap = "round" | "butt";

export type GaugeShape =
  | {
      kind: "arc";
      role: "track" | "zone" | "value";
      cx: number;
      cy: number;
      r: number;
      start: number;
      end: number;
      width: number;
      color: string;
      opacity: number;
      cap: GaugeCap;
    }
  | {
      kind: "line";
      role: "tick" | "threshold" | "setpoint" | "needle";
      x1: number;
      y1: number;
      x2: number;
      y2: number;
      width: number;
      color: string;
      cap: GaugeCap;
    }
  | { kind: "circle"; role: "hub" | "hole"; cx: number; cy: number; r: number; color: string }
  | { kind: "polygon"; role: "outOfRange"; points: number[]; color: string };

export type GaugeTextRole = "tick" | "min" | "max" | "value" | "unknown" | "unit" | "label";
export type GaugeAnchor = "start" | "middle" | "end";

export interface GaugeText {
  role: GaugeTextRole;
  x: number;
  y: number;
  text: string;
  anchor: GaugeAnchor;
  size: number;
  bold: boolean;
  color: string;
}

export interface GaugeLayout {
  cx: number;
  cy: number;
  r: number;
  /** In the order of drawing. */
  shapes: GaugeShape[];
  /** Drawn over the shapes. */
  texts: GaugeText[];
}

/** The fixed colours of the classic gauge (the web of before). */
export const GAUGE_COLORS = {
  track: "#334155",
  fill: "#22c55e",
  tick: "#64748b",
  number: "#64748b",
  text: "#94a3b8",
  unknown: "#94a3b8",
  hole: "#0f172a",
  setpoint: "#f59e0b",
  warn: "#eab308",
  alarm: "#ef4444",
} as const;

const TRACK_WIDTH = 10;
const ZONE_OPACITY = 0.55;

/** The text of a scale number: an integer as it is, otherwise as JS writes it. */
export function gaugeNumberText(v: number): string {
  return Number.isInteger(v) ? toFixed(v, 0) : String(v);
}

/** The colour of a value against the thresholds, or null. Twin of
 *  `thresholdColor` in `SvgCanvas.tsx`. */
function thresholdColor(v: number, i: GaugeInput): string | null {
  if (i.alarmHigh !== undefined && i.alarmHigh !== null && v >= i.alarmHigh) return GAUGE_COLORS.alarm;
  if (i.alarmLow !== undefined && i.alarmLow !== null && v <= i.alarmLow) return GAUGE_COLORS.alarm;
  if (i.warnHigh !== undefined && i.warnHigh !== null && v >= i.warnHigh) return GAUGE_COLORS.warn;
  if (i.warnLow !== undefined && i.warnLow !== null && v <= i.warnLow) return GAUGE_COLORS.warn;
  return null;
}

function clamp(v: number, lo: number, hi: number): number {
  return Math.max(lo, Math.min(hi, v));
}

function finite(v: number | null | undefined): v is number {
  return typeof v === "number" && Number.isFinite(v);
}

export function gaugeLayout(i: GaugeInput): GaugeLayout {
  const { w, h } = i;
  const cx = w / 2;
  const cy = h * 0.62;
  const R = Math.min(w * 0.38, h * 0.52);
  const START = i.startAngle ?? -135;
  const END = i.endAngle ?? 135;
  const SWEEP = END - START;
  const { min, max } = i;
  const span = max - min;
  const frac = (v: number) => (span === 0 ? 0 : clamp((v - min) / span, 0, 1));
  const angleOf = (v: number) => START + frac(v) * SWEEP;
  const polar = (r: number, a: number) => {
    const rad = ((a - 90) * Math.PI) / 180;
    return { x: cx + r * Math.cos(rad), y: cy + r * Math.sin(rad) };
  };
  const labelSize = i.labelFontSize ?? 11;
  const valueSize = i.fontSize ?? 20;
  const unitSize = i.unitFontSize ?? 11;
  const decimals = clamp(Math.round(i.decimals ?? 1), 0, 10);
  const shapes: GaugeShape[] = [];
  const texts: GaugeText[] = [];

  const arc = (role: "track" | "zone" | "value", a: number, b: number, color: string, opacity: number, cap: GaugeCap) => {
    if (a === b) return;
    const [start, end] = a < b ? [a, b] : [b, a];
    shapes.push({ kind: "arc", role, cx, cy, r: R, start, end, width: TRACK_WIDTH, color, opacity, cap });
  };
  const radial = (role: "tick" | "threshold" | "setpoint", a: number, r1: number, r2: number, width: number, color: string, cap: GaugeCap) => {
    const p = polar(r1, a);
    const q = polar(r2, a);
    shapes.push({ kind: "line", role, x1: p.x, y1: p.y, x2: q.x, y2: q.y, width, color, cap });
  };

  const known = finite(i.value);
  const value = known ? (i.value as number) : 0;
  const arcColor = (known ? thresholdColor(value, i) : null) ?? i.fill ?? GAUGE_COLORS.fill;
  const numberColor = i.color ?? GAUGE_COLORS.number;
  const textColor = i.color ?? GAUGE_COLORS.text;

  // The track, the zones over it, then the ticks with their numbers.
  arc("track", START, END, GAUGE_COLORS.track, 1, "round");
  for (const z of i.zones ?? []) {
    if (!finite(z.from) || !finite(z.to)) continue;
    arc("zone", angleOf(z.from), angleOf(z.to), z.color, ZONE_OPACITY, "butt");
  }
  const ticks = Math.round(i.ticks ?? 0);
  if (ticks > 1) {
    for (let k = 0; k < ticks; k++) {
      const f = k / (ticks - 1);
      const a = START + f * SWEEP;
      const v = min + f * span;
      radial("tick", a, R - 7, R + 1, 1, GAUGE_COLORS.tick, "butt");
      const p = polar(R + 13, a);
      texts.push({
        role: "tick",
        x: p.x,
        y: p.y + 3,
        text: Number.isInteger(v) ? toFixed(v, 0) : toFixed(v, 1),
        anchor: "middle",
        size: corpoAnnotazione(labelSize),
        bold: false,
        color: numberColor,
      });
    }
  }

  // The value arc, from the start of the scale to the value.
  const pct = frac(value);
  const valueAngle = START + pct * SWEEP;
  if (known && pct > 0) arc("value", START, valueAngle, arcColor, 1, "round");

  // The mark of a value out of the scale: a small triangle after the end of
  // the arc that the value passed, in the colour of the arc.
  if (known && span !== 0 && (value > Math.max(min, max) || value < Math.min(min, max))) {
    const atEnd = (value > max) === (max > min);
    const a = atEnd ? END : START;
    const dir = (atEnd ? 1 : -1) * Math.sign(SWEEP || 1);
    const rad = (a * Math.PI) / 180;
    const t = { x: Math.cos(rad) * dir, y: Math.sin(rad) * dir };
    const n = { x: Math.sin(rad), y: -Math.cos(rad) };
    const e = polar(R, a);
    const base = TRACK_WIDTH / 2 + 3;
    const b = { x: e.x + t.x * base, y: e.y + t.y * base };
    const tip = { x: b.x + t.x * 7, y: b.y + t.y * 7 };
    shapes.push({
      kind: "polygon",
      role: "outOfRange",
      points: [b.x + n.x * 4.5, b.y + n.y * 4.5, tip.x, tip.y, b.x - n.x * 4.5, b.y - n.y * 4.5],
      color: arcColor,
    });
  }

  // The ticks of the thresholds.
  const thresholds: [number | undefined, string][] = [
    [i.warnLow, GAUGE_COLORS.warn],
    [i.warnHigh, GAUGE_COLORS.warn],
    [i.alarmLow, GAUGE_COLORS.alarm],
    [i.alarmHigh, GAUGE_COLORS.alarm],
  ];
  for (const [v, c] of thresholds) {
    if (finite(v)) radial("threshold", angleOf(v), R - 8, R + 2, 2, c, "butt");
  }

  // The setpoint: a short segment across the arc.
  if (finite(i.setpoint)) {
    radial("setpoint", angleOf(i.setpoint), R - 12, R + 6, 2.5, i.spColor ?? GAUGE_COLORS.setpoint, "round");
  }

  // The needle and the hub. A value not known has no needle.
  if (known) {
    const tip = polar(R * 0.82, valueAngle);
    const tail = polar(R * 0.12, valueAngle + 180);
    shapes.push({ kind: "line", role: "needle", x1: tail.x, y1: tail.y, x2: tip.x, y2: tip.y, width: 2, color: i.needleColor, cap: "round" });
  }
  shapes.push({ kind: "circle", role: "hub", cx, cy, r: 6, color: i.needleColor });
  shapes.push({ kind: "circle", role: "hole", cx, cy, r: 3, color: GAUGE_COLORS.hole });

  // Min and max under the ends of the arc, when there are no ticks. Before,
  // `gauge_ticks: 1` drew neither the ticks nor min and max.
  if (!(ticks > 1)) {
    for (const [role, a, v] of [["min", START, min], ["max", END, max]] as const) {
      const p = polar(R + 14, a);
      texts.push({
        role,
        x: p.x,
        y: p.y + 4,
        text: gaugeNumberText(v),
        anchor: "middle",
        size: corpoSecondario(labelSize),
        bold: false,
        color: numberColor,
      });
    }
  }

  // The value, the unit under it, the label at the top.
  if (i.showValue !== false) {
    texts.push({
      role: known ? "value" : "unknown",
      x: cx,
      y: cy + R * 0.35,
      text: known ? toFixed(value, decimals) : "?",
      anchor: "middle",
      size: valueSize,
      bold: true,
      color: known ? i.valueColor : GAUGE_COLORS.unknown,
    });
    if (i.unit) {
      texts.push({
        role: "unit",
        x: cx,
        y: cy + R * 0.35 + Math.round(unitSize * 1.45),
        text: i.unit,
        anchor: "middle",
        size: unitSize,
        bold: false,
        color: textColor,
      });
    }
  }
  if (i.label) {
    texts.push({
      role: "label",
      x: cx,
      y: labelSize + 3,
      text: i.label,
      anchor: "middle",
      size: labelSize,
      bold: false,
      color: textColor,
    });
  }

  const out = { cx, cy, r: R, shapes, texts };
  return i.flipH || i.flipV ? mirror(out, w, h, !!i.flipH, !!i.flipV) : out;
}

/** The flips (`flip_h`, `flip_v`): the shapes as in a mirror, the texts at
 *  the mirrored place but not upside down. Around the vertical axis an angle
 *  from north becomes its opposite, around the horizontal one `180 − a`; a
 *  mirror turns the direction of an arc, so its two ends change place. */
function mirror(l: GaugeLayout, w: number, h: number, fh: boolean, fv: boolean): GaugeLayout {
  const mx = (x: number) => (fh ? w - x : x);
  const my = (y: number) => (fv ? h - y : y);
  const ma = (a: number) => {
    let r = a;
    if (fh) r = -r;
    if (fv) r = 180 - r;
    return r;
  };
  const shapes = l.shapes.map((s): GaugeShape => {
    switch (s.kind) {
      case "arc": {
        // One mirror turns the direction, two give a half turn.
        const [a, b] = fh !== fv ? [ma(s.end), ma(s.start)] : [ma(s.start), ma(s.end)];
        // Keep `start` in [-180, 180), with `start <= end` as before.
        const shift = Math.floor((a + 180) / 360) * 360;
        return { ...s, cx: mx(s.cx), cy: my(s.cy), start: a - shift, end: b - shift };
      }
      case "line":
        return { ...s, x1: mx(s.x1), y1: my(s.y1), x2: mx(s.x2), y2: my(s.y2) };
      case "circle":
        return { ...s, cx: mx(s.cx), cy: my(s.cy) };
      case "polygon":
        return { ...s, points: s.points.map((v, k) => (k % 2 === 0 ? mx(v) : my(v))) };
    }
  });
  const texts = l.texts.map((t): GaugeText => ({
    ...t,
    x: mx(t.x),
    // The middle of the text goes to the mirrored place: about 0.35 of the
    // size over the baseline.
    y: fv ? h - t.y + 0.7 * t.size : t.y,
    anchor: fh && t.anchor !== "middle" ? (t.anchor === "start" ? "end" : "start") : t.anchor,
  }));
  return { cx: mx(l.cx), cy: my(l.cy), r: l.r, shapes, texts };
}
