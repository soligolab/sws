/** The finger and the mouse on the trend: one state machine for the two
 *  engines (plan `docs/plans/2026-12-10-grafici-trend-e-barre.md`, phase T1).
 *
 *  Rust twin: `sws-runtime/crates/sws-core/src/trend_gesture.rs`. The cases are
 *  in `tests/fixtures/trend-gestures.json`, read by the tests of both.
 *
 *  The machine knows only pixels. The caller converts x to a time, draws the
 *  reading and the zoom box, and changes the view. The rules:
 *  - a tap pins the values window at that point; a tap far from the pinned
 *    line moves it there; a tap on the line (10 px) closes it;
 *  - a finger drag reads the values; on release the window stays pinned;
 *  - hold the finger still 500 ms, then drag: a zoom box;
 *  - with a zoom, a drag pans (the mouse with Shift draws a zoom box);
 *  - in markers mode a tap adds a marker, or removes the one under it. */

/** A move up to this distance on each axis is still a tap. */
export const MOVE_THRESHOLD_PX = 8;
/** Hold the finger still this long and the drag selects a zoom. */
export const HOLD_MS = 500;
/** The target of the finger is this much larger than the drawn line or button. */
export const FINGER_MARGIN_PX = 10;
/** The legend entries are text: a small margin only. */
const LEGEND_MARGIN_PX = 2;

export interface Rect { x: number; y: number; w: number; h: number }

export interface GestureContext {
  /** The plot area: a tap outside it (and outside legend and buttons) does nothing. */
  plot: Rect;
  legend: { rect: Rect; index: number }[];
  /** Buttons drawn in the chart (LVGL). On the web they are DOM buttons: empty. */
  buttons: { rect: Rect; id: number }[];
  /** The x of the pinned window, or null when there is none or it is off the plot. */
  pinX: number | null;
  markerXs: number[];
  markersMode: boolean;
  zoomed: boolean;
  panEnabled: boolean;
}

export type PointerKind = "finger" | "mouse";
export type GesturePhase = "idle" | "pressed" | "reading" | "panning" | "selecting";

export interface GestureState {
  phase: GesturePhase;
  x0: number;
  y0: number;
  x: number;
  y: number;
  t0: number;
  kind: PointerKind;
  shift: boolean;
}

export type GestureEvent =
  | { type: "down"; x: number; y: number; t: number; kind: PointerKind; shift?: boolean }
  | { type: "move"; x: number; y: number; t: number }
  | { type: "up"; x: number; y: number; t: number }
  | { type: "tick"; t: number }
  | { type: "cancel" };

export type GestureEffect =
  | { type: "read"; x: number }
  | { type: "readEnd" }
  | { type: "selectBox"; x0: number; y0: number; x1: number; y1: number }
  | { type: "selectEnd" }
  | { type: "zoom"; x0: number; y0: number; x1: number; y1: number; withY: boolean }
  | { type: "panPreview"; dx: number }
  | { type: "panCommit"; dx: number }
  | { type: "panCancel" }
  | { type: "pin"; x: number }
  | { type: "unpin" }
  | { type: "legend"; index: number }
  | { type: "button"; id: number }
  | { type: "marker"; x: number }
  | { type: "markerRemove"; index: number };

export const IDLE: GestureState = { phase: "idle", x0: 0, y0: 0, x: 0, y: 0, t0: 0, kind: "finger", shift: false };

const inside = (r: Rect, x: number, y: number, m: number) =>
  x >= r.x - m && x <= r.x + r.w + m && y >= r.y - m && y <= r.y + r.h + m;

const beyond = (s: GestureState, x: number, y: number) =>
  Math.abs(x - s.x0) > MOVE_THRESHOLD_PX || Math.abs(y - s.y0) > MOVE_THRESHOLD_PX;

/** What a tap at (x, y) does, in this order: legend, button, outside the plot,
 *  marker, the pinned line, a new pin. */
export function tapAt(x: number, y: number, c: GestureContext): GestureEffect[] {
  for (const l of c.legend) {
    if (inside(l.rect, x, y, LEGEND_MARGIN_PX)) return [{ type: "legend", index: l.index }];
  }
  for (const b of c.buttons) {
    if (inside(b.rect, x, y, FINGER_MARGIN_PX)) return [{ type: "button", id: b.id }];
  }
  if (!inside(c.plot, x, y, 0)) return [];
  if (c.markersMode) {
    let best = -1;
    let bestD = Infinity;
    c.markerXs.forEach((mx, i) => {
      const d = Math.abs(mx - x);
      if (d <= FINGER_MARGIN_PX && d < bestD) { best = i; bestD = d; }
    });
    return best >= 0 ? [{ type: "markerRemove", index: best }] : [{ type: "marker", x }];
  }
  if (c.pinX !== null && Math.abs(x - c.pinX) <= FINGER_MARGIN_PX) return [{ type: "unpin" }];
  return [{ type: "pin", x }];
}

const clampToPlot = (x: number, p: Rect) => Math.min(p.x + p.w, Math.max(p.x, x));

function move(s: GestureState, x: number, y: number, t: number, c: GestureContext): { state: GestureState; effects: GestureEffect[] } {
  const n: GestureState = { ...s, x, y };
  const fx: GestureEffect[] = [];
  switch (s.phase) {
    case "idle":
      return { state: s, effects: [] };
    case "pressed":
      if (beyond(s, x, y)) {
        const pan = c.zoomed && c.panEnabled && !(s.kind === "mouse" && s.shift);
        if (pan) {
          n.phase = "panning";
          if (s.kind === "finger") fx.push({ type: "readEnd" });
          fx.push({ type: "panPreview", dx: x - s.x0 });
        } else if (s.kind === "mouse") {
          n.phase = "selecting";
          fx.push({ type: "selectBox", x0: s.x0, y0: s.y0, x1: x, y1: y });
        } else {
          n.phase = "reading";
          fx.push({ type: "read", x });
        }
      } else if (s.kind === "finger") {
        if (t - s.t0 >= HOLD_MS) {
          n.phase = "selecting";
          fx.push({ type: "readEnd" }, { type: "selectBox", x0: s.x0, y0: s.y0, x1: x, y1: y });
        } else {
          fx.push({ type: "read", x });
        }
      }
      break;
    case "reading":
      fx.push({ type: "read", x });
      break;
    case "panning":
      fx.push({ type: "panPreview", dx: x - s.x0 });
      break;
    case "selecting":
      fx.push({ type: "selectBox", x0: s.x0, y0: s.y0, x1: x, y1: y });
      break;
  }
  return { state: n, effects: fx };
}

/** One event: the next state and what the caller must do, in order. */
export function step(s: GestureState, e: GestureEvent, c: GestureContext): { state: GestureState; effects: GestureEffect[] } {
  switch (e.type) {
    case "down": {
      const state: GestureState = {
        phase: "pressed", x0: e.x, y0: e.y, x: e.x, y: e.y, t0: e.t, kind: e.kind, shift: e.shift ?? false,
      };
      return { state, effects: e.kind === "finger" ? [{ type: "read", x: e.x }] : [] };
    }
    case "move":
      return move(s, e.x, e.y, e.t, c);
    case "tick":
      if (s.phase === "pressed" && s.kind === "finger" && e.t - s.t0 >= HOLD_MS) {
        return {
          state: { ...s, phase: "selecting" },
          effects: [{ type: "readEnd" }, { type: "selectBox", x0: s.x0, y0: s.y0, x1: s.x, y1: s.y }],
        };
      }
      return { state: s, effects: [] };
    case "up": {
      if (s.phase === "idle") return { state: s, effects: [] };
      // An up away from the last move counts as a move there first; only its
      // new state matters, not what it would draw.
      const m = s.x !== e.x || s.y !== e.y ? move(s, e.x, e.y, e.t, c).state : s;
      const fx: GestureEffect[] = [];
      switch (m.phase) {
        case "pressed":
          if (m.kind === "finger") fx.push({ type: "readEnd" });
          fx.push(...tapAt(m.x0, m.y0, c));
          break;
        case "reading":
          fx.push({ type: "readEnd" });
          if (!c.markersMode) fx.push({ type: "pin", x: clampToPlot(m.x, c.plot) });
          break;
        case "panning":
          fx.push({ type: "panCommit", dx: m.x - m.x0 });
          break;
        case "selecting":
          fx.push({ type: "selectEnd" });
          if (beyond(m, m.x, m.y)) {
            fx.push({
              type: "zoom", x0: m.x0, y0: m.y0, x1: m.x, y1: m.y,
              withY: Math.abs(m.y - m.y0) > MOVE_THRESHOLD_PX,
            });
          } else {
            fx.push(...tapAt(m.x0, m.y0, c));
          }
          break;
      }
      return { state: IDLE, effects: fx };
    }
    case "cancel": {
      const fx: GestureEffect[] = [];
      if (s.phase === "reading" || (s.phase === "pressed" && s.kind === "finger")) fx.push({ type: "readEnd" });
      if (s.phase === "panning") fx.push({ type: "panCancel" });
      if (s.phase === "selecting") fx.push({ type: "selectEnd" });
      return { state: IDLE, effects: fx };
    }
  }
}
