/** Phase 3 of the gauge plan: the style in the properties panel. The style
 *  is the first field of the section «Style»; the parts that the style does
 *  not use (the needle and the dial of the arc and of the ring) are behind a
 *  «+»; a change of style makes absent the fields equal to the defaults of
 *  the old style (the angles that the IDE wrote in every gauge before). The
 *  layout of the styles is tested on the shared fixture (`gaugeLayout.test.ts`). */
import { fireEvent, render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import i18n from "../src/i18n";
import { GruppoAttivo, ObjectProps } from "../src/editor/EditorShell";
import type { SynopticObject } from "@/types";

const gauge = (extra: Partial<SynopticObject> = {}) => ({
  id: "g", type: "gauge", x: 0, y: 0, width: 160, height: 140, tag: "t", min: 0, max: 100, ...extra,
}) as unknown as SynopticObject;

function panel(obj: SynopticObject, onChange = vi.fn()) {
  const r = render(
    <GruppoAttivo.Provider value="tutti">
      <ObjectProps obj={obj} pages={[]} functions={[]} onChange={onChange} onDelete={() => {}} />
    </GruppoAttivo.Provider>,
  );
  const style = [...r.container.querySelectorAll("select")].find((s) => [...s.options].some((o) => o.value === "ring"))!;
  const plus = (key: string) => [...r.container.querySelectorAll("button")]
    .find((b) => b.textContent === `+ ${i18n.t(`props.${key}`)}`);
  return { r, style, plus, onChange };
}

describe("the style of the gauge in the properties panel", () => {
  it("shows the style, and hides the needle and the dial of the arc behind a «+»", () => {
    const { style, plus, r } = panel(gauge({ gauge_style: "arc" }));
    expect(style.value).toBe("arc");
    expect(plus("gaugeNeedle")).toBeDefined();
    expect(plus("gaugeDial")).toBeDefined();
    fireEvent.click(plus("gaugeNeedle")!);
    expect(plus("gaugeNeedle")).toBeUndefined();
    expect(r.container.textContent).toContain(i18n.t("props.gaugeNeedleShape"));
  });

  it("the classic shows every part", () => {
    const { style, plus } = panel(gauge());
    expect(style.value).toBe("classic");
    expect(plus("gaugeNeedle")).toBeUndefined();
    expect(plus("gaugeDial")).toBeUndefined();
  });

  it("an arc with a needle field shows the needle", () => {
    const { plus } = panel(gauge({ gauge_style: "arc", gauge_hub_size: 4 }));
    expect(plus("gaugeNeedle")).toBeUndefined();
    expect(plus("gaugeDial")).toBeDefined();
  });

  it("a change of style makes absent the angles of the old style, not the ones chosen by hand", () => {
    const old = panel(gauge({ gauge_start_angle: -135, gauge_end_angle: 135, gauge_track_cap: "flat" }));
    fireEvent.change(old.style, { target: { value: "arc" } });
    expect(old.onChange).toHaveBeenLastCalledWith({ gauge_start_angle: undefined, gauge_end_angle: undefined, gauge_style: "arc" });
    old.r.unmount();
    const hand = panel(gauge({ gauge_style: "arc", gauge_start_angle: -90 }));
    fireEvent.change(hand.style, { target: { value: "classic" } });
    expect(hand.onChange).toHaveBeenLastCalledWith({ gauge_style: undefined });
  });

  it("the instrument shows the needle and the dial, without the colour of the value arc", () => {
    const { style, plus, r } = panel(gauge({ gauge_style: "instrument" }));
    expect(style.value).toBe("instrument");
    expect(plus("gaugeNeedle")).toBeUndefined();
    expect(plus("gaugeDial")).toBeUndefined();
    expect(r.container.textContent).not.toContain(i18n.t("props.gaugeArcColor"));
    r.unmount();
    // The editor writes `fill` in every gauge: still no colour of the arc.
    const withFill = panel(gauge({ gauge_style: "instrument", fill: "#22c55e" }));
    expect(withFill.r.container.textContent).not.toContain(i18n.t("props.gaugeArcColor"));
    withFill.r.unmount();
    const arc = panel(gauge({ gauge_style: "arc", fill: "#22c55e" }));
    expect(arc.r.container.textContent).toContain(i18n.t("props.gaugeArcColor"));
  });

  it("ISA-101 shows the pointer, hides the dial behind a «+», and has no colour of the value arc", () => {
    const { style, plus, r } = panel(gauge({ gauge_style: "isa", fill: "#22c55e" }));
    expect(style.value).toBe("isa");
    expect([...style.options].find((o) => o.value === "isa")!.textContent).toBe(i18n.t("props.gaugeStyleIsa"));
    expect(plus("gaugeNeedle")).toBeUndefined();
    expect(plus("gaugeDial")).toBeDefined();
    expect(r.container.textContent).not.toContain(i18n.t("props.gaugeArcColor"));
    const shape = [...r.container.querySelectorAll("select")].find((s) => [...s.options].some((o) => o.value === "tapered"))!;
    expect(shape.value).toBe("triangle");
  });

  it("the grey minor ticks of the instrument follow the step of the scale", () => {
    const minor = (extra: Partial<SynopticObject>) => {
      const { r } = panel(gauge({ gauge_style: "instrument", ...extra }));
      const label = [...r.container.querySelectorAll("div")].find((d) => d.textContent === i18n.t("props.gaugeMinorTicks"))!;
      const value = label.parentElement!.querySelector("input")!.value;
      r.unmount();
      return value;
    };
    // 0–100 in 6 ticks: a step of 20, one minor tick; 0–250: a step of 50, four.
    expect(minor({})).toBe("1");
    expect(minor({ max: 250 })).toBe("4");
    expect(minor({ gauge_minor_ticks: 2 })).toBe("2");
  });
});
