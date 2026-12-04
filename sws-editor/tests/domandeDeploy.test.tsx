// The questions of a deploy in one window (plan
// docs/plans/2026-12-04-deploy-utenti-e-connessione.md, phase B).
import { render, fireEvent, cleanup } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import "../src/i18n/index";
import { FinestraDomandeDeploy } from "../src/store/DomandeDeploy";
import type { Dati428 } from "../src/store/conferme428";

afterEach(cleanup);

const domande: Dati428[] = [
  { conferma: "sostituisce-progetti", progetto: "Casa (verticale)", progetti: [{ nome: "Casa" }],
    scelte: ["same_plant", "keep_users", "delete_all"], erede: "Casa", stesso_impianto: null, sostituisci_utenti: true },
  { conferma: "utenti-sostituiti", utenti_progetto: ["admin"], utenti_dispositivo: ["mauro"], utenti: [] },
  { conferma: "rotate-screen", current: 0, wanted: 1, portrait: true },
];

describe("FinestraDomandeDeploy", () => {
  it("one «Proceed» for all; it waits for the choice of the plant", () => {
    const fine = vi.fn();
    const { getByTestId, queryByTestId } = render(<FinestraDomandeDeploy domande={domande} fine={fine} />);
    expect(getByTestId("domanda-impianto")).toBeTruthy();
    expect(getByTestId("domanda-utenti")).toBeTruthy();
    expect(getByTestId("domanda-rotazione")).toBeTruthy();
    expect((getByTestId("domande-procedi") as HTMLButtonElement).disabled).toBe(true);
    // «Keep the users»: the project's users do not travel, their question goes.
    fireEvent.click(getByTestId("scelta-keep_users").querySelector("input")!);
    expect(queryByTestId("domanda-utenti")).toBeNull();
    fireEvent.click(getByTestId("domande-procedi"));
    expect(fine).toHaveBeenCalledWith({
      confirmNoUsers: false, confirmReplace: true, confirmMissingSymbols: false,
      confirmUsersChange: false, confirmRotation: true, replaceMode: "keep_users",
    });
  });

  it("with the same plant the users question stays and is confirmed", () => {
    const fine = vi.fn();
    const { getByTestId } = render(<FinestraDomandeDeploy domande={domande} fine={fine} />);
    fireEvent.click(getByTestId("scelta-same_plant").querySelector("input")!);
    fireEvent.click(getByTestId("domande-procedi"));
    expect(fine.mock.calls[0][0]).toMatchObject({ replaceMode: "same_plant", confirmUsersChange: true, confirmRotation: true });
  });

  it("«Cancel» sends nothing", () => {
    const fine = vi.fn();
    const { getByTestId } = render(<FinestraDomandeDeploy domande={domande} fine={fine} />);
    fireEvent.click(getByTestId("domande-annulla"));
    expect(fine).toHaveBeenCalledWith(null);
  });
});
