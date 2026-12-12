// The layout of the bar chart, shared by the web and the LVGL panel (plan
// docs/plans/2026-12-10-grafici-trend-e-barre.md, phase B1).
//
// Pure geometry, no React: the plot area, the axes, the ticks, the bars, the
// texts, the thresholds and the legend, relative to the corner of the object.
// The panel has the same function in Rust (`sws-core/src/bar_layout.rs`), and
// both run the cases of tests/fixtures/bar-layout.json. The two renderers
// (`BarChart.tsx`, LVGL `barre.rs`) only draw what this gives.
//
// The bands that hold text follow the font size, with the formulas the panel
// already used (22-10-2026): 18 + font under the columns, 25 + minor font for
// the ticks, minor font + 4 for a legend row. With the font size 10 they are
// the numbers the web had (28, 34, 13).
//
// Scales (decision Q28, 12-09-2026): side by side, each series has its own
// scale (`min`/`max`, default 0..100); stacked, one shared scale. Ticks, the
// zero line and the thresholds show only when one scale describes all bars.
import { corpoSecondario } from "@/canvas/geometriaTesto";
import { toFixed } from "@/canvas/trendMeasures";

export interface BarLayoutSeries {
  label: string;
  min?: number | null;
  max?: number | null;
}

export interface BarLayoutInput {
  w: number;
  h: number;
  series: BarLayoutSeries[];
  /** One per series. A missing or non-numeric value counts as 0. */
  values: number[];
  horizontal: boolean;
  stacked: boolean;
  /** Fraction of the slot left empty, kept in 0..0.9. */
  gap: number;
  showValues: boolean;
  showLabels: boolean;
  showThresholds: boolean;
  showLegend: boolean;
  /** Number of ticks on the value axis; below 2, no ticks. */
  ticks: number;
  decimals: number;
  unit: string;
  min?: number | null;
  max?: number | null;
  warnLow?: number | null;
  warnHigh?: number | null;
  alarmLow?: number | null;
  alarmHigh?: number | null;
  hasYTitle: boolean;
  fontSize: number;
}

export interface Rect { x: number; y: number; w: number; h: number }
export interface Line { x0: number; y0: number; x1: number; y1: number }
/** What a text is: it gives the colour (and on the bar, the weight). */
export type BarTextRole = "value" | "onBar" | "label" | "tick" | "legend";
export interface BarText {
  x: number;
  /** The baseline. */
  y: number;
  text: string;
  anchor: "start" | "middle" | "end";
  size: number;
  role: BarTextRole;
}
/** A bar (a segment, when stacked), with its value and its name under it. */
export interface Bar { index: number; rect: Rect; radius: number; value: BarText | null; label: BarText | null }
export interface BarThreshold { kind: "warn" | "alarm"; line: Line }
export interface BarLegendItem { index: number; swatch: Rect; text: BarText }

export interface BarLayout {
  plot: Rect;
  /** The value axis, then the zero line when there is one scale. */
  axes: Line[];
  grid: Line[];
  ticks: BarText[];
  bars: Bar[];
  thresholds: BarThreshold[];
  legend: BarLegendItem[];
  /** The centre of the Y title (`bar_y_label`), turned by −90°. */
  yTitle: { x: number; y: number; size: number } | null;
}

interface Scale { lo: number; hi: number }

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const frac = (sc: Scale, v: number) => clamp((v - sc.lo) / ((sc.hi - sc.lo) || 1), 0, 1);

/** The scale of one series side by side: its `min`/`max`, default 0..100. */
function seriesScale(s: BarLayoutSeries): Scale {
  const lo = s.min ?? 0;
  const hi = s.max ?? 100;
  return hi > lo ? { lo, hi } : { lo: 0, hi: 100 };
}

export function barLayout(c: BarLayoutInput): BarLayout {
  const corpo = c.fontSize;
  const minor = corpoSecondario(corpo);
  const n = c.series.length;
  const vals = c.series.map((_, i) => {
    const v = c.values[i];
    return typeof v === "number" && Number.isFinite(v) ? v : 0;
  });
  const total = vals.reduce((a, b) => a + b, 0);
  const dataLo = vals.reduce((a, b) => Math.min(a, b), 0);
  const stackedScale: Scale = { lo: c.min ?? Math.min(0, dataLo), hi: c.max ?? Math.max(total, 1) };
  let common: Scale | null = null;
  if (c.stacked) common = stackedScale;
  else if (n > 0) {
    const first = seriesScale(c.series[0]);
    if (c.series.every((s) => { const sc = seriesScale(s); return sc.lo === first.lo && sc.hi === first.hi; })) common = first;
  }

  const legendRow = minor + 4;
  const legendH = c.showLegend ? Math.ceil(n / 2) * legendRow + 4 : 0;
  const ticksVisible = c.ticks > 1 && common !== null;
  const padT = 20;
  const padB = (!c.horizontal && c.showLabels ? 18 + corpo : 8) + legendH;
  const padL = (!c.horizontal && ticksVisible ? 25 + minor : 8) + (c.horizontal && c.showLabels ? 42 : 0);
  const padR = 8;
  const plotW = Math.max(10, c.w - padL - padR);
  const plotH = Math.max(10, c.h - padT - padB);
  const slot = (c.horizontal ? plotH : plotW) / (c.stacked ? 1 : Math.max(n, 1));
  const barW = slot * (1 - clamp(c.gap, 0, 0.9));
  const baseX = padL;
  const baseY = padT;
  const axisY = baseY + plotH;

  const out: BarLayout = {
    plot: { x: baseX, y: baseY, w: plotW, h: plotH },
    axes: [{ x0: baseX, y0: baseY, x1: baseX, y1: axisY }],
    grid: [], ticks: [], bars: [], thresholds: [], legend: [],
    yTitle: c.hasYTitle ? { x: 10, y: baseY + plotH / 2, size: corpo } : null,
  };

  if (common) {
    const zf = frac(common, 0);
    out.axes.push(c.horizontal
      ? { x0: baseX + plotW * zf, y0: baseY, x1: baseX + plotW * zf, y1: axisY }
      : { x0: baseX, y0: axisY - plotH * zf, x1: baseX + plotW, y1: axisY - plotH * zf });
  }

  if (ticksVisible && common) {
    for (let i = 0; i < c.ticks; i++) {
      const f = i / (c.ticks - 1);
      const v = common.lo + f * (common.hi - common.lo);
      const text = toFixed(v, Math.abs(v) < 10 ? c.decimals : 0);
      if (c.horizontal) {
        const tx = baseX + plotW * f;
        out.grid.push({ x0: tx, y0: baseY, x1: tx, y1: axisY + 3 });
        out.ticks.push({ x: tx, y: axisY + minor + 3, text, anchor: "middle", size: minor, role: "tick" });
      } else {
        const ty = axisY - plotH * f;
        out.grid.push({ x0: baseX - 3, y0: ty, x1: baseX + plotW, y1: ty });
        out.ticks.push({ x: baseX - 5, y: ty + 3, text, anchor: "end", size: minor, role: "tick" });
      }
    }
  }

  c.series.forEach((s, i) => {
    const v = vals[i];
    const valText = `${toFixed(v, c.decimals)}${c.unit}`;
    if (c.stacked) {
      // One bar made of the segments, from the base: the shared scale.
      const before = vals.slice(0, i).reduce((a, b) => a + b, 0);
      const f0 = frac(stackedScale, before);
      const f1 = frac(stackedScale, before + v);
      if (c.horizontal) {
        const x0 = baseX + plotW * Math.min(f0, f1);
        const segW = plotW * Math.abs(f1 - f0);
        const by = baseY + (plotH - barW) / 2;
        out.bars.push({
          index: i, rect: { x: x0, y: by, w: segW, h: barW }, radius: 0, label: null,
          value: c.showValues && segW > 26
            ? { x: x0 + segW / 2, y: by + barW / 2 + 4, text: valText, anchor: "middle", size: corpo, role: "onBar" }
            : null,
        });
      } else {
        const y0 = axisY - plotH * Math.max(f0, f1);
        const segH = plotH * Math.abs(f1 - f0);
        const bx = baseX + (plotW - barW) / 2;
        out.bars.push({
          index: i, rect: { x: bx, y: y0, w: barW, h: segH }, radius: 0, label: null,
          value: c.showValues && segH > 12
            ? { x: bx + barW / 2, y: y0 + segH / 2 + 4, text: valText, anchor: "middle", size: corpo, role: "onBar" }
            : null,
        });
      }
      return;
    }
    // Side by side: one bar per series, from the zero of its own scale.
    const sc = seriesScale(s);
    const fv = frac(sc, v);
    const zf = frac(sc, 0);
    if (c.horizontal) {
      const vx = baseX + plotW * fv;
      const zx = baseX + plotW * zf;
      const bx = Math.min(vx, zx);
      const bw = Math.abs(vx - zx);
      const by = baseY + i * slot + (slot - barW) / 2;
      const ty = by + barW / 2 + 4;
      out.bars.push({
        index: i, rect: { x: bx, y: by, w: bw, h: barW }, radius: 2,
        value: !c.showValues ? null : v < 0
          ? { x: bx - 3, y: ty, text: valText, anchor: "end", size: corpo, role: "value" }
          : { x: bx + bw + 3, y: ty, text: valText, anchor: "start", size: corpo, role: "value" },
        label: c.showLabels ? { x: 4, y: ty, text: s.label, anchor: "start", size: corpo, role: "label" } : null,
      });
    } else {
      const bx = baseX + i * slot + (slot - barW) / 2;
      const vy = axisY - plotH * fv;
      const zy = axisY - plotH * zf;
      const by = Math.min(vy, zy);
      const bh = Math.abs(vy - zy);
      const vy2 = v < 0 ? by + bh + 11 : Math.max(by - 3, baseY + 10);
      out.bars.push({
        index: i, rect: { x: bx, y: by, w: barW, h: bh }, radius: 2,
        value: c.showValues ? { x: bx + barW / 2, y: vy2, text: valText, anchor: "middle", size: corpo, role: "value" } : null,
        label: c.showLabels
          ? { x: bx + barW / 2, y: axisY + corpo + 4, text: s.label, anchor: "middle", size: corpo, role: "label" }
          : null,
      });
    }
  });

  // Thresholds: one scale only, and strictly inside it (on the edge a dashed
  // line would look like the edge itself).
  if (c.showThresholds && common) {
    const sc = common;
    const all: [number | null | undefined, "warn" | "alarm"][] = [
      [c.warnHigh, "warn"], [c.alarmHigh, "alarm"], [c.warnLow, "warn"], [c.alarmLow, "alarm"],
    ];
    for (const [v, kind] of all) {
      if (typeof v !== "number" || !(v > sc.lo && v < sc.hi)) continue;
      const f = frac(sc, v);
      out.thresholds.push({
        kind,
        line: c.horizontal
          ? { x0: baseX + plotW * f, y0: baseY, x1: baseX + plotW * f, y1: axisY }
          : { x0: baseX, y0: axisY - plotH * f, x1: baseX + plotW, y1: axisY - plotH * f },
      });
    }
  }

  // The legend: two columns under the chart.
  if (c.showLegend) {
    c.series.forEach((s, i) => {
      const lx = 6 + (i % 2) * (c.w / 2);
      const ly = c.h - legendH + 2 + Math.floor(i / 2) * legendRow;
      out.legend.push({
        index: i,
        swatch: { x: lx, y: ly, w: 8, h: 8 },
        text: { x: lx + 12, y: ly + 7, text: s.label, anchor: "start", size: minor, role: "legend" },
      });
    });
  }
  return out;
}
