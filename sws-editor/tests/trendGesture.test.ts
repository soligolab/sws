import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { IDLE, step, type GestureContext, type GestureEffect, type GestureEvent } from "@/canvas/trendGesture";

// The same cases as `sws-core/src/trend_gesture.rs`: the two engines must
// answer a gesture in the same way.
const fx = JSON.parse(readFileSync(resolve(__dirname, "../../tests/fixtures/trend-gestures.json"), "utf8")) as {
  base: GestureContext;
  cases: {
    name: string;
    context?: Partial<GestureContext>;
    events: GestureEvent[];
    effects: GestureEffect[][];
    final: string;
  }[];
};

describe("trend gestures (shared fixture)", () => {
  for (const k of fx.cases) {
    it(k.name, () => {
      const ctx: GestureContext = { ...fx.base, ...k.context };
      let state = IDLE;
      const seen: GestureEffect[][] = [];
      for (const e of k.events) {
        const r = step(state, e, ctx);
        state = r.state;
        seen.push(r.effects);
      }
      expect(seen).toEqual(k.effects);
      expect(state.phase).toBe(k.final);
    });
  }
});
