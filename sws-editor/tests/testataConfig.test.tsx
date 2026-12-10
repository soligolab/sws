/** The fixed header of the Configuration (25-11-2026, UI rule 4): the Save, the tabs with
 *  changes and the green bar. */
import { render, screen, cleanup, act } from "@testing-library/react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import i18n from "../src/i18n";
import { useAppStore } from "../src/store";
import { BarraEsito, etichettaSezione, StatoSalvataggio } from "../src/config/testata";

beforeAll(async () => { await i18n.changeLanguage("en"); });
afterEach(() => { cleanup(); vi.useRealTimers(); });

const t = (k: string) => i18n.t(k);

describe("the header of the Configuration", () => {
  it("names the tab of each pending section", () => {
    expect(etichettaSezione("tags", t)).toBe("Tags");
    expect(etichettaSezione("sources", t)).toBe("Protocols");
    expect(etichettaSezione("symbol_style", t)).toBe("Style");
    expect(etichettaSezione("users", t)).toBe("Users");
    expect(etichettaSezione("ai:tags", t)).toBe("Tags");
    expect(etichettaSezione("qualcosa", t)).toBe("qualcosa");
  });

  it("says which tabs are not saved, and the Save writes them all", async () => {
    const saveAll = vi.fn(async () => {});
    useAppStore.setState({
      saveAll, saveStatus: "idle",
      pendingSections: { tags: async () => {}, alarms: async () => {} },
    });
    render(<StatoSalvataggio />);
    expect(screen.getByTestId("testata-modificate").textContent).toBe("Not saved: Tags, Alarms");
    await act(async () => { screen.getByTestId("testata-salva").click(); });
    expect(saveAll).toHaveBeenCalledTimes(1);
    useAppStore.setState({ pendingSections: {} });
  });

  it("says how many tabs the Save writes, and «Saved» when there is nothing", () => {
    useAppStore.setState({ saveStatus: "idle", pendingSections: { tags: async () => {}, alarms: async () => {} } });
    render(<StatoSalvataggio />);
    expect(screen.getByTestId("testata-salva").textContent).toBe("Save 2");
    act(() => { useAppStore.setState({ pendingSections: {} }); });
    const b = screen.getByTestId("testata-salva") as HTMLButtonElement;
    expect(b.textContent).toBe("Saved");
    expect(b.disabled).toBe(true);
  });

  it("keeps the green bar until the next change, and says what was saved", () => {
    // Phase 2c (10-12-2026): the bar went away after 3 s, and the maintainer
    // saw the «Saved» of the Users page at the third try (25-11-2026).
    vi.useFakeTimers();
    useAppStore.setState({ saveStatus: "idle", saveError: null, ultimiTagCreati: [], pendingSections: { tags: async () => {} } });
    render(<BarraEsito />);
    act(() => { useAppStore.setState({ saveStatus: "saving" }); });
    act(() => { useAppStore.setState({ saveStatus: "ok", pendingSections: {} }); });
    expect(screen.getByTestId("barra-salvato").textContent).toContain("Saved: Tags");
    act(() => { vi.advanceTimersByTime(60_000); });
    act(() => { useAppStore.setState({ saveStatus: "idle" }); });
    expect(screen.getByTestId("barra-salvato")).toBeTruthy();
    act(() => { useAppStore.setState({ pendingSections: { alarms: async () => {} } }); });
    expect(screen.queryByTestId("barra-salvato")).toBeNull();
    useAppStore.setState({ pendingSections: {} });
    vi.useRealTimers();
  });

  it("closes the green bar with ✕, and keeps a failure until closed", () => {
    useAppStore.setState({ saveStatus: "saving", saveError: null, ultimiTagCreati: [], pendingSections: {} });
    render(<BarraEsito />);
    act(() => { useAppStore.setState({ saveStatus: "ok" }); });
    act(() => { screen.getByRole("button").click(); });
    expect(screen.queryByTestId("barra-salvato")).toBeNull();

    act(() => { useAppStore.setState({ saveStatus: "saving" }); });
    act(() => { useAppStore.setState({ saveStatus: "error", saveError: "tags: 500" }); });
    expect(screen.getByTestId("barra-errore").textContent).toContain("tags: 500");
    act(() => { screen.getByRole("button").click(); });
    expect(screen.queryByTestId("barra-errore")).toBeNull();
  });
});
