/** The projects page (06-12-2026): search, engine filter, sort, the flat list
 *  and the «recently opened» strip. */
import { describe, expect, it } from "vitest";
import type { ProjectListEntry } from "../src/types";
import { filtraEOrdina, senzaRaggruppare, ultimiAperti } from "../src/components/WelcomeScreen";

function voce(name: string, extra: Partial<ProjectListEntry> = {}): ProjectListEntry {
  return {
    name, riferimento: `-/${name}`, path: `/p/${name}`, external: false,
    last_opened_ms: null, last_modified_ms: 1000, has_project_yaml: true, ...extra,
  } as ProjectListEntry;
}

describe("filtraEOrdina", () => {
  const elenco = [
    voce("pompe", { motore: "web", last_modified_ms: 3000, last_opened_ms: 50 }),
    voce("caldaia", { motore: "lvgl", last_modified_ms: 1000, azienda: "Rossi" }),
    voce("serra", { motore: "web", last_modified_ms: 2000, last_opened_ms: 90 }),
  ];
  it("sorts by name", () => {
    expect(filtraEOrdina(elenco, "", "tutti", "nome").map((p) => p.name)).toEqual(["caldaia", "pompe", "serra"]);
  });
  it("sorts by last modified, newest first", () => {
    expect(filtraEOrdina(elenco, "", "tutti", "modifica").map((p) => p.name)).toEqual(["pompe", "serra", "caldaia"]);
  });
  it("sorts by last opened, never opened last", () => {
    expect(filtraEOrdina(elenco, "", "tutti", "apertura").map((p) => p.name)).toEqual(["serra", "pompe", "caldaia"]);
  });
  it("filters by engine", () => {
    expect(filtraEOrdina(elenco, "", "lvgl", "nome").map((p) => p.name)).toEqual(["caldaia"]);
  });
  it("searches the name and the company, ignoring case", () => {
    expect(filtraEOrdina(elenco, "POM", "tutti", "nome").map((p) => p.name)).toEqual(["pompe"]);
    expect(filtraEOrdina(elenco, "rossi", "tutti", "nome").map((p) => p.name)).toEqual(["caldaia"]);
  });
  it("does not change the input", () => {
    const copia = [...elenco];
    filtraEOrdina(elenco, "", "tutti", "nome");
    expect(elenco).toEqual(copia);
  });
});

describe("ultimiAperti", () => {
  it("returns the opened ones, newest first, at most n", () => {
    const e = [voce("a", { last_opened_ms: 10 }), voce("b"), voce("c", { last_opened_ms: 30 }), voce("d", { last_opened_ms: 20 })];
    expect(ultimiAperti(e, 2).map((p) => p.name)).toEqual(["c", "d"]);
  });
  it("skips archived and trashed projects", () => {
    const e = [
      voce("a", { last_opened_ms: 10, archiviato: { quando_ms: 1, da: "x" } }),
      voce("b", { last_opened_ms: 20, cestino: { quando_ms: 1, da: "x", scade_ms: 9 } }),
      voce("c", { last_opened_ms: 5 }),
    ];
    expect(ultimiAperti(e).map((p) => p.name)).toEqual(["c"]);
  });
});

describe("senzaRaggruppare", () => {
  it("keeps other companies' projects apart, with no technology title", () => {
    const g = senzaRaggruppare([voce("a"), voce("b", { altra_azienda: true }), voce("c")]);
    expect(g.map((x) => [x.altra, x.titolo, x.elenco.map((p) => p.name)])).toEqual([
      [false, undefined, ["a", "c"]],
      [true, undefined, ["b"]],
    ]);
  });
  it("returns no group for an empty list", () => {
    expect(senzaRaggruppare([])).toEqual([]);
  });
});
