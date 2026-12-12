// The layout of the bar chart, shared by the web and the LVGL panel (plan
// docs/plans/2026-12-10-grafici-trend-e-barre.md, phases B1 and B2).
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
// A text is never cut (phase B2): it fits, it is shortened with «…», or it is
// not drawn. A number is never shortened. The width of a text comes from the
// `measure` function: the browser and the panel measure with their fonts, the
// shared cases use the estimate (`estimateTextWidth`).
//
// Scales (decision Q28, 12-09-2026): side by side, each series has its own
// scale (`min`/`max`, default 0..100); stacked, one shared scale. Ticks, the
// zero line and the thresholds show only when one scale describes all bars.
import { corpoSecondario } from "@/canvas/geometriaTesto";
import { toFixed } from "@/canvas/trendMeasures";
import { estimateTextWidth, type MeasureText } from "@/canvas/textWidth";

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
  /** The title of the value axis (`bar_y_label`); empty, no title. */
  yTitle: string;
  fontSize: number;
}

export interface Rect { x: number; y: number; w: number; h: number }
export interface Line { x0: number; y0: number; x1: number; y1: number }
/** What a text is: it gives the colour. */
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
/** A legend entry. No text when not even one letter and «…» fit. */
export interface BarLegendItem { index: number; swatch: Rect; text: BarText | null }

export interface BarLayout {
  plot: Rect;
  /** The value axis, then the zero line when there is one scale. */
  axes: Line[];
  grid: Line[];
  ticks: BarText[];
  bars: Bar[];
  thresholds: BarThreshold[];
  legend: BarLegendItem[];
  /** «+k»: the k series the legend has no room for. */
  legendMore: BarText | null;
  /** The Y title (`bar_y_label`): its centre, turned by −90°, and its text,
   *  shortened to the height of the plot. */
  yTitle: { x: number; y: number; size: number; text: string } | null;
}

interface Scale { lo: number; hi: number }

/** Where a text sits around its baseline, as a part of its size: above the
 *  baseline 0.8, under it 0.2. The centre of a line is 0.4 under the middle. */
const ASCENT = 0.8;
const DESCENT = 0.2;
const CENTRE = 0.4;
/** The legend takes at most this part of the height. */
const LEGEND_MAX = 0.35;
/** The names column of a horizontal chart takes at most this part of the width. */
const NAMES_MAX = 0.4;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const frac = (sc: Scale, v: number) => clamp((v - sc.lo) / ((sc.hi - sc.lo) || 1), 0, 1);

/** The scale of one series side by side: its `min`/`max`, default 0..100. */
function seriesScale(s: BarLayoutSeries): Scale {
  const lo = s.min ?? 0;
  const hi = s.max ?? 100;
  return hi > lo ? { lo, hi } : { lo: 0, hi: 100 };
}

/** `text` as it fits in `maxW` px: whole, shortened with «…», or null when
 *  not even one character and «…» fit. */
export function fitText(text: string, size: number, maxW: number, measure: MeasureText): string | null {
  if (text === "" || maxW <= 0) return null;
  if (measure(text, size) <= maxW) return text;
  const chars = [...text];
  for (let k = chars.length - 1; k >= 1; k--) {
    const head = chars.slice(0, k).join("").trimEnd();
    if (head === "") continue;
    const t = `${head}…`;
    if (measure(t, size) <= maxW) return t;
  }
  return null;
}

export function barLayout(c: BarLayoutInput, measure: MeasureText = estimateTextWidth): BarLayout {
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

  // The legend: two columns, at most LEGEND_MAX of the height. What has no
  // room becomes the last entry, «+k».
  const legendRow = minor + 4;
  const legendRows = c.showLegend ? Math.min(Math.ceil(n / 2), Math.max(0, Math.floor((c.h * LEGEND_MAX - 4) / legendRow))) : 0;
  const legendH = legendRows > 0 ? legendRows * legendRow + 4 : 0;

  // The ticks, before the bands: the widest number gives the tick band.
  const ticksVisible = c.ticks > 1 && common !== null;
  const tickValues: { f: number; text: string }[] = [];
  if (ticksVisible && common) {
    for (let i = 0; i < c.ticks; i++) {
      const f = i / (c.ticks - 1);
      const v = common.lo + f * (common.hi - common.lo);
      tickValues.push({ f, text: toFixed(v, Math.abs(v) < 10 ? c.decimals : 0) });
    }
  }

  // The bands. From the left: the Y title, then the ticks (vertical) or the
  // names (horizontal). Under the plot: the names (vertical) or the ticks
  // (horizontal), then the legend. The tick band is never narrower than
  // before B2; the names band holds the widest name, up to NAMES_MAX.
  const titleBand = c.yTitle !== "" ? corpo + 4 : 0;
  const tickBand = !c.horizontal && ticksVisible
    ? Math.max(25 + minor, tickValues.reduce((m, t) => Math.max(m, measure(t.text, minor)), 0) + 8)
    : 8;
  const namesBand = c.horizontal && c.showLabels
    ? Math.min(Math.max(42, c.series.reduce((m, s) => Math.max(m, measure(s.label, corpo)), 0) + 6), c.w * NAMES_MAX)
    : 0;
  const padT = 20;
  const bottomBand = !c.horizontal && c.showLabels ? 18 + corpo : c.horizontal && ticksVisible ? Math.max(8, minor + 6) : 8;
  const padB = bottomBand + legendH;
  const padL = titleBand + tickBand + namesBand;
  const padR = 8;
  const plotW = Math.max(10, c.w - padL - padR);
  const plotH = Math.max(10, c.h - padT - padB);
  const slot = (c.horizontal ? plotH : plotW) / (c.stacked ? 1 : Math.max(n, 1));
  const barW = slot * (1 - clamp(c.gap, 0, 0.9));
  const baseX = padL;
  const baseY = padT;
  const axisY = baseY + plotH;

  const title = c.yTitle !== "" ? fitText(c.yTitle, corpo, plotH, measure) : null;
  const out: BarLayout = {
    plot: { x: baseX, y: baseY, w: plotW, h: plotH },
    axes: [{ x0: baseX, y0: baseY, x1: baseX, y1: axisY }],
    grid: [], ticks: [], bars: [], thresholds: [], legend: [], legendMore: null,
    yTitle: title !== null ? { x: titleBand / 2, y: baseY + plotH / 2, size: corpo, text: title } : null,
  };

  if (common) {
    const zf = frac(common, 0);
    out.axes.push(c.horizontal
      ? { x0: baseX + plotW * zf, y0: baseY, x1: baseX + plotW * zf, y1: axisY }
      : { x0: baseX, y0: axisY - plotH * zf, x1: baseX + plotW, y1: axisY - plotH * zf });
  }

  for (const { f, text } of tickValues) {
    if (c.horizontal) {
      const tx = baseX + plotW * f;
      out.grid.push({ x0: tx, y0: baseY, x1: tx, y1: axisY + 3 });
      // Under the axis, centred on the tick, but inside the frame.
      const half = measure(text, minor) / 2;
      const [x, anchor]: [number, BarText["anchor"]] =
        tx + half > c.w - 2 ? [c.w - 2, "end"] : tx - half < 2 ? [2, "start"] : [tx, "middle"];
      out.ticks.push({ x, y: axisY + minor + 3, text, anchor, size: minor, role: "tick" });
    } else {
      const ty = axisY - plotH * f;
      out.grid.push({ x0: baseX - 3, y0: ty, x1: baseX + plotW, y1: ty });
      out.ticks.push({ x: baseX - 5, y: ty + 3, text, anchor: "end", size: minor, role: "tick" });
    }
  }

  c.series.forEach((s, i) => {
    const v = vals[i];
    const valText = `${toFixed(v, c.decimals)}${c.unit}`;
    const tw = c.showValues ? measure(valText, corpo) : 0;
    const value = (x: number, y: number, anchor: BarText["anchor"], role: BarTextRole): BarText =>
      ({ x, y, text: valText, anchor, size: corpo, role });
    if (c.stacked) {
      // One bar made of the segments, from the base: the shared scale. The
      // value sits in the middle of its segment, when it fits there.
      const before = vals.slice(0, i).reduce((a, b) => a + b, 0);
      const f0 = frac(stackedScale, before);
      const f1 = frac(stackedScale, before + v);
      if (c.horizontal) {
        const x0 = baseX + plotW * Math.min(f0, f1);
        const segW = plotW * Math.abs(f1 - f0);
        const by = baseY + (plotH - barW) / 2;
        out.bars.push({
          index: i, rect: { x: x0, y: by, w: segW, h: barW }, radius: 0, label: null,
          value: c.showValues && tw + 6 <= segW && corpo <= barW
            ? value(x0 + segW / 2, by + barW / 2 + corpo * CENTRE, "middle", "onBar")
            : null,
        });
      } else {
        const y0 = axisY - plotH * Math.max(f0, f1);
        const segH = plotH * Math.abs(f1 - f0);
        const bx = baseX + (plotW - barW) / 2;
        out.bars.push({
          index: i, rect: { x: bx, y: y0, w: barW, h: segH }, radius: 0, label: null,
          value: c.showValues && corpo + 2 <= segH && tw + 4 <= barW
            ? value(bx + barW / 2, y0 + segH / 2 + corpo * CENTRE, "middle", "onBar")
            : null,
        });
      }
      return;
    }
    // Side by side: one bar per series, from the zero of its own scale. The
    // value goes beyond the end of the bar; when it has no room there, inside
    // the end of the bar; when it has no room there either, nowhere. A
    // negative value on a scale that starts at 0 has a bar of no length: its
    // value goes on the other side of the zero.
    const sc = seriesScale(s);
    const fv = frac(sc, v);
    const zf = frac(sc, 0);
    if (c.horizontal) {
      const vx = baseX + plotW * fv;
      const zx = baseX + plotW * zf;
      const bx = Math.min(vx, zx);
      const bw = Math.abs(vx - zx);
      const by = baseY + i * slot + (slot - barW) / 2;
      const ty = by + barW / 2 + corpo * CENTRE;
      // One line of text for each slot, or the texts of two bars overlap.
      const rowFits = corpo <= slot;
      const inside = rowFits && tw + 6 <= bw && corpo <= barW;
      let val: BarText | null = null;
      if (c.showValues && rowFits) {
        const right = bx + bw + 3 + tw <= c.w - 2;
        if (v < 0) {
          if (bx - 3 - tw >= baseX + 2) val = value(bx - 3, ty, "end", "value");
          else if (inside) val = value(bx + 3, ty, "start", "onBar");
          else if (bw === 0 && right) val = value(bx + 3, ty, "start", "value");
        } else if (right) val = value(bx + bw + 3, ty, "start", "value");
        else if (inside) val = value(bx + bw - 3, ty, "end", "onBar");
      }
      const name = c.showLabels && rowFits ? fitText(s.label, corpo, namesBand, measure) : null;
      out.bars.push({
        index: i, rect: { x: bx, y: by, w: bw, h: barW }, radius: 2, value: val,
        label: name !== null ? { x: titleBand + 4, y: ty, text: name, anchor: "start", size: corpo, role: "label" } : null,
      });
    } else {
      const bx = baseX + i * slot + (slot - barW) / 2;
      const cx = bx + barW / 2;
      const vy = axisY - plotH * fv;
      const zy = axisY - plotH * zf;
      const by = Math.min(vy, zy);
      const bh = Math.abs(vy - zy);
      const colFits = tw <= slot - 2;
      const inside = corpo + 4 <= bh && tw + 4 <= barW;
      let val: BarText | null = null;
      if (c.showValues) {
        // Over the bar, inside the frame (the band above the plot too).
        const over = colFits && by - 3 - corpo * ASCENT >= 2;
        if (v < 0) {
          // Under the bar, but not into the names under the plot.
          const y = by + bh + 3 + corpo * ASCENT;
          if (colFits && y + corpo * DESCENT <= axisY) val = value(cx, y, "middle", "value");
          else if (inside) val = value(cx, by + bh - 2 - corpo * DESCENT, "middle", "onBar");
          else if (bh === 0 && over) val = value(cx, by - 3, "middle", "value");
        } else if (over) val = value(cx, by - 3, "middle", "value");
        else if (inside) val = value(cx, by + 2 + corpo * ASCENT, "middle", "onBar");
      }
      const name = c.showLabels ? fitText(s.label, corpo, slot - 2, measure) : null;
      out.bars.push({
        index: i, rect: { x: bx, y: by, w: barW, h: bh }, radius: 2, value: val,
        label: name !== null ? { x: cx, y: axisY + corpo + 4, text: name, anchor: "middle", size: corpo, role: "label" } : null,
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

  // The legend: two columns under the chart, the names shortened to the
  // column. With more series than cells, the last cell says «+k».
  if (legendRows > 0) {
    const cells = legendRows * 2;
    const shown = n > cells ? cells - 1 : n;
    const colW = c.w / 2;
    const cell = (k: number) => ({ lx: 6 + (k % 2) * colW, ly: c.h - legendH + 2 + Math.floor(k / 2) * legendRow });
    // The swatch is 8 px: with a bigger font it goes down to the middle of
    // the text. The baseline is 2 px over the bottom of the line.
    const swatchDy = Math.max(0, (minor - 9) / 2);
    for (let i = 0; i < shown; i++) {
      const { lx, ly } = cell(i);
      const name = fitText(c.series[i].label, minor, colW - 22, measure);
      out.legend.push({
        index: i,
        swatch: { x: lx, y: ly + swatchDy, w: 8, h: 8 },
        text: name !== null ? { x: lx + 12, y: ly + minor - 2, text: name, anchor: "start", size: minor, role: "legend" } : null,
      });
    }
    if (shown < n) {
      const { lx, ly } = cell(shown);
      out.legendMore = { x: lx, y: ly + minor - 2, text: `+${n - shown}`, anchor: "start", size: minor, role: "legend" };
    }
  }
  return out;
}
