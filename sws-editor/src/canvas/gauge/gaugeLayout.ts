// The layout of the gauge (phases 1 to 3 of docs/plans/2026-12-12-revisione-gauge.md).
//
// The browser and the panel draw the gauge from this layout: the web in SVG
// (`Gauge.tsx`), LVGL on a canvas (`sws-lvgl-viewer/src/gauge.rs`). The twin
// is `sws-core/src/gauge_layout.rs`; both run the cases of
// `tests/fixtures/gauge-layout.json`.
//
// Without the drawing fields the layout is the web gauge of before
// (12-12-2026, `SvgCanvas.tsx`): centre at 0.62 of the height, radius
// min(0.38·w, 0.52·h), a track of 10 px, a needle of 2 px. Phase 1 added «?»
// for a value that is not known, the mark of a value out of the scale, the
// true decimals, and the flips inside the layout (the texts do not turn upside
// down). Phase 2 adds the drawing fields: an absent field takes the value of
// the style (`gaugeStyle.ts`). The ticks of `gauge_ticks` have round values
// (`niceAxis`), with minor ticks between them; under 120 px of side there are
// no minor ticks and no tick numbers, and a number that touches another one is
// not drawn. Phase 3 adds the styles arc and ring (`gaugeStyle.ts`): their own
// centre and radius, the value large in the centre and made smaller until it
// fits in the circle, the marks of the thresholds and the setpoint out of the
// track, and a warning sign over the value in warning and in alarm.
//
// Coordinates are relative to the corner of the object. An angle is in
// degrees from north, clockwise. An arc goes clockwise from `start` to `end`,
// with `start <= end`. A text `y` is its baseline.

import { corpoAnnotazione, corpoSecondario } from "../geometriaTesto";
import { niceAxis } from "../niceTicks";
import { estimateTextWidth } from "../textWidth";
import { toFixed } from "../trendMeasures";
import {
  gaugeGeometry,
  gaugeStyleDefaults,
  type GaugeCapName,
  type GaugeGeometry,
  type GaugeLabelPosition,
  type GaugeNeedleShape,
  type GaugeValuePosition,
} from "./gaugeStyle";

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
  /** Where the needle and the value arc are while they move to `value`
   *  (`transition_duration_ms`); absent: at `value`. The text and the colour
   *  follow `value`. */
  needleValue?: number | null;
  /** The value of `gauge_sp_tag`; null when there is none. */
  setpoint?: number | null;
  /** `gauge_style`; absent: classic. */
  style?: string;
  /** The page background is dark (or not known); false: a light page. The
   *  «auto» colours of a style follow it. Absent: dark. */
  darkPage?: boolean;
  startAngle?: number;
  endAngle?: number;
  flipH?: boolean;
  flipV?: boolean;
  /** `gauge_ticks`: about how many numbered ticks, with round values; 0 or 1:
   *  only min and max. */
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
  // The drawing fields of phase 2: absent, the value of the style.
  trackThickness?: number;
  trackCap?: GaugeCapName;
  trackColor?: string;
  zoneOpacity?: number;
  needleShape?: GaugeNeedleShape;
  needleWidth?: number;
  needleLength?: number;
  hubSize?: number;
  minorTicks?: number;
  tickLength?: number;
  tickWidth?: number;
  tickColor?: string;
  tickLabels?: boolean;
  dialColor?: string;
  bezelColor?: string;
  bezelWidth?: number;
  valuePosition?: GaugeValuePosition;
  labelPosition?: GaugeLabelPosition;
}

export type GaugeCap = "round" | "butt";

export type GaugeShape =
  | {
      kind: "arc";
      role: "bezel" | "track" | "zone" | "value";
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
      role: "minorTick" | "tick" | "threshold" | "setpoint" | "needle" | "warnMark";
      x1: number;
      y1: number;
      x2: number;
      y2: number;
      width: number;
      color: string;
      cap: GaugeCap;
    }
  | { kind: "circle"; role: "dial" | "hub" | "hole" | "warnMark"; cx: number; cy: number; r: number; color: string }
  | { kind: "polygon"; role: "outOfRange" | "needle" | "setpoint" | "warn"; points: number[]; color: string };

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

/** The width in px of a text at a size in px. */
export type GaugeMeasure = (text: string, size: number) => number;

/** The fixed colours of the gauge. */
export const GAUGE_COLORS = {
  fill: "#22c55e",
  number: "#64748b",
  text: "#94a3b8",
  unknown: "#94a3b8",
  hole: "#0f172a",
  /** The «!» in the warning sign. */
  warnMark: "#111827",
  setpoint: "#f59e0b",
  warn: "#eab308",
  alarm: "#ef4444",
} as const;

/** Under this side (px) there are no minor ticks and no tick numbers. */
export const GAUGE_SMALL_SIDE = 120;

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

/** A number of the input, or the default when it is absent or not a number. */
function num(v: number | null | undefined, d: number): number {
  return finite(v) ? v : d;
}

/** The centre and the radius of the scale of a gauge: they depend on the
 *  style and, for the arc and the ring, on the place of the label. */
export function gaugeGeometryOf(i: GaugeInput): GaugeGeometry {
  const labelPosition = i.labelPosition ?? gaugeStyleDefaults(i.style, 0).labelPosition;
  const band = i.label ? num(i.labelFontSize, 11) + 4 : 0;
  return gaugeGeometry(i.style, i.w, i.h, labelPosition === "top" ? band : 0, labelPosition === "bottom" ? band : 0);
}

export function gaugeLayout(i: GaugeInput, measure: GaugeMeasure = estimateTextWidth): GaugeLayout {
  const { w, h } = i;
  const { cx, cy, r: R } = gaugeGeometryOf(i);
  const s = gaugeStyleDefaults(i.style, R, i.darkPage !== false);
  const START = num(i.startAngle, s.startAngle);
  const END = num(i.endAngle, s.endAngle);
  const SWEEP = END - START;
  const { min, max } = i;
  const span = max - min;
  const frac = (v: number) => (span === 0 ? 0 : clamp((v - min) / span, 0, 1));
  const angleOf = (v: number) => START + frac(v) * SWEEP;
  const polar = (r: number, a: number) => {
    const rad = ((a - 90) * Math.PI) / 180;
    return { x: cx + r * Math.cos(rad), y: cy + r * Math.sin(rad) };
  };
  const labelSize = num(i.labelFontSize, 11);
  const valueSize = num(i.fontSize, 20);
  const unitSize = num(i.unitFontSize, 11);
  const decimals = clamp(Math.round(num(i.decimals, 1)), 0, 10);

  // The drawing fields, inside sensible limits.
  const T = clamp(num(i.trackThickness, s.trackThickness), 1, Math.max(1, R));
  const cap: GaugeCap = (i.trackCap ?? s.trackCap) === "flat" ? "butt" : "round";
  const trackColor = i.trackColor ?? s.trackColor;
  const zoneOpacity = clamp(num(i.zoneOpacity, s.zoneOpacity), 0, 100) / 100;
  const needleShape = i.needleShape ?? s.needleShape;
  const needleWidth = clamp(num(i.needleWidth, s.needleWidth), 0.5, Math.max(0.5, R / 2));
  const needleLength = (clamp(num(i.needleLength, s.needleLength), 10, 130) / 100) * R;
  const hub = clamp(num(i.hubSize, s.hubSize), 0, R / 2);
  const small = Math.min(w, h) < GAUGE_SMALL_SIDE;
  const minor = small ? 0 : clamp(Math.round(num(i.minorTicks, s.minorTicks)), 0, 9);
  const tickLength = clamp(num(i.tickLength, s.tickLength), 0, Math.max(0, R));
  const tickWidth = clamp(num(i.tickWidth, s.tickWidth), 0.5, 10);
  const tickColor = i.tickColor ?? s.tickColor;
  const tickLabels = i.tickLabels ?? s.tickLabels;
  const dialColor = i.dialColor ?? s.dialColor;
  const bezelColor = i.bezelColor ?? s.bezelColor;
  const bezelWidth = clamp(num(i.bezelWidth, s.bezelWidth), 0, 20);
  const valuePosition = i.valuePosition ?? s.valuePosition;
  const labelPosition = i.labelPosition ?? s.labelPosition;

  // The radii of the parts, from the track: with the track of 10 px they are
  // the numbers of before (ticks from R−7 to R+1, numbers at R+13).
  const inner = R - T / 2;
  const outer = R + T / 2;
  const tickIn = inner - 2;
  const scaleOut = Math.max(outer, tickIn + tickLength);
  const numbersR = scaleOut + 8;
  const dialR = outer + 4;

  const shapes: GaugeShape[] = [];
  const texts: GaugeText[] = [];

  const arc = (role: "bezel" | "track" | "zone" | "value", a: number, b: number, r: number, width: number, color: string, opacity: number, c: GaugeCap) => {
    if (a === b) return;
    const [start, end] = a < b ? [a, b] : [b, a];
    shapes.push({ kind: "arc", role, cx, cy, r, start, end, width, color, opacity, cap: c });
  };
  const radial = (role: "minorTick" | "tick" | "threshold" | "setpoint", a: number, r1: number, r2: number, width: number, color: string, c: GaugeCap) => {
    const p = polar(r1, a);
    const q = polar(r2, a);
    shapes.push({ kind: "line", role, x1: p.x, y1: p.y, x2: q.x, y2: q.y, width, color, cap: c });
  };
  /** A number that touches one already written is not written (with 2 px of air). */
  const boxes: { l: number; r: number; t: number; b: number }[] = [];
  const fits = (x: number, y: number, text: string, size: number) => {
    const half = measure(text, size) / 2;
    const box = { l: x - half - 1, r: x + half + 1, t: y - size * 0.8 - 1, b: y + size * 0.2 + 1 };
    if (boxes.some((o) => box.l < o.r && o.l < box.r && box.t < o.b && o.t < box.b)) return false;
    boxes.push(box);
    return true;
  };

  const known = finite(i.value);
  const value = known ? (i.value as number) : 0;
  const shown = known && finite(i.needleValue) ? (i.needleValue as number) : value;
  const arcColor = (known ? thresholdColor(value, i) : null) ?? i.fill ?? GAUGE_COLORS.fill;
  const numberColor = i.color ?? s.numberColor;
  const textColor = i.color ?? s.textColor;

  // The dial and its bezel, under everything.
  if (dialColor) shapes.push({ kind: "circle", role: "dial", cx, cy, r: dialR, color: dialColor });
  if (bezelColor && bezelWidth > 0) arc("bezel", 0, 360, dialR + bezelWidth / 2, bezelWidth, bezelColor, 1, "butt");

  // The track, the zones over it, then the ticks with their numbers.
  arc("track", START, END, R, T, trackColor, 1, cap);
  for (const z of i.zones ?? []) {
    if (!finite(z.from) || !finite(z.to)) continue;
    arc("zone", angleOf(z.from), angleOf(z.to), R, T, z.color, zoneOpacity, "butt");
  }
  const ticks = Math.round(num(i.ticks, 0));
  const lo = Math.min(min, max);
  const hi = Math.max(min, max);
  if (ticks > 1 && span !== 0) {
    const axis = niceAxis(lo, hi, ticks, false, false);
    if (minor > 0) {
      const step = axis.step / (minor + 1);
      const last = Math.floor(hi / step + 1e-9);
      for (let k = Math.ceil(lo / step - 1e-9); k <= last; k++) {
        if (k % (minor + 1) === 0) continue;
        radial("minorTick", angleOf(k * step), tickIn, tickIn + tickLength / 2, tickWidth, tickColor, "butt");
      }
    }
    for (const t of axis.ticks) {
      const a = angleOf(t.value);
      radial("tick", a, tickIn, tickIn + tickLength, tickWidth, tickColor, "butt");
      if (!tickLabels || small) continue;
      // The middle of the number goes out of the scale by half of its box in
      // that direction: a wide number at the side does not touch the track.
      // At the top it is R + 13, as before phase 2.
      const size = corpoAnnotazione(labelSize);
      const rad = (a * Math.PI) / 180;
      const half = (Math.abs(Math.sin(rad)) * measure(t.text, size)) / 2 + (Math.abs(Math.cos(rad)) * size) / 2;
      const p = polar(scaleOut + 3.5 + half, a);
      if (!fits(p.x, p.y + 3, t.text, size)) continue;
      texts.push({ role: "tick", x: p.x, y: p.y + 3, text: t.text, anchor: "middle", size, bold: false, color: numberColor });
    }
  }

  // The value arc, from the start of the scale to the value.
  const pct = frac(shown);
  const valueAngle = START + pct * SWEEP;
  if (known && pct > 0) arc("value", START, valueAngle, R, T, arcColor, 1, cap);

  // The mark of a value out of the scale: a small triangle after the end of
  // the arc that the value passed, in the colour of the arc.
  if (known && span !== 0 && (value > hi || value < lo)) {
    const atEnd = (value > max) === (max > min);
    const a = atEnd ? END : START;
    const dir = (atEnd ? 1 : -1) * Math.sign(SWEEP || 1);
    const rad = (a * Math.PI) / 180;
    const t = { x: Math.cos(rad) * dir, y: Math.sin(rad) * dir };
    const n = { x: Math.sin(rad), y: -Math.cos(rad) };
    const e = polar(R, a);
    const base = T / 2 + 3;
    const b = { x: e.x + t.x * base, y: e.y + t.y * base };
    const tip = { x: b.x + t.x * 7, y: b.y + t.y * 7 };
    shapes.push({
      kind: "polygon",
      role: "outOfRange",
      points: [b.x + n.x * 4.5, b.y + n.y * 4.5, tip.x, tip.y, b.x - n.x * 4.5, b.y - n.y * 4.5],
      color: arcColor,
    });
  }

  // The ticks of the thresholds, across the track or out of it.
  const outside = s.marks === "outside";
  const thresholds: [number | undefined, string][] = [
    [i.warnLow, GAUGE_COLORS.warn],
    [i.warnHigh, GAUGE_COLORS.warn],
    [i.alarmLow, GAUGE_COLORS.alarm],
    [i.alarmHigh, GAUGE_COLORS.alarm],
  ];
  for (const [v, c] of thresholds) {
    if (!finite(v)) continue;
    if (outside) radial("threshold", angleOf(v), outer + 1, outer + 5, 2, c, "butt");
    else radial("threshold", angleOf(v), inner - 3, outer - 3, 2, c, "butt");
  }

  // The setpoint: a short segment across the track, or a small triangle out
  // of it with its point towards the track.
  if (finite(i.setpoint)) {
    const a = angleOf(i.setpoint);
    const color = i.spColor ?? GAUGE_COLORS.setpoint;
    if (outside) {
      const tip = polar(outer + 2, a);
      const b1 = polar(outer + 8, a - 4);
      const b2 = polar(outer + 8, a + 4);
      shapes.push({ kind: "polygon", role: "setpoint", points: [tip.x, tip.y, b1.x, b1.y, b2.x, b2.y], color });
    } else {
      radial("setpoint", a, inner - 7, outer + 1, 2.5, color, "round");
    }
  }

  // The needle and the hub. A value not known has no needle.
  if (known) {
    const rad = (valueAngle * Math.PI) / 180;
    const n = { x: Math.cos(rad), y: Math.sin(rad) };
    if (needleShape === "line") {
      const tip = polar(needleLength, valueAngle);
      const tail = polar(R * 0.12, valueAngle + 180);
      shapes.push({ kind: "line", role: "needle", x1: tail.x, y1: tail.y, x2: tip.x, y2: tip.y, width: needleWidth, color: i.needleColor, cap: "round" });
    } else if (needleShape === "tapered") {
      // A thin kite: wide at the hub, a point at the tip, a short tail.
      const tip = polar(needleLength, valueAngle);
      const tail = polar(R * 0.2, valueAngle + 180);
      shapes.push({
        kind: "polygon",
        role: "needle",
        points: [tip.x, tip.y, cx + n.x * needleWidth, cy + n.y * needleWidth, tail.x, tail.y, cx - n.x * needleWidth, cy - n.y * needleWidth],
        color: i.needleColor,
      });
    } else if (needleShape === "triangle") {
      // A pointer out of the track, its point towards the centre.
      const size = Math.max(8, 4 * needleWidth);
      const tip = polar(outer + 1, valueAngle);
      const b = polar(outer + 1 + size, valueAngle);
      const half = size * 0.55;
      shapes.push({
        kind: "polygon",
        role: "needle",
        points: [tip.x, tip.y, b.x + n.x * half, b.y + n.y * half, b.x - n.x * half, b.y - n.y * half],
        color: i.needleColor,
      });
    }
  }
  if (hub > 0) {
    shapes.push({ kind: "circle", role: "hub", cx, cy, r: hub, color: i.needleColor });
    shapes.push({ kind: "circle", role: "hole", cx, cy, r: hub / 2, color: GAUGE_COLORS.hole });
  }

  // Min and max under the ends of the arc, when there are no ticks. Before,
  // `gauge_ticks: 1` drew neither the ticks nor min and max.
  if (!(ticks > 1) && tickLabels) {
    for (const [role, a, v] of [["min", START, min], ["max", END, max]] as const) {
      const p = polar(numbersR + 1, a);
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

  // The value, the unit under it, the label at the top or at the bottom.
  // In the centre the value, the unit and the place of the warning sign are
  // one block in the middle of the circle, made smaller until the widest
  // value of the scale fits in it (never under 6 px).
  const sign = Math.max(3, 0.13 * R);
  const warnColor = s.warnSign && known ? thresholdColor(value, i) : null;
  let warnY = cy;
  if (i.showValue !== false) {
    const text = known ? toFixed(value, decimals) : "?";
    let vs = valueSize;
    let us = unitSize;
    let y: number;
    let uy: number;
    if (valuePosition === "center") {
      const ri = Math.max(1, inner - 2);
      const widest = Math.max(measure(text, valueSize), measure(toFixed(min, decimals), valueSize), measure(toFixed(max, decimals), valueSize));
      const unitW = i.unit ? measure(i.unit, unitSize) : 0;
      const signH = s.warnSign ? 1.7 * sign + 2 : 0;
      const varH = 0.72 * valueSize + (i.unit ? 0.25 * valueSize + 0.72 * unitSize : 0);
      let k = 1;
      if (widest > 0) k = Math.min(k, (1.7 * ri) / widest);
      if (unitW > 0) k = Math.min(k, (1.2 * ri) / unitW);
      k = Math.min(k, Math.max(0, 1.2 * ri - signH) / varH);
      vs = Math.min(valueSize, Math.max(6, valueSize * k));
      us = Math.min(unitSize, Math.max(6, unitSize * k));
      const blockH = signH + 0.72 * vs + (i.unit ? 0.25 * vs + 0.72 * us : 0);
      y = cy - blockH / 2 + signH + 0.72 * vs;
      uy = y + 0.25 * vs + 0.72 * us;
    } else {
      y = cy + R * 0.35;
      uy = y + Math.round(unitSize * 1.45);
    }
    warnY = y - 0.72 * vs - 2 - 0.7 * sign;
    texts.push({
      role: known ? "value" : "unknown",
      x: cx,
      y,
      text,
      anchor: "middle",
      size: vs,
      bold: true,
      color: known ? i.valueColor : GAUGE_COLORS.unknown,
    });
    if (i.unit) {
      texts.push({ role: "unit", x: cx, y: uy, text: i.unit, anchor: "middle", size: us, bold: false, color: textColor });
    }
  }
  if (i.label) {
    texts.push({
      role: "label",
      x: cx,
      y: labelPosition === "bottom" ? h - Math.max(3, labelSize * 0.25) : labelSize + 3,
      text: i.label,
      anchor: "middle",
      size: labelSize,
      bold: false,
      color: textColor,
    });
  }

  const out = { cx, cy, r: R, shapes, texts };
  const done = i.flipH || i.flipV ? mirror(out, w, h, !!i.flipH, !!i.flipV) : out;
  // The warning sign goes after the flips: it stays upright, at the
  // mirrored place.
  if (warnColor) {
    const x = i.flipH ? w - cx : cx;
    const y = i.flipV ? h - warnY : warnY;
    done.shapes.push(...warnSign(x, y, sign, warnColor));
  }
  return done;
}

/** The warning sign: a triangle of the colour of the threshold, its middle at
 *  (x, y), with a «!» drawn as a line and a dot (the same on the two engines
 *  at any size, also under the 6 px of the smallest font of the panel). */
function warnSign(x: number, y: number, s: number, color: string): GaugeShape[] {
  return [
    { kind: "polygon", role: "warn", points: [x, y - s, x + 0.95 * s, y + 0.7 * s, x - 0.95 * s, y + 0.7 * s], color },
    { kind: "line", role: "warnMark", x1: x, y1: y - 0.45 * s, x2: x, y2: y + 0.2 * s, width: Math.max(1, 0.22 * s), color: GAUGE_COLORS.warnMark, cap: "butt" },
    { kind: "circle", role: "warnMark", cx: x, cy: y + 0.45 * s, r: Math.max(0.6, 0.13 * s), color: GAUGE_COLORS.warnMark },
  ];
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

/** The ease of the movement of the needle (`transition_duration_ms`): fast at
 *  the start, slow at the end, as the CSS `ease-out` of the other objects.
 *  `t` from 0 to 1. Twin of `ease` in `gauge_layout.rs`. */
export function gaugeEase(t: number): number {
  const u = clamp(t, 0, 1);
  return 1 - (1 - u) ** 3;
}
