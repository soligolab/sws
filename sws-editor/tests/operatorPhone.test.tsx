/** The operator on the phone (phase 2c, board «Specifiche dell'operatore»):
 *  the frame under 600 px, «In questa pagina», the confirmation with «Tieni
 *  premuto», the connection states, and the pages drawn for a phone. */
import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@/ws/singletonWs", () => {
  const stream = { readyState: 1, on() {}, off() {}, send: () => true };
  return { socketCondiviso: () => ({ prendi: () => stream, corrente: () => stream, chiudi: () => {}, riprova: () => {} }) };
});
vi.mock("@/api/client", async () => {
  const real = await vi.importActual<typeof import("@/api/client")>("@/api/client");
  const no = () => Promise.reject(new Error("no runtime in the test"));
  return { ...real, api: { ...real.api, getSystemStatus: no, statoAggiornamento: no, getAlarms: () => Promise.resolve([]),
    ackAlarm: vi.fn(() => Promise.resolve()) } };
});

import "../src/i18n/index";
import i18n from "i18next";
import { RuntimeView } from "@/runtime-view/RuntimeView";
import { useAppStore } from "@/store";
import { connectionStateOf } from "@/operator/connection";
import { viewportKindOf } from "@/operator/viewport";
import { clampZoom } from "@/operator/Stage";
import { pageRows, phonePagesOf, trendTagsOf, formatRowValue, type CommandRow } from "@/operator/pageValues";
import { CommandSheet, HOLD_MS } from "@/operator/CommandSheet";
import { alarmsToShow, unackedCount } from "@/operator/OperatorSections";
import type { AlarmState, SynopticObject } from "@/types";

const OBJECTS = [
  { id: "g1", type: "gauge", x: 0, y: 0, tag: "flow", unit: "l/s", name: "Portata" },
  { id: "t1", type: "text", x: 0, y: 0, tag: "flow" },
  { id: "b1", type: "button", x: 0, y: 0, tag: "run", label: "Avvia", write_value: true, name: "Marcia turbina" },
  { id: "sp", type: "setpoint", x: 0, y: 0, tag: "sp", min: 0, max: 100 },
  { id: "r1", type: "rect", x: 0, y: 0 },
  { id: "tr", type: "trend", x: 0, y: 0, trend_tags: [{ tag: "flow" }, { tag: "press" }] },
] as unknown as SynopticObject[];

describe("the model of the phone", () => {
  it("reads the connection state from the stale measure", () => {
    expect(connectionStateOf(null)).toBe("online");
    expect(connectionStateOf(6)).toBe("reconnecting");
    expect(connectionStateOf(10)).toBe("offline");
  });

  it("chooses the frame under 600 px, and the turned phone", () => {
    expect(viewportKindOf(390, 844, true)).toBe("phone");
    expect(viewportKindOf(844, 390, true)).toBe("phone-landscape");
    expect(viewportKindOf(844, 390, false)).toBe("full");
    expect(viewportKindOf(1280, 800, false)).toBe("full");
  });

  it("keeps the zoom between 50 and 400 %, and under the fit when the fit is smaller", () => {
    expect(clampZoom(10, 0.37)).toBe(4);
    expect(clampZoom(0.1, 0.37)).toBe(0.37);
    expect(clampZoom(0.1, 0.8)).toBe(0.5);
  });

  it("lists the values and the commands of the page, one row for each tag", () => {
    const rows = pageRows(OBJECTS, [{ id: "run", description: "Turbine run" } as never]);
    expect(rows.map((r) => `${r.kind}:${r.kind === "value" ? r.tag : r.key}`)).toEqual(["value:flow", "command:b1", "command:sp"]);
    expect(rows[0].label).toBe("Portata");
    const b = rows[1] as CommandRow;
    expect(b.actionLabel).toBe("Avvia");
    expect(b.action.type === "write" && b.action.writes(undefined)).toEqual([{ tag: "run", value: true }]);
  });

  it("toggles a boolean and clamps an increment", () => {
    const rows = pageRows([
      { id: "a", type: "button", x: 0, y: 0, tag: "x", button_mode: "toggle" },
      { id: "b", type: "button", x: 0, y: 0, tag: "n", button_mode: "increment", step: 5, max: 12 },
      { id: "c", type: "button", x: 0, y: 0, tag: "m", button_mode: "momentary" },
    ] as unknown as SynopticObject[], []);
    expect(rows).toHaveLength(2);
    const [a, b] = rows as CommandRow[];
    expect(a.action.type === "write" && a.action.writes({ value: true, quality: "Good", timestamp_ms: 0 })).toEqual([{ tag: "x", value: false }]);
    expect(b.action.type === "write" && b.action.writes({ value: 10, quality: "Good", timestamp_ms: 0 })).toEqual([{ tag: "n", value: 12 }]);
  });

  it("formats the value with the decimals, the labels and on/off", () => {
    expect(formatRowValue(23.456, 1, undefined, ["On", "Off"])).toBe("23.5");
    expect(formatRowValue(2, undefined, { 2: "Auto" }, ["On", "Off"])).toBe("Auto");
    expect(formatRowValue(true, undefined, undefined, ["On", "Off"])).toBe("On");
    expect(formatRowValue(null, 1, undefined, ["On", "Off"])).toBe("—");
  });

  it("finds the phone pages and the trend tags", () => {
    expect(phonePagesOf([{ id: "a" }, { id: "b", phone: true }]).map((p) => p.id)).toEqual(["b"]);
    expect(trendTagsOf([{ objects: OBJECTS }])).toEqual(["flow", "press"]);
  });

  it("puts the alarms to acknowledge first by priority", () => {
    const a = (id: string, severity: "Info" | "Warning" | "Critical", isa: AlarmState["isa_state"]) =>
      ({ def: { id, tag: "x", severity }, isa_state: isa, activated_at_ms: 1 }) as unknown as AlarmState;
    const all = { i: a("i", "Info", "active_unacked"), c: a("c", "Critical", "active_acked"), w: a("w", "Warning", "normal_unacked"), n: a("n", "Critical", "normal") };
    expect(alarmsToShow(all, false).map((x) => x.def.id)).toEqual(["c", "w", "i"]);
    expect(alarmsToShow(all, true).map((x) => x.def.id)).toEqual(["w", "i"]);
    expect(unackedCount(all)).toBe(2);
  });
});

describe("the confirmation with «Tieni premuto»", () => {
  const row = pageRows(OBJECTS, [])[1] as CommandRow;
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); });

  const mount = (over: Partial<Parameters<typeof CommandSheet>[0]> = {}) => {
    const onWrite = vi.fn();
    const r = render(<CommandSheet row={row} title="Plant" current={{ value: false, quality: "Good", timestamp_ms: 0 }}
      connection="online" user="anna" role="Operator" missingRole={null} onWrite={onWrite} onClose={() => {}} onLogin={() => {}} {...over} />);
    return { onWrite, ...r };
  };

  it("sends the command only when the bar is full", () => {
    const { onWrite } = mount();
    const hold = screen.getByTestId("op-hold");
    fireEvent.pointerDown(hold, { pointerId: 1 });
    act(() => { vi.advanceTimersByTime(HOLD_MS - 100); });
    expect(onWrite).not.toHaveBeenCalled();
    act(() => { vi.advanceTimersByTime(200); });
    expect(onWrite).toHaveBeenCalledWith("run", true);
    expect(screen.getByTestId("op-sheet-sent")).toBeTruthy();
  });

  it("sends nothing if the finger leaves the button", () => {
    const { onWrite } = mount();
    const hold = screen.getByTestId("op-hold");
    fireEvent.pointerDown(hold, { pointerId: 1 });
    act(() => { vi.advanceTimersByTime(800); });
    fireEvent.pointerLeave(hold);
    act(() => { vi.advanceTimersByTime(2000); });
    expect(onWrite).not.toHaveBeenCalled();
    expect(hold.getAttribute("data-holding")).toBe("0");
  });

  it("sends nothing if the connection falls while the finger is down", () => {
    const { onWrite, rerender } = mount();
    fireEvent.pointerDown(screen.getByTestId("op-hold"), { pointerId: 1 });
    act(() => { vi.advanceTimersByTime(800); });
    rerender(<CommandSheet row={row} title="Plant" current={undefined} connection="reconnecting" user="anna" role="Operator"
      missingRole={null} onWrite={onWrite} onClose={() => {}} onLogin={() => {}} />);
    act(() => { vi.advanceTimersByTime(2000); });
    expect(onWrite).not.toHaveBeenCalled();
  });

  it("shows the role it needs in place of the button", () => {
    mount({ missingRole: "Supervisor" });
    expect(screen.queryByTestId("op-hold")).toBeNull();
    expect(screen.getByTestId("op-sheet-role").textContent).toContain("Supervisor");
  });

  it("shows the state now and after", () => {
    mount();
    expect(screen.getByTestId("op-sheet-after").textContent).not.toBe("—");
  });
});

describe("the viewer on a phone", () => {
  const width = window.innerWidth;
  beforeEach(async () => {
    await act(async () => { await i18n.changeLanguage("it"); });
    vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
    Object.defineProperty(window, "innerWidth", { configurable: true, value: 390 });
    useAppStore.setState({
      authToken: "no-auth", authRole: "Operator", authUser: "anna", tagValues: { flow: { value: 42, quality: "Good", timestamp_ms: Date.now() } },
      project: { meta: { name: "Centrale" }, tags: [], types: [] } as never, alarms: {},
      pages: [
        { id: "p1", name: "Impianto", width: 1024, height: 600, objects: OBJECTS },
        { id: "p2", name: "Pensiline", width: 1024, height: 600, objects: [] },
      ] as never,
      currentPageId: "p1",
    });
  });
  afterEach(() => {
    Object.defineProperty(window, "innerWidth", { configurable: true, value: width });
    vi.unstubAllGlobals();
  });

  it("puts the operator frame around the page, without the page bar", () => {
    render(<RuntimeView />);
    expect(screen.getByTestId("operator-frame").getAttribute("data-layout")).toBe("portrait");
    expect(screen.getByTestId("op-connection-chip").getAttribute("data-state")).toBe("online");
    expect(screen.getByTestId("op-value-flow").textContent).toContain("42");
    expect(screen.getByTestId("op-command-b1")).toBeTruthy();
    // The stage only shows: a cover takes the touches.
    expect(screen.getByTestId("op-stage-cover")).toBeTruthy();
  });

  it("changes the page from the list, and opens the four sections", () => {
    render(<RuntimeView />);
    fireEvent.click(screen.getByTestId("op-title"));
    fireEvent.click(screen.getByTestId("op-page-p2"));
    expect(useAppStore.getState().currentPageId).toBe("p2");
    fireEvent.click(screen.getByTestId("op-section-alarms"));
    expect(screen.getByTestId("op-alarms")).toBeTruthy();
    fireEvent.click(screen.getByTestId("op-section-trend"));
    expect(screen.getByTestId("op-trend")).toBeTruthy();
    fireEvent.click(screen.getByTestId("op-section-more"));
    expect(screen.getByTestId("op-more")).toBeTruthy();
  });

  it("a command opens the confirmation, not the write", () => {
    render(<RuntimeView />);
    fireEvent.click(screen.getByTestId("op-command-open-b1"));
    expect(screen.getByTestId("op-sheet")).toBeTruthy();
  });

  it("opens the phone pages when the project has them", () => {
    useAppStore.setState({
      pages: [
        { id: "p1", name: "Impianto", width: 1024, height: 600, objects: OBJECTS },
        { id: "ph", name: "Telefono", width: 390, height: 844, objects: [], phone: true },
      ] as never,
    });
    render(<RuntimeView />);
    expect(screen.queryByTestId("operator-frame")).toBeNull();
    expect(useAppStore.getState().currentPageId).toBe("ph");
  });
});
