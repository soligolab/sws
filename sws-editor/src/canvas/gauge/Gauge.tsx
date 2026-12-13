// The gauge in SVG, from the layout shared with the LVGL panel
// (`gaugeLayout.ts`, twin `sws-core/src/gauge_layout.rs`; phase 1 of
// docs/plans/2026-12-12-revisione-gauge.md). `SvgCanvas.tsx` keeps the frame:
// the selection, the mouse, the transparent hit rect, the background, the
// rotation and the quality dot. The flips are in the layout, so that the
// texts do not turn upside down.
//
// The same drawing in edit mode and in the viewer (UI rule 1): the content
// does not take the mouse (`pointerEvents: "none"`).
import type { CSSProperties } from "react";
import type { SynopticObject, TagState } from "@/types";
import { coloreEffettivo } from "@/coloriPredefiniti";
import { maiRicevuto } from "@/canvas/maiRicevuto";
import { gaugeLayout, type GaugeInput, type GaugeLayout } from "./gaugeLayout";

const NONE: CSSProperties = { pointerEvents: "none" };

/** The number of a tag, or null when it was never received or is not a
 *  number. An empty text is not 0. Twin of `numero_gauge` in the LVGL
 *  `lvgl_render.rs`. */
export function gaugeNumberOf(tv: TagState | undefined): number | null {
  if (!tv || maiRicevuto(tv)) return null;
  const raw: unknown = tv.value;
  if (typeof raw === "boolean") return raw ? 1 : 0;
  if (typeof raw === "number") return Number.isFinite(raw) ? raw : null;
  if (typeof raw === "string" && raw.trim() !== "") {
    const v = Number(raw.trim());
    return Number.isFinite(v) ? v : null;
  }
  return null;
}

/** The input of the layout for a gauge of the project. */
export function gaugeInput(obj: SynopticObject, tagValues: Record<string, TagState | undefined>): GaugeInput {
  return {
    w: obj.width ?? 160,
    h: obj.height ?? 140,
    min: obj.min ?? 0,
    max: obj.max ?? 100,
    value: gaugeNumberOf(obj.tag ? tagValues[obj.tag] : undefined),
    setpoint: obj.gauge_sp_tag ? gaugeNumberOf(tagValues[obj.gauge_sp_tag]) : null,
    startAngle: obj.gauge_start_angle,
    endAngle: obj.gauge_end_angle,
    flipH: obj.flip_h === true,
    flipV: obj.flip_v === true,
    ticks: obj.gauge_ticks,
    zones: obj.gauge_zones,
    warnLow: obj.warn_low,
    warnHigh: obj.warn_high,
    alarmLow: obj.alarm_low,
    alarmHigh: obj.alarm_high,
    fill: obj.fill,
    needleColor: coloreEffettivo(obj, "stroke"),
    spColor: obj.gauge_sp_color,
    color: obj.color,
    valueColor: coloreEffettivo(obj, "color"),
    decimals: obj.decimals,
    unit: obj.unit,
    label: obj.label,
    showValue: obj.show_value,
    fontSize: obj.font_size,
    unitFontSize: obj.unit_font_size,
    labelFontSize: obj.label_font_size,
  };
}

/** An SVG arc, clockwise from `start` to `end` (degrees from north). A full
 *  circle is two halves: SVG does not draw an arc whose two ends are the same
 *  point. */
export function arcD(cx: number, cy: number, r: number, start: number, end: number): string {
  const p = (a: number) => {
    const rad = ((a - 90) * Math.PI) / 180;
    return `${(cx + r * Math.cos(rad)).toFixed(2)} ${(cy + r * Math.sin(rad)).toFixed(2)}`;
  };
  const sweep = end - start;
  if (sweep >= 359.999) {
    const mid = start + 180;
    return `M ${p(start)} A ${r} ${r} 0 0 1 ${p(mid)} A ${r} ${r} 0 0 1 ${p(start + 360)}`;
  }
  return `M ${p(start)} A ${r} ${r} 0 ${sweep > 180 ? 1 : 0} 1 ${p(end)}`;
}

/** The shapes and the texts of a layout, at the corner (x, y). `motion` is
 *  the transition of the object, on the value arc and on the setpoint. */
export function GaugeDrawing({ layout, x, y, motion }: { layout: GaugeLayout; x: number; y: number; motion?: CSSProperties }) {
  return (
    <g transform={`translate(${x} ${y})`} style={NONE}>
      {layout.shapes.map((s, k) => {
        switch (s.kind) {
          case "arc":
            return (
              <path key={k} d={arcD(s.cx, s.cy, s.r, s.start, s.end)} fill="none" stroke={s.color}
                strokeWidth={s.width} strokeLinecap={s.cap} opacity={s.opacity === 1 ? undefined : s.opacity}
                style={s.role === "value" ? { ...NONE, ...motion } : NONE} />
            );
          case "line":
            return (
              <line key={k} x1={s.x1} y1={s.y1} x2={s.x2} y2={s.y2} stroke={s.color} strokeWidth={s.width}
                strokeLinecap={s.cap} style={s.role === "setpoint" ? { ...NONE, ...motion } : NONE} />
            );
          case "circle":
            return <circle key={k} cx={s.cx} cy={s.cy} r={s.r} fill={s.color} style={NONE} />;
          case "polygon":
            return <polygon key={k} points={s.points.join(" ")} fill={s.color} style={NONE} />;
        }
      })}
      {layout.texts.map((t, k) => (
        <text key={`t${k}`} x={t.x} y={t.y} textAnchor={t.anchor} fill={t.color} fontSize={t.size}
          fontWeight={t.bold ? 700 : undefined} style={NONE} data-role={t.role}>
          {t.text}
        </text>
      ))}
    </g>
  );
}

/** The gauge of a project object, from its tags. */
export function Gauge({ obj, tagValues, motion }: {
  obj: SynopticObject;
  tagValues: Record<string, TagState | undefined>;
  motion?: CSSProperties;
}) {
  const layout = gaugeLayout(gaugeInput(obj, tagValues));
  return <GaugeDrawing layout={layout} x={obj.x} y={obj.y} motion={motion} />;
}
