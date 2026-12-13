import { describe, expect, it } from "vitest";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { gaugeEase, gaugeLayout, gaugeNumberText, type GaugeInput, type GaugeLayout } from "@/canvas/gauge/gaugeLayout";
import { gaugeStyleDefaults, type GaugeStyleDefaults } from "@/canvas/gauge/gaugeStyle";

// The same cases as `sws-core/src/gauge_layout.rs` and `gauge_style.rs`: the
// browser and the panel draw the gauge with the same layout (phases 1 and 2 of
// the gauge plan). With
// SWS_RIGENERA_GAUGE_LAYOUT=1 the layouts are written again from the inputs:
// look at the diff before the commit.
const path = resolve(__dirname, "../../tests/fixtures/gauge-layout.json");

const COMMENT =
  "The layout of the gauge (plan docs/plans/2026-12-12-revisione-gauge.md, phases 1 and 2). sws-editor canvas/gauge/gaugeLayout.ts and sws-core gauge_layout.rs give the same `layout` for each `input`, with the width of a text estimated as characters × size × 0.6; numbers within 1e-6. canvas/gauge/gaugeStyle.ts and sws-core gauge_style.rs give the same `defaults` for each style of `styles`. Coordinates are relative to the corner of the object; an angle is in degrees from north, clockwise; an arc goes clockwise from `start` to `end`; a text `y` is its baseline. Without flips and drawing fields, with a known value in the scale, the numbers are the ones the web drew before phase 1 (the tick numbers are round since phase 2). Regenerate the layouts with SWS_RIGENERA_GAUGE_LAYOUT=1 pnpm exec vitest run tests/gaugeLayout.test.ts, and look at the diff.";

const base: GaugeInput = {
  w: 160,
  h: 140,
  min: 0,
  max: 100,
  value: 42.5,
  needleColor: "#e2e8f0",
  valueColor: "#e2e8f0",
};

/** The inputs of the fixture. Only these are written by hand. */
const INPUTS: { name: string; input: GaugeInput }[] = [
  { name: "the default gauge, 160×140, value 42.5", input: base },
  {
    name: "the demo o_gauge: 250×190, thresholds 70 and 90, value 75 in warning",
    input: {
      ...base, w: 250, h: 190, value: 75, unit: "%", label: "Level",
      warnHigh: 70, alarmHigh: 90, fill: "#22c55e", spColor: "#f59e0b",
      fontSize: 20, labelFontSize: 11, unitFontSize: 11, startAngle: -135, endAngle: 135,
    },
  },
  {
    name: "49–51 Hz with one decimal: the needle at 50.3, not on 50",
    input: { ...base, w: 190, h: 190, min: 49, max: 51, value: 50.3, decimals: 1, unit: "Hz" },
  },
  {
    name: "a small power gauge of the house: 100×100, 0–3000 W, no decimals",
    input: { ...base, w: 100, h: 100, min: 0, max: 3000, value: 1234.6, decimals: 0, unit: "W", label: "Oven", fontSize: 14, unitFontSize: 9, labelFontSize: 9 },
  },
  {
    name: "ticks, zones, a setpoint and all four thresholds",
    input: {
      ...base, w: 220, h: 190, min: 0, max: 120, value: 95, ticks: 5,
      zones: [{ from: 0, to: 60, color: "#22c55e" }, { from: 60, to: 90, color: "#eab308" }, { from: 90, to: 120, color: "#ef4444" }],
      warnLow: 10, warnHigh: 70, alarmLow: 5, alarmHigh: 90, setpoint: 65, spColor: "#38bdf8",
      color: "#cbd5e1", unit: "°C", label: "Oil",
    },
  },
  {
    name: "ticks on 0…1 have round values with one decimal",
    input: { ...base, min: 0, max: 1, value: 0.25, ticks: 4, decimals: 2 },
  },
  {
    name: "a value never received: «?», no value arc and no needle",
    input: { ...base, value: null, unit: "kW", label: "Load" },
  },
  {
    name: "a value never received with show_value false: no text at all",
    input: { ...base, value: null, showValue: false },
  },
  {
    name: "show_value false hides the value and the unit, not the label",
    input: { ...base, value: 60, showValue: false, unit: "bar", label: "P1" },
  },
  {
    name: "over the scale: full arc, the true number, the mark after the end",
    input: { ...base, value: 130, decimals: 0, alarmHigh: 100 },
  },
  {
    name: "under the scale: empty arc, the mark before the start",
    input: { ...base, min: 10, max: 50, value: -4, decimals: 0 },
  },
  {
    name: "a half circle from −90 to 90",
    input: { ...base, w: 200, h: 120, startAngle: -90, endAngle: 90, value: 25 },
  },
  {
    name: "the angles the other way round: the arc grows counterclockwise",
    input: { ...base, startAngle: 135, endAngle: -135, value: 25 },
  },
  {
    name: "flip_h: the arc grows counterclockwise, the texts stay readable",
    input: { ...base, flipH: true, value: 25, unit: "m", label: "Tank", ticks: 3 },
  },
  {
    name: "flip_v: the opening goes up",
    input: { ...base, flipV: true, value: 25, unit: "m", label: "Tank", setpoint: 40 },
  },
  {
    name: "flip_h and flip_v: a half turn",
    input: { ...base, flipH: true, flipV: true, value: 130, decimals: 0 },
  },
  {
    name: "min equal to max: the value stays at the start",
    input: { ...base, min: 5, max: 5, value: 5 },
  },
  {
    name: "a value of 0 has no value arc but has the needle",
    input: { ...base, value: 0 },
  },
  {
    name: "min and max that are not integers",
    input: { ...base, min: -2.5, max: 7.5, value: 1.25, decimals: 2 },
  },
  {
    name: "0–250 W with gauge_ticks 6: round numbers 0, 50, 100…",
    input: { ...base, w: 220, h: 190, min: 0, max: 250, value: 180, decimals: 0, unit: "W", ticks: 6 },
  },
  {
    name: "four minor ticks between two major ones, longer ticks of 2 px",
    input: { ...base, w: 240, h: 200, value: 63, ticks: 6, minorTicks: 4, tickLength: 12, tickWidth: 2, tickColor: "#94a3b8" },
  },
  {
    name: "under 120 px: no minor ticks and no tick numbers",
    input: { ...base, w: 100, h: 100, min: 0, max: 3000, value: 800, decimals: 0, ticks: 5, minorTicks: 4 },
  },
  {
    name: "numbers that touch one another are not drawn",
    input: { ...base, w: 130, h: 130, min: 0, max: 10000, value: 4200, decimals: 0, ticks: 21 },
  },
  {
    name: "a flat track of 20 px: zones, thresholds and setpoint follow it",
    input: {
      ...base, w: 220, h: 190, value: 55, ticks: 5, trackThickness: 20, trackCap: "flat", trackColor: "#1e293b", zoneOpacity: 30,
      zones: [{ from: 80, to: 100, color: "#ef4444" }], warnHigh: 70, setpoint: 40,
    },
  },
  {
    name: "a thin track of 4 px",
    input: { ...base, value: 70, trackThickness: 4 },
  },
  {
    name: "a tapered needle of 3 px, 90 % of the radius",
    input: { ...base, w: 200, h: 180, value: 66, needleShape: "tapered", needleWidth: 3, needleLength: 90, hubSize: 8 },
  },
  {
    name: "a triangle pointer out of the track, without hub",
    input: { ...base, w: 200, h: 180, value: 30, needleShape: "triangle", hubSize: 0 },
  },
  {
    name: "no needle and no hub: only the value arc",
    input: { ...base, value: 30, needleShape: "none", hubSize: 0 },
  },
  {
    name: "a dial with a bezel of 3 px",
    input: { ...base, w: 200, h: 200, value: 40, ticks: 6, dialColor: "#1e293b", bezelColor: "#64748b", bezelWidth: 3 },
  },
  {
    name: "the value in the centre, the label at the bottom",
    input: { ...base, value: 21.4, unit: "°C", label: "Room", valuePosition: "center", labelPosition: "bottom" },
  },
  {
    name: "tick_labels false: ticks without numbers, no min and max",
    input: { ...base, w: 200, h: 180, value: 50, ticks: 5, tickLabels: false },
  },
  {
    name: "tick_labels false without ticks: no min and max",
    input: { ...base, value: 50, tickLabels: false },
  },
  {
    name: "the needle on its way: at 30 while the value is 80 in alarm",
    input: { ...base, value: 80, needleValue: 30, alarmHigh: 75 },
  },
  {
    name: "flip_h with minor ticks and a triangle pointer",
    input: { ...base, w: 220, h: 190, flipH: true, value: 35, ticks: 5, minorTicks: 1, needleShape: "triangle" },
  },
];

/** The styles of the `styles` section, with a radius. */
const STYLES: { style: string | null; r: number }[] = [
  { style: null, r: 60.8 },
  { style: "classic", r: 40 },
  { style: "unknown", r: 100 },
];

/** The same JSON, with numbers within 1e-6. */
function same(a: unknown, b: unknown, at: string): string | null {
  if (typeof a === "number" && typeof b === "number") return Math.abs(a - b) <= 1e-6 ? null : `${at}: ${a} != ${b}`;
  if (Array.isArray(a) && Array.isArray(b)) {
    if (a.length !== b.length) return `${at}: ${a.length} items != ${b.length}`;
    for (let i = 0; i < a.length; i++) { const e = same(a[i], b[i], `${at}[${i}]`); if (e) return e; }
    return null;
  }
  if (a && b && typeof a === "object" && typeof b === "object") {
    const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
    for (const k of keys) {
      const e = same((a as Record<string, unknown>)[k] ?? null, (b as Record<string, unknown>)[k] ?? null, `${at}.${k}`);
      if (e) return e;
    }
    return null;
  }
  return a === b ? null : `${at}: ${JSON.stringify(a)} != ${JSON.stringify(b)}`;
}

type Fixture = {
  _comment: string;
  styles: { style: string | null; r: number; defaults: GaugeStyleDefaults }[];
  cases: { name: string; input: GaugeInput; layout: GaugeLayout }[];
};

describe("gauge layout — the cases of the fixture", () => {
  if (process.env.SWS_RIGENERA_GAUGE_LAYOUT === "1" || !existsSync(path)) {
    it("writes the layouts again", () => {
      const fx: Fixture = {
        _comment: COMMENT,
        styles: STYLES.map((k) => ({ ...k, defaults: gaugeStyleDefaults(k.style ?? undefined, k.r) })),
        cases: INPUTS.map((k) => ({ name: k.name, input: k.input, layout: gaugeLayout(k.input) })),
      };
      writeFileSync(path, JSON.stringify(fx, null, 1) + "\n");
    });
    return;
  }
  const fx = JSON.parse(readFileSync(path, "utf8")) as Fixture;

  it("has the cases written in this test", () => {
    expect(fx.cases.map((k) => k.name)).toEqual(INPUTS.map((k) => k.name));
    for (const [n, k] of fx.cases.entries()) expect(k.input).toEqual(JSON.parse(JSON.stringify(INPUTS[n].input)));
  });

  for (const k of fx.styles) {
    it(`the defaults of the style ${k.style} at r ${k.r}`, () => {
      expect(gaugeStyleDefaults(k.style ?? undefined, k.r)).toEqual(k.defaults);
    });
  }

  for (const k of fx.cases) {
    it(k.name, () => {
      // Through JSON, as Rust reads it: an absent field is null.
      const got = JSON.parse(JSON.stringify(gaugeLayout(k.input)));
      expect(same(got, k.layout, "layout")).toBeNull();
    });
  }
});

describe("gauge layout — the rules", () => {
  const roles = (l: GaugeLayout) => l.shapes.map((s) => s.role);
  const text = (l: GaugeLayout, role: string) => l.texts.find((t) => t.role === role)?.text;

  it("without new fields the geometry is the web of before", () => {
    const l = gaugeLayout(base);
    expect(l.cx).toBe(80);
    expect(l.cy).toBeCloseTo(86.8);
    expect(l.r).toBeCloseTo(60.8);
    expect(roles(l)).toEqual(["track", "value", "needle", "hub", "hole"]);
    const track = l.shapes[0];
    expect(track).toMatchObject({ kind: "arc", start: -135, end: 135, width: 10, color: "#334155", cap: "round" });
    expect(text(l, "value")).toBe("42.5");
    expect(text(l, "min")).toBe("0");
    expect(text(l, "max")).toBe("100");
  });

  it("the value has the true decimals", () => {
    expect(text(gaugeLayout({ ...base, min: 49, max: 51, value: 50.3 }), "value")).toBe("50.3");
    // Half away from zero, as `to_fixed` in Rust.
    expect(text(gaugeLayout({ ...base, value: -2.5, decimals: 0 }), "value")).toBe("-3");
    expect(text(gaugeLayout({ ...base, value: -0.04, decimals: 1 }), "value")).toBe("0.0");
  });

  it("a value that is not a number is «?», like one never received", () => {
    const l = gaugeLayout({ ...base, value: Number.NaN });
    expect(text(l, "unknown")).toBe("?");
    expect(roles(l)).not.toContain("needle");
    expect(roles(l)).not.toContain("value");
    expect(gaugeLayout({ ...base, value: Number.NaN })).toEqual(gaugeLayout({ ...base, value: null }));
  });

  it("the arc takes the colour of the threshold", () => {
    const arc = (v: number) => gaugeLayout({ ...base, value: v, warnHigh: 70, alarmHigh: 90 }).shapes.find((s) => s.role === "value");
    expect(arc(50)).toMatchObject({ color: "#22c55e" });
    expect(arc(75)).toMatchObject({ color: "#eab308" });
    expect(arc(95)).toMatchObject({ color: "#ef4444" });
  });

  it("the mark of out of scale is only out of the scale", () => {
    const has = (v: number) => roles(gaugeLayout({ ...base, value: v })).includes("outOfRange");
    expect(has(100)).toBe(false);
    expect(has(0)).toBe(false);
    expect(has(100.1)).toBe(true);
    expect(has(-0.1)).toBe(true);
  });

  it("the zones are at 0.55, the thresholds have their ticks", () => {
    const l = gaugeLayout({ ...base, zones: [{ from: 0, to: 50, color: "#22c55e" }], warnHigh: 70, alarmHigh: 90 });
    expect(l.shapes.find((s) => s.role === "zone")).toMatchObject({ opacity: 0.55, cap: "butt" });
    expect(l.shapes.filter((s) => s.role === "threshold").map((s) => s.kind === "line" && s.color)).toEqual(["#eab308", "#ef4444"]);
  });

  it("flip_h mirrors the arcs: the value arc grows from the right end", () => {
    // Without flips the value arc goes from −135 to −135 + 0.425 × 270 = −20.25.
    const l = gaugeLayout({ ...base, flipH: true });
    expect(l.shapes[0]).toMatchObject({ start: -135, end: 135 });
    const v = l.shapes.find((s) => s.role === "value");
    expect(v).toMatchObject({ start: 20.25, end: 135 });
    expect(l.cx).toBe(80);
  });

  it("flip_v puts the centre at 0.38 of the height and the opening at the top", () => {
    const l = gaugeLayout({ ...base, flipV: true });
    expect(l.cy).toBeCloseTo(140 * 0.38);
    expect(l.shapes[0]).toMatchObject({ start: 45, end: 315 });
  });

  it("gauge_ticks 1 draws min and max, as 0 does", () => {
    expect(text(gaugeLayout({ ...base, ticks: 1 }), "min")).toBe("0");
  });

  it("the ticks have round values", () => {
    const l = gaugeLayout({ ...base, w: 220, h: 190, min: 0, max: 250, ticks: 6 });
    expect(l.texts.filter((t) => t.role === "tick").map((t) => t.text)).toEqual(["0", "50", "100", "150", "200", "250"]);
    expect(text(l, "min")).toBeUndefined();
  });

  it("the minor ticks are between the major ones, half as long", () => {
    const l = gaugeLayout({ ...base, w: 240, h: 200, ticks: 6, minorTicks: 4 });
    // 0, 20, … 100: six major ticks, four minor ones in each of the five steps.
    expect(roles(l).filter((r) => r === "tick")).toHaveLength(6);
    expect(roles(l).filter((r) => r === "minorTick")).toHaveLength(20);
    const len = (s: GaugeLayout["shapes"][number]) => (s.kind === "line" ? Math.hypot(s.x2 - s.x1, s.y2 - s.y1) : 0);
    const major = l.shapes.find((s) => s.role === "tick")!;
    const minor = l.shapes.find((s) => s.role === "minorTick")!;
    expect(len(minor)).toBeCloseTo(len(major) / 2);
  });

  it("under 120 px of side: no minor ticks and no tick numbers, min and max stay", () => {
    const l = gaugeLayout({ ...base, w: 100, h: 100, ticks: 5, minorTicks: 4 });
    expect(roles(l)).not.toContain("minorTick");
    expect(roles(l)).toContain("tick");
    expect(l.texts.filter((t) => t.role === "tick")).toHaveLength(0);
    expect(text(gaugeLayout({ ...base, w: 100, h: 100 }), "min")).toBe("0");
  });

  it("two tick numbers never touch", () => {
    const l = gaugeLayout({ ...base, w: 130, h: 130, min: 0, max: 10000, ticks: 21 });
    const nums = l.texts.filter((t) => t.role === "tick");
    expect(nums.length).toBeGreaterThan(1);
    expect(nums.length).toBeLessThan(21);
    const box = (t: (typeof nums)[number]) => {
      const half = (t.text.length * t.size * 0.6) / 2;
      return { l: t.x - half, r: t.x + half, t: t.y - t.size * 0.8, b: t.y + t.size * 0.2 };
    };
    for (let i = 0; i < nums.length; i++) {
      for (let j = i + 1; j < nums.length; j++) {
        const a = box(nums[i]);
        const b = box(nums[j]);
        expect(a.l < b.r && b.l < a.r && a.t < b.b && b.t < a.b).toBe(false);
      }
    }
  });

  it("the track thickness moves the parts around it", () => {
    const l = gaugeLayout({ ...base, trackThickness: 20, trackCap: "flat", warnHigh: 70 });
    expect(l.shapes[0]).toMatchObject({ role: "track", width: 20, cap: "butt" });
    const th = l.shapes.find((s) => s.role === "threshold");
    // From R − 10 − 3 to R + 10 − 3.
    if (th?.kind !== "line") throw new Error("no threshold");
    const r1 = Math.hypot(th.x1 - l.cx, th.y1 - l.cy);
    const r2 = Math.hypot(th.x2 - l.cx, th.y2 - l.cy);
    expect(r1).toBeCloseTo(l.r - 13);
    expect(r2).toBeCloseTo(l.r + 7);
  });

  it("the shapes of the needle", () => {
    const needle = (needleShape: GaugeInput["needleShape"]) => gaugeLayout({ ...base, needleShape }).shapes.find((s) => s.role === "needle");
    expect(needle("line")?.kind).toBe("line");
    expect(needle("tapered")).toMatchObject({ kind: "polygon" });
    expect((needle("tapered") as { points: number[] }).points).toHaveLength(8);
    expect((needle("triangle") as { points: number[] }).points).toHaveLength(6);
    expect(needle("none")).toBeUndefined();
    expect(roles(gaugeLayout({ ...base, hubSize: 0 }))).not.toContain("hub");
  });

  it("the needle on its way moves the arc, not the text and not the colour", () => {
    const l = gaugeLayout({ ...base, value: 80, needleValue: 30, alarmHigh: 75 });
    expect(text(l, "value")).toBe("80.0");
    expect(l.shapes.find((s) => s.role === "value")).toMatchObject({ start: -135, end: -135 + 0.3 * 270, color: "#ef4444" });
  });

  it("the ease of the needle", () => {
    expect(gaugeEase(0)).toBe(0);
    expect(gaugeEase(1)).toBe(1);
    expect(gaugeEase(0.5)).toBeCloseTo(0.875);
    expect(gaugeEase(2)).toBe(1);
  });

  it("the scale numbers", () => {
    expect(gaugeNumberText(50)).toBe("50");
    expect(gaugeNumberText(-0)).toBe("0");
    expect(gaugeNumberText(49.5)).toBe("49.5");
  });
});
