import { describe, expect, it } from "vitest";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { barLayout, type BarLayout, type BarLayoutInput } from "@/canvas/barChart/barLayout";

// The same cases as `sws-core/src/bar_layout.rs`: the browser and the panel
// draw the bar chart with the same layout (phase B1 of the trend and bar
// chart plan). With SWS_RIGENERA_BAR_LAYOUT=1 the layouts are written again
// from the inputs: look at the diff before the commit.
const path = resolve(__dirname, "../../tests/fixtures/bar-layout.json");
const fx = JSON.parse(readFileSync(path, "utf8")) as {
  _comment: string;
  cases: { name: string; input: BarLayoutInput; layout: BarLayout }[];
};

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

describe("bar chart layout — the cases of the fixture", () => {
  if (process.env.SWS_RIGENERA_BAR_LAYOUT === "1") {
    it("writes the layouts again", () => {
      for (const k of fx.cases) k.layout = barLayout(k.input);
      writeFileSync(path, JSON.stringify(fx, null, 1) + "\n");
    });
    return;
  }

  for (const k of fx.cases) {
    it(k.name, () => {
      // Through JSON, as Rust reads it: an absent field is null.
      const got = JSON.parse(JSON.stringify(barLayout(k.input)));
      expect(same(got, k.layout, "layout")).toBeNull();
    });
  }

  it("a value that is not a number counts as 0", () => {
    const base = fx.cases[0].input;
    const zero = barLayout({ ...base, values: base.values.map((v, i) => (i === 0 ? 0 : v)) });
    expect(barLayout({ ...base, values: base.values.map((v, i) => (i === 0 ? Number.NaN : v)) })).toEqual(zero);
  });

  it("with the font size 10 the bands are the numbers of the web before B1", () => {
    const k = fx.cases[0];
    // 220 high: 20 above, 28 for the names under the columns.
    expect(k.layout.plot).toEqual({ x: 8, y: 20, w: 274, h: 172 });
  });
});
