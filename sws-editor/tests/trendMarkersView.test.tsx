/** The measure markers of the expanded trend (plan
 *  `docs/plans/2026-12-10-grafici-trend-e-barre.md`, phase T4). The rules of
 *  the list are tested on the shared fixture (`trendMarkers.test.ts`); here the
 *  taps on the chart, the pair, the table and its notes. */
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import type { HistoryMeasures, Sample, TraceMeasures } from "@/types";

const history = vi.hoisted(() => ({
  served: 0,
  samples: [] as Sample[],
  measures: null as HistoryMeasures | null,
  asked: [] as { tags: string[]; fromMs: number; toMs: number }[],
}));

vi.mock("@/api/client", async () => {
  const real = await vi.importActual<typeof import("@/api/client")>("@/api/client");
  return {
    ...real,
    api: {
      getHistory: async () => { history.served++; return history.samples; },
      getHistoryBuckets: async () => [],
      getAlarmHistory: async () => [],
      exportHistoryCsv: () => {},
      getHistoryMeasures: async (tags: string[], fromMs: number, toMs: number) => {
        history.asked.push({ tags, fromMs, toMs });
        return history.measures;
      },
    },
  };
});

import "../src/i18n/index";
import { TrendExpandedModal } from "@/canvas/TrendExpanded";
import { MARKER_COLOR } from "@/canvas/TrendCanvas";

if (typeof window.PointerEvent === "undefined") {
  class PointerEventShim extends MouseEvent {
    pointerId: number;
    pointerType: string;
    constructor(type: string, init: PointerEventInit = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 1;
      this.pointerType = init.pointerType ?? "mouse";
    }
  }
  (window as unknown as { PointerEvent: unknown }).PointerEvent = PointerEventShim;
}

/** A 2D context that records the texts drawn, with the colour in force. */
type Call = { fn: string; args: unknown[]; fillStyle: unknown };
const calls: Call[] = [];
const W = 800;
const H = 400;
beforeAll(() => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(
    (() => new Proxy({} as Record<string, unknown>, {
      get(target, prop: string) {
        if (prop === "measureText") return (s: string) => ({ width: s.length * 6 });
        if (prop in target) return target[prop];
        return (...args: unknown[]) => { calls.push({ fn: prop, args, fillStyle: target.fillStyle }); };
      },
      set(target, prop: string, v) { target[prop] = v; return true; },
    })) as unknown as HTMLCanvasElement["getContext"],
  );
  vi.spyOn(HTMLCanvasElement.prototype, "getBoundingClientRect").mockImplementation(
    () => ({ left: 0, top: 0, width: W, height: H, right: W, bottom: H, x: 0, y: 0, toJSON: () => ({}) }),
  );
  // The modal sizes the canvas from its container.
  Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, get: () => W });
  Object.defineProperty(HTMLElement.prototype, "clientHeight", { configurable: true, get: () => H });
});
afterAll(() => {
  delete (HTMLElement.prototype as unknown as Record<string, unknown>).clientWidth;
  delete (HTMLElement.prototype as unknown as Record<string, unknown>).clientHeight;
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

/** The texts of the last complete draw (each one starts by filling the background). */
function lastTexts(): { text: string; color: unknown }[] {
  let start = 0;
  calls.forEach((c, i) => { if (c.fn === "fillRect" && c.args[0] === 0 && c.args[1] === 0) start = i; });
  return calls.slice(start).filter((c) => c.fn === "fillText").map((c) => ({ text: String(c.args[0]), color: c.fillStyle }));
}

const trace = (tag: string, m: Partial<TraceMeasures>): TraceMeasures => ({
  tag, boolean: false, samples: 4, covered_ms: 1_800_000, value_from: null, value_to: null, delta: null,
  min: null, max: null, mean: null, integral_h: null, slope_per_h: null, on_ms: null, switches: null, ...m,
});

const NOW = Date.now();
beforeEach(() => {
  calls.length = 0;
  history.served = 0;
  history.asked = [];
  history.samples = Array.from({ length: 7 }, (_, i) => ({ ts_ms: NOW - 600_000 + i * 100_000, value: 10 + i, quality: "Good" as const }));
  history.measures = {
    from_ms: 0, to_ms: 1_800_000,
    measures: [
      trace("power", { value_from: 1200, value_to: 1200, delta: 0, min: 1200, max: 1200, mean: 1200, integral_h: 600, slope_per_h: 0 }),
      trace("pump", { boolean: true, value_from: 0, value_to: 1, on_ms: 900_000, switches: 6 }),
    ],
  };
});

async function mount(maxMarkers?: number) {
  const r = render(
    <TrendExpandedModal
      tags={["power", "pump"]}
      windowS={600}
      seriesUnits={["W", undefined]}
      seriesDecimals={[0, undefined]}
      maxMarkers={maxMarkers}
      onClose={() => {}}
    />,
  );
  await waitFor(() => expect(history.served).toBeGreaterThan(0));
  await act(async () => { await Promise.resolve(); });
  const canvas = r.container.querySelector("canvas")!;
  return { ...r, canvas };
}

let pointer = 0;
const tap = async (canvas: HTMLCanvasElement, x: number) => {
  const p = { pointerId: ++pointer, pointerType: "touch", button: 0, clientX: x, clientY: H / 2 };
  await act(async () => {
    fireEvent.pointerDown(canvas, p);
    fireEvent.pointerUp(canvas, p);
  });
};
const options = (testId: string) =>
  Array.from(screen.getByTestId(testId).querySelectorAll("option")).map((o) => o.textContent?.split(" · ")[0]);

describe("the measure markers of the expanded trend", () => {
  it("without markers, the note says how to put them; the old button ✛ is gone", async () => {
    await mount();
    expect(screen.getByTestId("trend-measures-note").textContent).toMatch(/2/);
    expect(screen.queryByText("✛")).toBeNull();
    expect(screen.queryByTestId("trend-marker-from")).toBeNull();
  });

  it("two taps make M1 and M2; the measures go from the earlier to the later", async () => {
    const { canvas } = await mount();
    await tap(canvas, 500);
    await tap(canvas, 300);
    await waitFor(() => expect(history.asked).toHaveLength(1));
    const a = history.asked[0];
    expect(a.tags).toEqual(["power", "pump"]);
    expect(a.fromMs).toBeLessThan(a.toMs);
    // M2 is the earlier one: it comes first.
    expect(screen.getByTestId("trend-measures-span").textContent).toMatch(/^M2 → M1 · Δt /);
    const table = await screen.findByTestId("trend-measures-table");
    const power = within(table).getByTestId("trend-measures-row-0");
    expect(power.textContent).toContain("1200 W");
    expect(power.textContent).toContain("600 Wh");
    const pump = within(table).getByTestId("trend-measures-row-1");
    expect(pump.textContent).toContain("15m (50 %)");
    expect(pump.textContent).toContain("6");
    // The markers are drawn, both amber (they are the pair); no pinned window.
    const texts = lastTexts();
    expect(texts).toContainEqual({ text: "M1", color: MARKER_COLOR });
    expect(texts).toContainEqual({ text: "M2", color: MARKER_COLOR });
    expect(texts.some((t) => t.text.startsWith("power: "))).toBe(false);
  });

  it("a third tap with the default maximum drops M1", async () => {
    const { canvas } = await mount();
    await tap(canvas, 300);
    await tap(canvas, 400);
    await tap(canvas, 500);
    expect(options("trend-marker-from")).toEqual(["M2", "M3"]);
  });

  it("with trend_max_markers 3, three markers stay, and «from» picks another one", async () => {
    const { canvas } = await mount(3);
    await tap(canvas, 300);
    await tap(canvas, 400);
    await tap(canvas, 500);
    expect(options("trend-marker-from")).toEqual(["M1", "M2", "M3"]);
    // The second tap made the pair M1-M2, the third M2-M3: two requests.
    await waitFor(() => expect(history.asked).toHaveLength(2));
    expect(screen.getByTestId("trend-measures-span").textContent).toMatch(/^M2 → M3 /);
    await act(async () => { fireEvent.change(screen.getByTestId("trend-marker-from"), { target: { value: "1" } }); });
    await waitFor(() => expect(history.asked).toHaveLength(3));
    expect(screen.getByTestId("trend-measures-span").textContent).toMatch(/^M1 → M3 /);
    expect(history.asked[2].fromMs).toBeLessThan(history.asked[1].fromMs);
    expect(history.asked[2].toMs).toBe(history.asked[1].toMs);
  });

  it("a tap on a marker removes it", async () => {
    const { canvas } = await mount();
    await tap(canvas, 300);
    await tap(canvas, 500);
    expect(screen.getByTestId("trend-marker-from")).toBeTruthy();
    await tap(canvas, 502);
    expect(screen.queryByTestId("trend-marker-from")).toBeNull();
    expect(lastTexts().map((t) => t.text)).toContain("M1");
    expect(lastTexts().map((t) => t.text)).not.toContain("M2");
  });

  it("«Clear markers» removes them, and the numbers start again at M1", async () => {
    const { canvas } = await mount();
    await tap(canvas, 300);
    await tap(canvas, 400);
    await tap(canvas, 500);
    await act(async () => { fireEvent.click(screen.getByTestId("trend-markers-clear")); });
    expect(screen.queryByTestId("trend-marker-from")).toBeNull();
    await tap(canvas, 300);
    await tap(canvas, 500);
    expect(options("trend-marker-from")).toEqual(["M1", "M2"]);
  });

  it("a hidden trace leaves the table, and the measures are not asked again", async () => {
    const { canvas } = await mount();
    await tap(canvas, 300);
    await tap(canvas, 500);
    await screen.findByTestId("trend-measures-row-1");
    await act(async () => { fireEvent.click(screen.getByRole("button", { name: /pump/ })); });
    expect(screen.queryByTestId("trend-measures-row-1")).toBeNull();
    expect(screen.getByTestId("trend-measures-row-0")).toBeTruthy();
    // Without an on/off trace, no columns «on» and «switches».
    expect(screen.getByTestId("trend-measures-table").querySelectorAll("th")).toHaveLength(9);
    expect(history.asked).toHaveLength(1);
  });

  it("an old gateway that does not compute the measures: the note says so", async () => {
    history.measures = null;
    const { canvas } = await mount();
    await tap(canvas, 300);
    await tap(canvas, 500);
    await waitFor(() => expect(history.asked).toHaveLength(1));
    await waitFor(() => expect(screen.getByTestId("trend-measures-note").textContent).toMatch(/gateway/));
    expect(screen.queryByTestId("trend-measures-table")).toBeNull();
  });
});
