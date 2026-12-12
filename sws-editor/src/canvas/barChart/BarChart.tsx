// The bar chart of the web, drawn from the shared layout (`barLayout.ts`,
// phase B1 of the plan docs/plans/2026-12-10-grafici-trend-e-barre.md). The
// frame, the selection and the mouse stay in `SvgCanvas.tsx`; here only what
// is inside the frame. The LVGL panel draws the same layout (`barre.rs`).
//
// Phase B5: a tap on a legend entry hides or shows its bar, in the viewer
// only and without saving. The state lives here, one per chart on the page.
import { useState, type CSSProperties } from "react";
import type { SynopticObject, TagState } from "@/types";
import { PALETTE } from "@/canvas/TrendCanvas";
import { measureSynopticText } from "@/canvas/textWidth";
import { barLayout, type BarLayout, type BarLayoutInput, type BarText, type Line } from "./barLayout";

/** The colours of the chart. The panel has the same in `barre.rs`. */
export const BAR_COLORS = {
  axis: "#334155",
  grid: "#1e293b",
  tick: "#64748b",
  label: "#94a3b8",
  value: "#e2e8f0",
  onBar: "#0f172a",
  warn: "#f59e0b",
  alarm: "#ef4444",
  /** A hidden series (phase B5): its swatch and its texts in the legend. */
  hiddenSwatch: "#334155",
  hiddenText: "#475569",
} as const;

const clampGap = (g: number) => Math.min(0.9, Math.max(0, g));

/** The input of the layout from the object and the live values. A tag that
 *  is missing or not a number counts as 0. */
export function barLayoutInput(obj: SynopticObject, tagValues: Record<string, TagState | undefined>, hidden: number[] = []): BarLayoutInput {
  const series = obj.bar_series ?? [];
  return {
    w: obj.width ?? 240,
    h: obj.height ?? 180,
    series: series.map((s) => ({ label: s.label, min: s.min, max: s.max })),
    values: series.map((s) => {
      const tv = s.tag ? tagValues[s.tag] : undefined;
      const v = tv ? Number(tv.value) : 0;
      return Number.isFinite(v) ? v : 0;
    }),
    horizontal: obj.bar_orientation === "horizontal",
    stacked: obj.bar_mode === "stacked",
    gap: clampGap(obj.bar_gap ?? 0.2),
    showValues: obj.bar_show_values !== false,
    showLabels: obj.bar_show_labels !== false,
    showThresholds: obj.bar_show_thresholds !== false,
    showLegend: obj.bar_show_legend === true,
    ticks: obj.bar_ticks ?? null,
    sharedScale: obj.bar_scale === "shared",
    gridStyle: obj.grid_style,
    gridWidth: obj.grid_line_width,
    gridMajorEvery: obj.grid_major_every,
    zeroLine: obj.zero_line !== false,
    decimals: obj.decimals ?? 1,
    unit: obj.unit ?? "",
    min: obj.min,
    max: obj.max,
    warnLow: obj.warn_low,
    warnHigh: obj.warn_high,
    alarmLow: obj.alarm_low,
    alarmHigh: obj.alarm_high,
    yTitle: obj.bar_y_label ?? "",
    // One field for all the text of the chart (21-10-2026): values, names and
    // the Y title use it as it is; ticks and legend one point less.
    fontSize: obj.font_size ?? 10,
    labelAngle: obj.bar_label_angle ?? 0,
    valuesVertical: obj.bar_values_vertical === true,
    legendPosition: obj.bar_legend_position ?? null,
    legendOrder: obj.bar_legend_order ?? null,
    legendColumns: obj.bar_legend_columns ?? null,
    legendValues: obj.bar_legend_values === true,
    hidden,
  };
}

/** The layout of the chart in the browser: the texts measured with the font
 *  of the page, so that none is cut (phase B2). */
export function barChartLayout(obj: SynopticObject, tagValues: Record<string, TagState | undefined>, hidden: number[] = []): BarLayout {
  return barLayout(barLayoutInput(obj, tagValues, hidden), measureSynopticText);
}

const TEXT_COLOR: Record<BarText["role"], string> = {
  value: BAR_COLORS.value,
  onBar: BAR_COLORS.onBar,
  label: BAR_COLORS.label,
  tick: BAR_COLORS.tick,
  legend: BAR_COLORS.label,
  legendHidden: BAR_COLORS.hiddenText,
};

interface BarChartProps {
  obj: SynopticObject;
  layout: BarLayout;
  /** The animation of the bars (`transition_duration_ms`). */
  barStyle?: CSSProperties;
  /** A tap on a legend entry (phase B5): absent, the entries do not react. */
  onLegendTap?: (index: number) => void;
}

/** What is inside the frame, at the position of the object. */
export function BarChartContent({ obj, layout, barStyle, onLegendTap }: BarChartProps) {
  const ox = obj.x;
  const oy = obj.y;
  const series = obj.bar_series ?? [];
  const line = (l: Line, stroke: string, key: string, dash?: string) => (
    <line key={key} x1={ox + l.x0} y1={oy + l.y0} x2={ox + l.x1} y2={oy + l.y1} stroke={stroke} strokeWidth={1}
      strokeDasharray={dash} style={dash ? { pointerEvents: "none" } : undefined} />
  );
  // The weight is normal on the bar too, as on the panel: the layout
  // measured the text with the normal weight (phase B2).
  // `axis_color` colours the numbers of the ticks, `grid_color` the grid
  // (phase B3); the axis lines stay BAR_COLORS.axis.
  const tickColor = obj.axis_color ?? BAR_COLORS.tick;
  // A turned text (phase B4) comes as its centre, like the Y title: it turns
  // around it.
  const text = (t: BarText, key?: string) => (
    <text key={key} x={ox + t.x} y={oy + t.y} textAnchor={t.anchor}
      dominantBaseline={t.angle ? "central" : undefined}
      transform={t.angle ? `rotate(${-t.angle} ${ox + t.x} ${oy + t.y})` : undefined}
      fill={t.role === "tick" ? tickColor : TEXT_COLOR[t.role]} fontSize={t.size}
      style={{ pointerEvents: "none" }}>{t.text}</text>
  );
  const color = (i: number) => series[i]?.color ?? PALETTE[i % PALETTE.length];
  const gridDash = layout.gridDash.length > 0 ? layout.gridDash.join(",") : undefined;
  return (
    <>
      <g style={{ pointerEvents: "none" }} stroke={obj.grid_color ?? BAR_COLORS.grid} strokeWidth={layout.gridWidth}
        strokeDasharray={gridDash}>
        {layout.grid.map((g, i) => (
          <line key={`g${i}`} x1={ox + g.line.x0} y1={oy + g.line.y0} x2={ox + g.line.x1} y2={oy + g.line.y1}
            strokeOpacity={g.minor ? 0.5 : undefined} />
        ))}
      </g>
      {layout.axes.map((a, i) => line(a, BAR_COLORS.axis, `ax${i}`))}
      {layout.ticks.map((t, i) => text(t, `bt${i}`))}
      {layout.yTitle && (
        <text x={ox + layout.yTitle.x} y={oy + layout.yTitle.y} textAnchor="middle" dominantBaseline="central"
          fill={BAR_COLORS.label} fontSize={layout.yTitle.size}
          transform={`rotate(-90 ${ox + layout.yTitle.x} ${oy + layout.yTitle.y})`}
          style={{ pointerEvents: "none" }}>
          {layout.yTitle.text}
        </text>
      )}
      {layout.bars.map((b) => (
        <g key={b.index}>
          <rect x={ox + b.rect.x} y={oy + b.rect.y} width={b.rect.w} height={b.rect.h} fill={color(b.index)}
            rx={b.radius || undefined} style={barStyle} />
          {b.value && text(b.value)}
          {b.label && text(b.label)}
        </g>
      ))}
      {layout.thresholds.map((t, i) => line(t.line, t.kind === "warn" ? BAR_COLORS.warn : BAR_COLORS.alarm, `th${i}`, "4,2"))}
      {layout.legend.map((l) => (
        <g key={`bl${l.index}`} style={{ pointerEvents: "none" }}>
          <rect x={ox + l.swatch.x} y={oy + l.swatch.y} width={l.swatch.w} height={l.swatch.h} rx={1}
            fill={l.hidden ? BAR_COLORS.hiddenSwatch : color(l.index)} />
          {l.text && text(l.text)}
          {l.value && text(l.value)}
        </g>
      ))}
      {onLegendTap && layout.legend.map((l) => (
        <rect key={`blh${l.index}`} data-legend-entry={l.index} x={ox + l.hit.x} y={oy + l.hit.y} width={l.hit.w} height={l.hit.h}
          fill="transparent" style={{ cursor: "pointer" }}
          onMouseDown={(e) => e.stopPropagation()}
          onClick={(e) => { e.stopPropagation(); onLegendTap(l.index); }} />
      ))}
      {layout.legendMore && text(layout.legendMore, "blmore")}
    </>
  );
}

/** The chart with its own legend state (phase B5): in the viewer a tap on
 *  an entry hides or shows its bar; in the editor the entries do not react. */
export function BarChart({ obj, tagValues, interactive, barStyle }: {
  obj: SynopticObject;
  tagValues: Record<string, TagState | undefined>;
  interactive: boolean;
  barStyle?: CSSProperties;
}) {
  const [hidden, setHidden] = useState<number[]>([]);
  const layout = barChartLayout(obj, tagValues, interactive ? hidden : []);
  const toggle = (i: number) => setHidden((h) => (h.includes(i) ? h.filter((k) => k !== i) : [...h, i]));
  return <BarChartContent obj={obj} layout={layout} barStyle={barStyle} onLegendTap={interactive ? toggle : undefined} />;
}

export { barLayout };
