// The IDE preferences go with the account (plan
// docs/archive/2026-12-04-impostazioni-progetto-preferenze-account.md, part 2).
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import i18n from "../src/i18n";
import { api } from "../src/api/client";
import { useAppStore } from "../src/store";
import { applica, avviaPreferenzeAccount, azzeraPreferenzeAccount, caricaDallAccount, raccogli } from "../src/auth/accountPreferences";
import { leggiPersonalizzate } from "../src/scorciatoie/registro";

beforeEach(() => {
  vi.useFakeTimers();
  localStorage.clear();
  azzeraPreferenzeAccount();
  useAppStore.setState({ authUser: "mauro@example.org", authToken: "t", themeMode: "dark", disposizioneIde: "classica", misuraIcone: 24, ideStyle: "colorful" });
  void i18n.changeLanguage("en");
});
afterEach(() => { vi.useRealTimers(); vi.restoreAllMocks(); });

describe("account preferences", () => {
  it("the account wins over the browser, and nothing goes back to the account", async () => {
    vi.spyOn(api, "getIdePreferences").mockResolvedValue({
      prefs: { v: 1, theme: "light", lang: "it", layout: "vscode", iconSize: 20, style: "sober", shortcuts: { guida: "Mod+H" } },
    });
    const put = vi.spyOn(api, "putIdePreferences").mockResolvedValue(undefined);
    await caricaDallAccount();
    const st = useAppStore.getState();
    expect([st.themeMode, st.disposizioneIde, st.misuraIcone, st.ideStyle]).toEqual(["light", "vscode", 20, "sober"]);
    expect(i18n.language).toBe("it");
    expect(leggiPersonalizzate()).toEqual({ guida: "Mod+H" });
    // The browser copy follows: the next start has the right theme before the login.
    expect(localStorage.getItem("sws.ide.disposizione")).toBe("vscode");
    vi.advanceTimersByTime(5000);
    expect(put).not.toHaveBeenCalled();
  });

  it("an empty account takes the preferences of the browser, once", async () => {
    vi.spyOn(api, "getIdePreferences").mockResolvedValue({ prefs: null });
    const put = vi.spyOn(api, "putIdePreferences").mockResolvedValue(undefined);
    await caricaDallAccount();
    expect(put).toHaveBeenCalledTimes(1);
    expect(put.mock.calls[0][0]).toMatchObject({ v: 1, theme: "dark", layout: "classica", iconSize: 24 });
  });

  it("no account (404): the preferences stay in the browser, in silence", async () => {
    vi.spyOn(api, "getIdePreferences").mockRejectedValue(new Error("404"));
    const put = vi.spyOn(api, "putIdePreferences").mockResolvedValue(undefined);
    avviaPreferenzeAccount();
    await caricaDallAccount();
    useAppStore.getState().setMisuraIcone(28);
    vi.advanceTimersByTime(5000);
    expect(put).not.toHaveBeenCalled();
    expect(localStorage.getItem("sws.ide.misuraIcone")).toBe("28");
  });

  it("a change goes to the account 1 s after the last one, whole", async () => {
    vi.spyOn(api, "getIdePreferences").mockResolvedValue({ prefs: raccogli() as never });
    const put = vi.spyOn(api, "putIdePreferences").mockResolvedValue(undefined);
    avviaPreferenzeAccount();
    await caricaDallAccount();
    useAppStore.getState().setMisuraIcone(16);
    vi.advanceTimersByTime(500);
    useAppStore.getState().setDisposizioneIde("vscode");
    vi.advanceTimersByTime(900);
    expect(put).not.toHaveBeenCalled();
    vi.advanceTimersByTime(200);
    expect(put).toHaveBeenCalledTimes(1);
    expect(put.mock.calls[0][0]).toMatchObject({ iconSize: 16, layout: "vscode", theme: "dark" });
  });

  it("a key that is not valid leaves the local value", () => {
    applica({ theme: "pink", iconSize: 99, layout: 3, soberColors: { dark: {} }, shortcuts: [1] });
    const st = useAppStore.getState();
    expect([st.themeMode, st.misuraIcone, st.disposizioneIde]).toEqual(["dark", 24, "classica"]);
  });
});
