import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { IconaUI } from "@/ui/IconaUI";
import { filterColumns, formatSize, NO_FILTERS, screensOf, sortProjects, type ColumnFilters, type Sort, type SortKey } from "@/components/benvenuto/projectTable";
import { AnteprimaProgetto } from "@/components/benvenuto/AnteprimaProgetto";
import { MARGINE_PAGINA_BENVENUTO, campoAmpio, pulsantePrimario, pulsanteSecondario, schedaCliccabile } from "@/ui/base";
import { VersioneRuntime } from "@/components/VersioneRuntime";
import { NewProjectModal, type NewProjectTab } from "@/components/benvenuto/NuovoProgetto";
import { InstallaRuntimeModal } from "@/components/benvenuto/InstallaRuntime";
import { api, dimenticaVersioneProgetto } from "@/api/client";
import { conferma } from "@/finestraAvviso/finestraAvviso";
import type { ProjectListEntry } from "@/types";
import { BarraIdentita } from "@/components/BarraIdentita";
import { PairPanel } from "@/components/PairPanel";
import { takePairCode } from "@/pairLink";
import { ChangePasswordScreen } from "@/components/ChangePasswordScreen";

// ── styles ────────────────────────────────────────────────────────────────────
//
// Le costanti locali di prima stanno in `ui/base.ts` dal 28-10-2026: questo file
// si spezza in cinque, e ognuno dei pezzi le usa. I nomi corti restano come
// alias perché le righe che li usano sono centinaia, e cambiarle tutte in un
// commit che sposta file renderebbe illeggibile proprio lo spostamento.
const CARD = schedaCliccabile;
const BTN_PRIMARY = pulsantePrimario;
const BTN_GHOST = pulsanteSecondario;
const INPUT = campoAmpio;

// ── helpers ───────────────────────────────────────────────────────────────────

function formatDate(ms: number | null): string {
  if (!ms) return "—";
  return new Date(ms).toLocaleDateString("it-IT", {
    day: "2-digit", month: "2-digit", year: "numeric",
    hour: "2-digit", minute: "2-digit",
  });
}

// Il modale «Nuovo progetto», il navigatore di cartelle e l'installazione di
// un runtime vivono in `components/benvenuto/` dal 28-10-2026.
type Sezione = "tutti" | "archiviati" | "cestino";

const distintivo: React.CSSProperties = {
  fontSize: 11, color: "var(--brand-text-muted, #94a3b8)", border: "1px solid var(--brand-surface-2, #334155)",
  borderRadius: 4, padding: "1px 6px", whiteSpace: "nowrap", fontFamily: "monospace",
};

// ── WelcomeScreen ─────────────────────────────────────────────────────────────

interface WelcomeScreenProps {
  /** Called once a project has been opened and the user must log in. */
  onProjectOpened: () => void;
}

/** `rif` e l'indirizzo (`<azienda>/<nome>`), `name` serve solo a mostrarlo e
 *  a precompilare il campo: due aziende possono avere lo stesso nome, quindi
 *  la riga in lavorazione si identifica col riferimento. */
type EditingState = { rif: string; name: string; mode: "rename" | "duplicate"; value: string };

/** I byte in GB, come li legge una persona. */
function gb(n: number): string {
  return `${(n / 1_073_741_824).toFixed(1)} GB`;
}

/** Days a project stays in the trash: the server's `trash::RETENTION_DAYS`. */
export const GIORNI_CESTINO = 30;

/** Whole days left before a trashed project is deleted; 0 on its last day. */
export function giorniAllaCancellazione(scadeMs: number, oraMs: number): number {
  return Math.max(0, Math.ceil((scadeMs - oraMs) / (24 * 3600 * 1000)));
}


export type Gruppo = { titolo?: string; altra: boolean; elenco: ProjectListEntry[] };

/** Il titolo di un gruppo: «WEB · 1024×600», «LVGL», oppure niente. */
export function titoloGruppo(p: ProjectListEntry): string | undefined {
  const motore = p.motore ? p.motore.toUpperCase() : undefined;
  const pezzi = [motore, p.risoluzione || undefined].filter(Boolean);
  return pezzi.length ? pezzi.join(" · ") : undefined;
}

/**
 * Raggruppa i progetti per **tecnologia e risoluzione** (maintainer,
 * 12-10-2026): un progetto LVGL e uno web si somigliano nell'elenco e si
 * scoprono diversi solo dopo averli aperti.
 *
 * **Lo stacco delle aziende altrui resta**, e sta fuori dal raggruppamento.
 * Quello non e' un modo di ordinare: e' la riga che dice «da qui in giu' non e'
 * tuo» a chi amministra la piattaforma (scelta del maintainer, 07-10-2026).
 * Mescolare i progetti di un altro cliente fra i propri perche' hanno la stessa
 * risoluzione sarebbe proprio il guasto che quella riga evita.
 *
 * L'azienda, che prima era il titolo del gruppo, ora sta su ogni scheda: senza,
 * cambiando il criterio si sarebbe persa un'informazione invece di
 * aggiungerne due.
 *
 * Un progetto di cui non si sa niente (runtime piu' vecchio, `project.yaml`
 * illeggibile) finisce in un gruppo senza titolo, che va **in fondo**: e' il
 * posto giusto per «non classificato», e tiene la schermata identica a prima
 * su un'installazione che quei campi non li manda.
 */
export function raggruppa(progetti: ProjectListEntry[]): Gruppo[] {
  const gruppi = new Map<string, Gruppo>();
  for (const p of progetti) {
    const altra = p.altra_azienda === true;
    const titolo = titoloGruppo(p);
    const k = `${altra ? "1" : "0"}\u0000${titolo ?? ""}`;
    const g = gruppi.get(k);
    if (g) g.elenco.push(p);
    else gruppi.set(k, { titolo, altra, elenco: [p] });
  }
  return [...gruppi.values()].sort((a, b) => {
    if (a.altra !== b.altra) return a.altra ? 1 : -1;
    // Senza titolo in fondo: «non si sa» non e' una categoria da leggere per
    // prima.
    if (a.titolo === undefined) return 1;
    if (b.titolo === undefined) return -1;
    return a.titolo.localeCompare(b.titolo);
  });
}

/** The flat list: no technology groups, only the split of other companies'
 *  projects (that split is never merged, see `raggruppa`). */
export function senzaRaggruppare(progetti: ProjectListEntry[]): Gruppo[] {
  const mie = progetti.filter((p) => p.altra_azienda !== true);
  const altrui = progetti.filter((p) => p.altra_azienda === true);
  const out: Gruppo[] = [];
  if (mie.length) out.push({ altra: false, elenco: mie });
  if (altrui.length) out.push({ altra: true, elenco: altrui });
  return out;
}

export type OrdineProgetti = "nome" | "modifica" | "apertura";

/** Search by name or company, filter by engine, then sort. */
export function filtraEOrdina(
  progetti: ProjectListEntry[],
  query: string,
  motore: "tutti" | "web" | "lvgl",
  ordine: OrdineProgetti,
): ProjectListEntry[] {
  const q = query.trim().toLowerCase();
  const fuori = progetti.filter((p) =>
    (motore === "tutti" || p.motore === motore) &&
    (!q || p.name.toLowerCase().includes(q) || (p.azienda ?? "").toLowerCase().includes(q)));
  const chiave = (p: ProjectListEntry) =>
    ordine === "apertura" ? (p.last_opened_ms ?? 0) : (p.last_modified_ms ?? 0);
  return [...fuori].sort((a, b) =>
    ordine === "nome" ? a.name.localeCompare(b.name) : chiave(b) - chiave(a));
}

/** Splits a list by company, in the order of first appearance (07-12-2026,
 *  direction A of the new look). The company is a heading of the table; a
 *  project of the implicit company has no heading. */
export function perAzienda(progetti: ProjectListEntry[]): { azienda?: string; elenco: ProjectListEntry[] }[] {
  const out = new Map<string, { azienda?: string; elenco: ProjectListEntry[] }>();
  for (const p of progetti) {
    const k = p.azienda ?? "";
    if (!out.has(k)) out.set(k, { azienda: p.azienda, elenco: [] });
    out.get(k)!.elenco.push(p);
  }
  return [...out.values()];
}

/** The window width, to pick the layout (inline styles have no media query). */
function useMisuraFinestra(): { larghezza: number; altezza: number } {
  const leggi = () => (typeof window === "undefined"
    ? { larghezza: 1280, altezza: 800 }
    : { larghezza: window.innerWidth, altezza: window.innerHeight });
  const [m, setM] = useState(leggi);
  useEffect(() => {
    const on = () => setM(leggi());
    window.addEventListener("resize", on);
    return () => window.removeEventListener("resize", on);
  }, []);
  return m;
}

/** Below this width the sidebar becomes a row and the table loses its columns. */
const LARGHEZZA_COLONNE = 1240;
const COLONNE = "128px minmax(0,1fr) 120px 66px 58px 92px 46px 52px 68px 128px";

const RAGGRUPPA_SALVATO = "sws.welcome.raggruppa";
const ORDINE_SALVATO = "sws.welcome.ordine";

export function WelcomeScreen({ onProjectOpened }: WelcomeScreenProps) {
  const { t } = useTranslation();
  const { larghezza, altezza } = useMisuraFinestra();
  const stretto = larghezza < 640;
  // A short window (a 800×480 panel): the title block gives its room to the list.
  const basso = altezza < 700;
  const [query, setQuery] = useState("");
  const [filtroMotore, setFiltroMotore] = useState<"tutti" | "web" | "lvgl">("tutti");
  const [ordine, setOrdine] = useState<OrdineProgetti>(() => {
    try {
      const v = localStorage.getItem(ORDINE_SALVATO);
      return v === "modifica" || v === "apertura" ? v : "nome";
    } catch { return "nome"; }
  });
  const [raggruppaTech, setRaggruppaTech] = useState<boolean>(() => {
    try { return localStorage.getItem(RAGGRUPPA_SALVATO) === "1"; } catch { return false; }
  });
  const [sezione, setSezione] = useState<Sezione>("tutti");
  /** The project whose «⋯» menu is open. */
  const [menu, setMenu] = useState<string | null>(null);
  /** Chosen by a click on a column header; `null` = the order of `ordine`. */
  const [sort, setSort] = useState<Sort | null>(null);
  const [filters, setFilters] = useState<ColumnFilters>(NO_FILTERS);
  const [projects, setProjects]   = useState<ProjectListEntry[]>([]);
  const [loading, setLoading]     = useState(true);
  const [openingName, setOpening] = useState<string | null>(null);
  const [error, setError]         = useState<string | null>(null);
  const [showNew, setShowNew]     = useState(false);
  const [newTab, setNewTab]       = useState<NewProjectTab>("empty");
  const [showInstalla, setShowInstalla] = useState(false);
  // «Abbina un pannello» with no project: `""` = opened from the menu,
  // a code = opened from the panel QR link.
  const [pairing, setPairing] = useState<string | null>(null);
  const [editing, setEditing]     = useState<EditingState | null>(null);
  const [actionBusy, setActionBusy] = useState<string | null>(null);
  // Il cambio password volontario, chiesto dal menu della barra. Riusa la
  // schermata del cambio OBBLIGATO invece di una seconda copia del modulo:
  // due punti che scrivono la stessa password sono due punti che divergono.
  const [cambioPassword, setCambioPassword] = useState(false);
  // L'avviso di spazio, in cima all'elenco (decisione del maintainer,
  // 08-10-2026: avvisa prima, rifiuta al limite). Qui, perche e la schermata
  // da cui si crea un progetto — cioe il gesto che verrebbe rifiutato.
  const [spazio, setSpazio] = useState<
    { nome: string | null; usato_byte: number; max_byte: number; vicina: boolean; piena: boolean }[]
  >([]);
  useEffect(() => {
    api.spazioMio().then(setSpazio).catch(() => setSpazio([]));
  }, []);
  const loadProjects = async () => {
    setLoading(true);
    try {
      const list = await api.listProjects();
      setProjects(list);
    } catch (e: any) {
      setError(e?.message ?? t("welcome.loadListError"));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => { loadProjects(); }, []);

  // Nel cloud ogni progetto ha il suo container: aprirlo vuol dire **andarci**,
  // non cambiare il progetto attivo di questo processo — che nel gateway non
  // esiste nemmeno, perché il gateway non apre progetti, li smista.
  const [gateway, setGateway] = useState(false);
  useEffect(() => {
    let vivo = true;
    api.identitaStato()
      .then((st) => {
        if (!vivo) return;
        setGateway(!!st.gateway);
        // Arrived from a panel QR (`#pair=…`, kept through the login).
        const code = st.gateway ? takePairCode() : null;
        if (code) setPairing(code);
      })
      .catch(() => { /* runtime vecchio: si continua col modello a istanza singola */ });
    return () => { vivo = false; };
  }, []);

  // Si apre per **riferimento**: `nome` resta solo per i messaggi.
  const handleOpen = async (rif: string, nome: string) => {
    setOpening(rif); setError(null);
    const name = nome;
    if (gateway) {
      // Con la barra finale: è la radice del progetto, e tutto quello che la
      // pagina costruisce da `location.pathname` (il watcher della build, le
      // chiamate con prefisso) deve partire da dentro, non dal livello sopra.
      // Each part encoded: a '#' or a '?' in a name cut the address (review
      // of 25-11-2026).
      window.location.assign(`/p/${rif.split("/").map(encodeURIComponent).join("/")}/`);
      return;
    }
    try {
      await api.openProject(rif);
      // Q30: la versione vista è quella del progetto di **prima**. Tenerla
      // farebbe rifiutare il primo salvataggio su quello nuovo con un 409 che
      // non ha nessuna corsa dietro — un conflitto inventato insegna a
      // ignorare i conflitti veri.
      dimenticaVersioneProgetto();
      onProjectOpened();
    } catch (e: any) {
      setError(t("welcome.errOpen", { name, err: e?.message ?? e }));
    } finally {
      setOpening(null);
    }
  };

  const handleCreated = async (rif: string, nome: string) => {
    setShowNew(false);
    await loadProjects();
    await handleOpen(rif, nome);
  };

  // The X moves a project to the trash (13-11-2026): deleted for good after
  // 30 days. An external project is only taken off the list, as before.
  const handleTrash = async (p: ProjectListEntry) => {
    if (p.external) return handleDelete(p);
    if (!(await conferma(t("welcome.confermaCestino", { name: p.name, n: GIORNI_CESTINO })))) return;
    setActionBusy(p.riferimento); setError(null);
    try {
      await api.trashProject(p.riferimento);
      await loadProjects();
    } catch (e: any) {
      setError(t("welcome.errCestino", { name: p.name, err: e?.message ?? e }));
    } finally {
      setActionBusy(null);
    }
  };
  const handleUntrash = async (p: ProjectListEntry) => {
    setActionBusy(p.riferimento); setError(null);
    try {
      await api.untrashProject(p.riferimento);
      await loadProjects();
    } catch (e: any) {
      setError(t("welcome.errCestino", { name: p.name, err: e?.message ?? e }));
    } finally {
      setActionBusy(null);
    }
  };
  const nelCestino = projects.filter((p) => p.cestino);
  // The live list: not archived, not in the trash, then search + filter + sort.
  const vivi = projects.filter((p) => !p.archiviato && !p.cestino);
  const visibili = filtraEOrdina(vivi, query, filtroMotore, ordine);

  const handleDelete = async (p: ProjectListEntry) => {
    const confirmMsg = p.external
      ? t("welcome.confirmRemoveExternal", { name: p.name })
      : t("welcome.confirmDelete", { name: p.name });
    // Eliminare è per sempre; togliere un esterno dall'elenco lascia i file dove sono.
    if (!(await conferma({
      testo: confirmMsg,
      pericolo: !p.external,
      si: p.external ? t("welcome.removeFromList") : t("common.delete"),
    }))) return;
    setActionBusy(p.riferimento); setError(null);
    try {
      await api.deleteProject(p.riferimento);
      await loadProjects();
    } catch (e: any) {
      setError(t(p.external ? "welcome.errRemove" : "welcome.errDelete", { name: p.name, err: e?.message ?? e }));
    } finally {
      setActionBusy(null);
    }
  };

  // L'archivio (18-10-2026): il progetto resta al suo posto, nascosto e non
  // apribile, e continua a contare nella quota di spazio.
  const archiviati = projects.filter((p) => p.archiviato && !p.cestino);
  const handleArchivia = async (p: ProjectListEntry, archivia: boolean) => {
    if (archivia && !(await conferma(t("welcome.confermaArchivia", { name: p.name })))) return;
    setActionBusy(p.riferimento); setError(null);
    try {
      await (archivia ? api.archiveProject(p.riferimento) : api.unarchiveProject(p.riferimento));
      await loadProjects();
    } catch (e: any) {
      setError(t("welcome.errArchivia", { name: p.name, err: e?.message ?? e }));
    } finally {
      setActionBusy(null);
    }
  };

  const commitRename = async () => {
    if (!editing || editing.mode !== "rename") return;
    const { rif, name, value } = editing;
    const newName = value.trim();
    if (!newName || newName === name) { setEditing(null); return; }
    setActionBusy(rif); setEditing(null); setError(null);
    try {
      await api.renameProject(rif, newName);
      await loadProjects();
    } catch (e: any) {
      setError(t("welcome.errRename", { name, err: e?.message ?? e }));
    } finally {
      setActionBusy(null);
    }
  };

  const commitDuplicate = async () => {
    if (!editing || editing.mode !== "duplicate") return;
    const { rif, name, value } = editing;
    const newName = value.trim();
    if (!newName) { setEditing(null); return; }
    setActionBusy(rif); setEditing(null); setError(null);
    try {
      await api.duplicateProject(rif, newName);
      await loadProjects();
    } catch (e: any) {
      setError(t("welcome.errDuplicate", { name, err: e?.message ?? e }));
    } finally {
      setActionBusy(null);
    }
  };

  // Il cambio password volontario prende tutta la schermata, come quello
  // obbligato: e lo stesso modulo, e mostrarlo in due vesti diverse a seconda
  // di come ci si arriva sarebbe la stessa cosa detta due volte.
  if (cambioPassword) {
    return <ChangePasswordScreen onAnnulla={() => setCambioPassword(false)} />;
  }

  const linea = "1px solid var(--brand-surface-2, #334155)";
  const tenue = "var(--brand-text-muted, #94a3b8)";
  const colonne = larghezza >= LARGHEZZA_COLONNE;
  // The column filters exist only where the columns do.
  const shown = colonne ? sortProjects(filterColumns(visibili, filters, formatDate), sort) : visibili;
  const clearFilters = () => { setQuery(""); setFiltroMotore("tutti"); setFilters(NO_FILTERS); };
  const filtering = !!query || filtroMotore !== "tutti" || (colonne && Object.values(filters).some((v) => v.trim()));

  const header = (key: SortKey, text: string) => {
    const on = sort?.key === key;
    return (
      <button type="button" data-testid={`sort-${key}`} aria-pressed={on}
        onClick={() => setSort(!on ? { key, dir: "asc" } : sort!.dir === "asc" ? { key, dir: "desc" } : null)}
        style={{ background: "none", border: "none", padding: 0, cursor: "pointer", textAlign: "left", font: "inherit", textTransform: "inherit", letterSpacing: "inherit", color: on ? "var(--brand-text, #e2e8f0)" : "inherit", whiteSpace: "nowrap" }}>
        {text}{on ? (sort!.dir === "asc" ? " ▴" : " ▾") : ""}
      </button>
    );
  };
  const campoFiltro: React.CSSProperties = { ...INPUT, width: "100%", minWidth: 0, boxSizing: "border-box", padding: "4px 6px", fontSize: 12 };
  const filtro = (key: keyof ColumnFilters, label: string, placeholder = "") => (
    <input data-testid={`filter-${key}`} aria-label={label} placeholder={placeholder} style={campoFiltro}
      value={filters[key]} onChange={(e) => setFilters({ ...filters, [key]: e.target.value })} />
  );
  const laterale = larghezza >= 760;

  const voceVista = (id: Sezione, testo: string, n: number, testid?: string) => (
    <button type="button" data-testid={testid} aria-pressed={sezione === id} onClick={() => { setSezione(id); setMenu(null); }}
      style={{
        display: "flex", justifyContent: "space-between", alignItems: "center", gap: 10, minHeight: 40, padding: "0 12px",
        borderRadius: 6, border: "none", cursor: "pointer", fontSize: 14, textAlign: "left", color: "inherit",
        background: sezione === id ? "var(--brand-surface-2, #334155)" : "transparent", fontWeight: sezione === id ? 600 : 400,
      }}>
      <span>{testo}</span><span style={{ color: tenue, fontSize: 12 }}>{n}</span>
    </button>
  );
  const voceAzione = (testo: string, onClick: () => void) => (
    <button type="button" onClick={onClick} style={{
      minHeight: 40, padding: "0 12px", border: "none", background: "transparent", color: "inherit",
      cursor: "pointer", fontSize: 14, textAlign: "left", borderRadius: 6,
    }}>{testo}</button>
  );
  const vuoto = (testo: string, extra?: React.ReactNode) => (
    <div style={{ textAlign: "center", color: tenue, padding: 40, border: linea, borderRadius: 8, background: "var(--brand-surface, #1e293b)" }}>
      <div>{testo}</div>{extra}
    </div>
  );

  const riga = (p: ProjectListEntry) => {
    const isOpening  = openingName === p.riferimento;
    const isBusy     = actionBusy  === p.riferimento;
    const isEditing  = editing?.rif === p.riferimento;
    const isRenaming = isEditing && editing?.mode === "rename";
    const isDuping   = isEditing && editing?.mode === "duplicate";
    const dimmed     = (openingName || actionBusy) && !isOpening && !isBusy;
    const aperto     = menu === p.riferimento;
    const apri = () => { if (!openingName && !actionBusy && !isEditing) handleOpen(p.riferimento, p.name); };

    const nome = isRenaming ? (
      <input autoFocus style={{ ...INPUT, padding: "3px 8px", fontSize: 14, width: "100%" }}
        value={editing?.value ?? ""}
        onChange={(e) => setEditing({ ...editing!, value: e.target.value })}
        onKeyDown={(e) => {
          if (e.key === "Enter")  { e.preventDefault(); commitRename(); }
          if (e.key === "Escape") setEditing(null);
        }}
        onBlur={commitRename}
        onClick={(e) => e.stopPropagation()} />
    ) : (
      <span style={{ display: "flex", alignItems: "center", gap: 6, minWidth: 0 }}>
        <span style={{ fontWeight: 600, fontSize: 15, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{p.name}</span>
        {p.external && <span style={distintivo}>{t("welcome.externalBadge")}</span>}
      </span>
    );
    const salvato = isOpening ? t("welcome.opening") : isBusy ? "…" : formatDate(p.last_modified_ms);

    const voceMenu = (testo: string, icona: "matita" | "duplica" | "archivio" | "chiudi", testid: string, onClick: () => void, pericolo = false) => (
      <button type="button" role="menuitem" data-testid={testid} onClick={() => { setMenu(null); onClick(); }}
        style={{
          display: "flex", gap: 10, alignItems: "center", width: "100%", minHeight: 40, padding: "0 12px", border: "none",
          background: "transparent", cursor: "pointer", textAlign: "left", fontSize: 14,
          color: pericolo ? "var(--brand-danger-soft, #fca5a5)" : "var(--brand-text, #e2e8f0)",
        }}>
        <IconaUI nome={icona} px={15} />{testo}
      </button>
    );

    return (
      <div key={p.riferimento}>
        <div data-testid="scheda-progetto" title={p.path} onClick={apri}
          style={{
            display: "grid", gridTemplateColumns: colonne ? COLONNE : "128px minmax(0,1fr) auto", gap: 12,
            alignItems: "center", padding: "8px 16px", borderBottom: linea, opacity: dimmed ? 0.45 : 1,
            cursor: openingName || actionBusy || isEditing ? "default" : "pointer",
          }}>
          <AnteprimaProgetto riferimento={p.riferimento} ms={p.anteprima_ms} riga />
          {colonne ? (
            <>
              {nome}
              <span style={{ color: tenue, fontSize: 13, fontVariantNumeric: "tabular-nums" }}>{salvato}</span>
              <span style={{ fontFamily: "monospace", fontSize: 13 }}>{p.version ? `v${p.version}` : "—"}</span>
              <span>{p.motore ? <span style={distintivo}>{p.motore.toUpperCase()}</span> : null}</span>
              <span style={{ color: tenue, fontSize: 13 }}>{p.risoluzione ?? "—"}</span>
              <span style={{ fontSize: 13, textAlign: "right" }}>{p.tag_count ?? "—"}</span>
              <span style={{ fontSize: 13, textAlign: "right" }}>{p.source_count ?? "—"}</span>
              <span style={{ fontSize: 13, textAlign: "right", whiteSpace: "nowrap" }}>{formatSize(p.size_bytes)}</span>
            </>
          ) : (
            <div style={{ minWidth: 0 }}>
              {nome}
              <div style={{ color: tenue, fontSize: 12, marginTop: 2 }}>
                {[salvato, p.version ? `v${p.version}` : null, p.motore?.toUpperCase()].filter(Boolean).join(" · ")}
                <br />
                {[p.tag_count !== undefined ? `${p.tag_count} ${t("welcome.colTag")}` : null,
                  p.source_count !== undefined ? `${p.source_count} ${t("welcome.colDriver")}` : null,
                  p.size_bytes !== undefined ? formatSize(p.size_bytes) : null].filter(Boolean).join(" · ")}
              </div>
            </div>
          )}
          <div style={{ display: "flex", justifyContent: "flex-end", gap: 4, position: "relative" }} onClick={(e) => e.stopPropagation()}>
            {colonne && (
              <button type="button" onClick={apri} disabled={!!openingName || !!actionBusy}
                style={{ ...BTN_GHOST, padding: "0 14px", minHeight: 36, fontSize: 13, fontWeight: 600, color: "var(--brand-text, #e2e8f0)" }}>
                {t("welcome.open")}
              </button>
            )}
            <button type="button" data-testid={`azioni-${p.riferimento}`} aria-haspopup="menu" aria-expanded={aperto}
              aria-label={t("welcome.altreAzioni", { name: p.name })} title={t("welcome.altreAzioni", { name: p.name })}
              onClick={() => setMenu(aperto ? null : p.riferimento)}
              style={{ width: 40, height: 36, border: "none", background: aperto ? "var(--brand-surface-2, #334155)" : "transparent", color: tenue, borderRadius: 6, cursor: "pointer", fontSize: 18, lineHeight: 1 }}>
              ⋯
            </button>
            {aperto && (
              <>
                <div onClick={() => setMenu(null)} style={{ position: "fixed", inset: 0, zIndex: 20 }} />
                <div role="menu" onKeyDown={(e) => { if (e.key === "Escape") setMenu(null); }}
                  style={{ position: "absolute", right: 0, top: 40, zIndex: 21, width: 240, padding: 6, border: linea, borderRadius: 8, background: "var(--brand-surface, #1e293b)", boxShadow: "0 8px 24px rgba(0,0,0,.35)" }}>
                  {voceMenu(t("editor.rename"), "matita", `rename-${p.riferimento}`,
                    () => setEditing({ rif: p.riferimento, name: p.name, mode: "rename", value: p.name }))}
                  {voceMenu(t("editor.duplicate"), "duplica", `duplicate-${p.riferimento}`,
                    () => setEditing({ rif: p.riferimento, name: p.name, mode: "duplicate", value: `${p.name} ${t("common.copiaSuffisso")}` }))}
                  {!p.external && voceMenu(t("welcome.archivia"), "archivio", `archive-${p.riferimento}`, () => handleArchivia(p, true))}
                  <div style={{ borderTop: linea, margin: "6px 0" }} />
                  {voceMenu(p.external ? t("welcome.removeFromList") : t("welcome.spostaNelCestino"), "chiudi", `trash-${p.riferimento}`, () => handleTrash(p), true)}
                </div>
              </>
            )}
          </div>
        </div>

        {isDuping && (
          <div style={{ display: "flex", gap: 8, alignItems: "center", padding: "8px 16px", borderBottom: linea }}>
            <span style={{ fontSize: 12, color: tenue, whiteSpace: "nowrap" }}>{t("welcome.copyName")}</span>
            <input autoFocus style={{ ...INPUT, padding: "4px 8px", fontSize: 13, flex: 1, minWidth: 0 }}
              value={editing?.value ?? ""}
              onChange={(e) => setEditing({ ...editing!, value: e.target.value })}
              onKeyDown={(e) => {
                if (e.key === "Enter")  { e.preventDefault(); commitDuplicate(); }
                if (e.key === "Escape") setEditing(null);
              }} />
            <button style={{ ...BTN_PRIMARY, padding: "4px 12px", fontSize: 13 }}
              onClick={commitDuplicate} title={t("common.conferma")}><IconaUI nome="conferma" titolo={t("common.conferma")} /></button>
            <button style={{ ...BTN_GHOST, padding: "4px 10px", fontSize: 13 }}
              onClick={() => setEditing(null)} title={t("common.annulla")}><IconaUI nome="chiudi" titolo={t("common.annulla")} /></button>
          </div>
        )}
      </div>
    );
  };

  const intestazione = (testo: string) => (
    <div style={{ padding: "10px 16px 6px", borderBottom: linea, fontSize: 11, textTransform: "uppercase", letterSpacing: 0.8, color: tenue }}>{testo}</div>
  );

  return (
    <div style={{
      // The page does not scroll as a whole: `index-admin.html` hides the
      // overflow of the document. Only the list scrolls; the toolbar and the
      // sidebar stay in view whatever the number of projects.
      display: "flex", flexDirection: "column", height: "100vh", overflow: "hidden", boxSizing: "border-box",
      background: "var(--brand-bg, #0f172a)", color: "var(--brand-text, #e2e8f0)",
      fontFamily: "system-ui, sans-serif, 'SWS Emoji'",
    }}>
      {showNew && (
        <NewProjectModal onClose={() => setShowNew(false)} onCreate={handleCreated} initialTab={newTab} />
      )}
      {showInstalla && <InstallaRuntimeModal gateway={gateway} onClose={() => setShowInstalla(false)} />}
      {pairing !== null && <PairPanel initialCode={pairing} onClose={() => setPairing(null)} />}

      {/* `flex: none`: in a column of fixed height the bar would shrink. The
          padding gives back the room that the bar's negative margin cancels
          (see `BarraIdentita`, same constant). */}
      <div style={{ flex: "none", paddingTop: MARGINE_PAGINA_BENVENUTO, marginBottom: -28 }}>
        <BarraIdentita
          onCambiaPassword={() => setCambioPassword(true)}
          onPairPanel={gateway ? () => setPairing("") : undefined}
        />
      </div>

      {/* Solo chi e vicino o oltre: un avviso che c'e sempre non e un
          avviso. */}
      {spazio.filter((a) => a.vicina).map((a) => (
        <div key={a.nome ?? ""} style={{
          flex: "none", padding: "10px 20px", fontSize: 13, lineHeight: 1.5,
          color: a.piena ? "var(--brand-danger-soft, #fca5a5)" : "var(--brand-warning-soft, #fbbf24)",
          background: a.piena ? "var(--sws-danger-bg, #7f1d1d33)" : "var(--sws-warning-bg, #78350f33)",
          borderBottom: linea,
        }}>
          <IconaUI nome={a.piena ? "chiudi" : "avviso"} px={14} />{" "}
          {t(a.piena ? "welcome.spazioEsaurito" : "welcome.spazioQuasiEsaurito", {
            azienda: a.nome ?? t("welcome.aziendaQuestaInstallazione"),
            usato: gb(a.usato_byte),
            massimo: gb(a.max_byte),
          })}
        </div>
      ))}

      <div style={{ flex: 1, minHeight: 0, display: "flex", flexDirection: laterale ? "row" : "column" }}>
        <nav aria-label={t("welcome.viste")} style={{
          flex: "none", display: "flex", flexDirection: laterale ? "column" : "row", flexWrap: laterale ? "nowrap" : "wrap",
          gap: 4, width: laterale ? 220 : "auto", padding: laterale ? "16px 12px" : "6px 12px", boxSizing: "border-box",
          background: "var(--brand-surface, #1e293b)", borderRight: laterale ? linea : "none", borderBottom: laterale ? "none" : linea,
        }}>
          {voceVista("tutti", t("welcome.vistaTutti"), vivi.length)}
          {voceVista("archiviati", t("welcome.vistaArchiviati"), archiviati.length, "archiviati-toggle")}
          {voceVista("cestino", t("welcome.vistaCestino"), nelCestino.length, "cestino-toggle")}
          {sezione === "tutti" && projects.length > 0 && (
            <label style={{ display: "flex", alignItems: "center", gap: 8, padding: "6px 12px", fontSize: 12, color: tenue, cursor: "pointer" }}>
              <input type="checkbox" checked={raggruppaTech} onChange={(e) => {
                setRaggruppaTech(e.target.checked);
                try { localStorage.setItem(RAGGRUPPA_SALVATO, e.target.checked ? "1" : "0"); } catch { /* private window */ }
              }} />
              {t("welcome.raggruppa")}
            </label>
          )}
          {laterale && <div style={{ borderTop: linea, margin: "10px 0" }} />}
          {gateway && voceAzione(t("welcome.abbinaPannello"), () => setPairing(""))}
          {voceAzione(t("welcome.installRuntime"), () => setShowInstalla(true))}
          {laterale && <div style={{ flex: 1 }} />}
          {laterale && <div style={{ padding: "0 12px" }}><VersioneRuntime /></div>}
        </nav>

        <main style={{ flex: 1, minWidth: 0, minHeight: 0, display: "flex", flexDirection: "column" }}>
          <div data-testid="barra-strumenti" style={{
            flex: "none", display: "flex", flexWrap: "wrap", alignItems: "center", gap: 8,
            padding: stretto ? "8px 12px" : "12px 24px", borderBottom: linea,
          }}>
            {!basso && <h1 style={{ margin: 0, fontSize: 20, marginRight: "auto" }}>{t(sezione === "tutti" ? "welcome.titolo" : sezione === "archiviati" ? "welcome.vistaArchiviati" : "welcome.vistaCestino")}</h1>}
            {sezione === "tutti" && projects.length > 0 && !colonne && (
              <>
                <input type="search" data-testid="cerca-progetti" value={query} onChange={(e) => setQuery(e.target.value)}
                  placeholder={t("welcome.cerca")} aria-label={t("welcome.cerca")}
                  style={{ ...INPUT, flex: stretto ? "1 1 100%" : "0 1 280px", padding: "7px 10px", fontSize: 14 }} />
                <div style={{ display: "flex", border: linea, borderRadius: 6, overflow: "hidden" }}>
                  {(["tutti", "web", "lvgl"] as const).map((m) => (
                    <button key={m} type="button" aria-pressed={filtroMotore === m} onClick={() => setFiltroMotore(m)}
                      style={{ background: filtroMotore === m ? "var(--brand-surface-2, #334155)" : "transparent", color: "inherit", border: "none", minHeight: 34, padding: "0 12px", cursor: "pointer", fontSize: 13 }}>
                      {m === "tutti" ? t("welcome.tutti") : m.toUpperCase()}
                    </button>
                  ))}
                </div>
                <select value={ordine} aria-label={t("welcome.ordine")} title={t("welcome.ordine")}
                  onChange={(e) => {
                    const v = e.target.value as OrdineProgetti;
                    setOrdine(v);
                    try { localStorage.setItem(ORDINE_SALVATO, v); } catch { /* private window */ }
                  }}
                  style={{ ...INPUT, width: "auto", padding: "6px 8px", fontSize: 13 }}>
                  <option value="nome">{t("welcome.ordineNome")}</option>
                  <option value="modifica">{t("welcome.ordineModifica")}</option>
                  <option value="apertura">{t("welcome.ordineApertura")}</option>
                </select>
              </>
            )}
            <button type="button" disabled={!!openingName} title={t("welcome.openFromZipTitle")}
              onClick={() => { setNewTab("zip"); setShowNew(true); }}
              style={{ ...BTN_GHOST, padding: "7px 14px", fontSize: 14, color: "var(--brand-text, #e2e8f0)" }}>
              {t("welcome.openFromZip")}
            </button>
            <button type="button" disabled={!!openingName} onClick={() => { setNewTab("empty"); setShowNew(true); }}
              style={{ ...BTN_PRIMARY, padding: "8px 16px", fontSize: 14 }}>
              {t("welcome.newProjectBtn")}
            </button>
          </div>

          <div style={{ flex: 1, minHeight: 0, overflowY: "auto", padding: stretto ? 12 : "20px 24px" }}>
            {error && (
              <div role="alert" style={{ color: "var(--brand-danger-soft, #fca5a5)", background: "var(--sws-danger-bg, #7f1d1d33)", borderRadius: 6, padding: "10px 14px", marginBottom: 12, fontSize: 13 }}>{error}</div>
            )}
            {loading && vuoto(t("welcome.loading"))}

            {!loading && sezione === "tutti" && projects.length === 0 && (
              // The first access (07-12-2026): the three ways to start, each one
              // a button that opens the new-project window on the right tab.
              <div data-testid="primo-accesso" style={{ textAlign: "center", padding: 40, border: linea, borderRadius: 8, background: "var(--brand-surface, #1e293b)" }}>
                <div style={{ fontSize: 18, fontWeight: 600 }}>{t("welcome.primoAccessoTitolo")}</div>
                <div style={{ color: tenue, fontSize: 13, margin: "6px 0 18px" }}>{t("welcome.noProjects")}</div>
                <div style={{ display: "flex", gap: 10, justifyContent: "center", flexWrap: "wrap" }}>
                  {([
                    ["empty", "welcome.primoVuoto", "welcome.primoVuotoHint"],
                    ["template", "welcome.primoModello", "welcome.primoModelloHint"],
                    ["zip", "welcome.primoZip", "welcome.primoZipHint"],
                  ] as const).map(([tab, titolo, aiuto]) => (
                    <button key={tab} type="button" data-testid={`primo-${tab}`}
                      onClick={() => { setNewTab(tab); setShowNew(true); }}
                      style={{ ...CARD, flexDirection: "column", alignItems: "flex-start", gap: 4, width: 220, textAlign: "left", cursor: "pointer", color: "inherit", background: "var(--brand-bg, #0f172a)" }}>
                      <span style={{ fontWeight: 600, fontSize: 14 }}>{t(titolo)}</span>
                      <span style={{ fontSize: 12, color: tenue }}>{t(aiuto)}</span>
                    </button>
                  ))}
                </div>
              </div>
            )}

            {!loading && sezione === "tutti" && !colonne && projects.length > 0 && shown.length === 0 && vuoto(t("welcome.nessunRisultato"), (
              <button type="button" onClick={clearFilters} style={{ ...BTN_GHOST, marginTop: 14, padding: "7px 14px", fontSize: 14 }}>
                {t("welcome.togliFiltri")}
              </button>
            ))}

            {!loading && sezione === "tutti" && vivi.length > 0 && (colonne || shown.length > 0) && (
              <div style={{ border: linea, borderRadius: 8, background: "var(--brand-surface, #1e293b)" }}>
                {colonne && (
                  // The header and the filters stay in view while the rows scroll.
                  <div style={{ position: "sticky", top: stretto ? -12 : -20, zIndex: 10, background: "var(--brand-surface, #1e293b)", borderBottom: linea, borderRadius: "8px 8px 0 0" }}>
                    <div style={{ display: "grid", gridTemplateColumns: COLONNE, gap: 12, padding: "10px 16px 6px", fontSize: 11, textTransform: "uppercase", letterSpacing: 0.8, color: tenue }}>
                      <span />{header("name", t("welcome.colNome"))}{header("saved", t("welcome.colSalvato"))}{header("version", t("welcome.colVersione"))}
                      {header("engine", t("welcome.colMotore"))}{header("screen", t("welcome.colSchermo"))}{header("tags", t("welcome.colTag"))}
                      {header("sources", t("welcome.colDriver"))}{header("size", t("welcome.colDimensione"))}<span />
                    </div>
                    <div style={{ display: "grid", gridTemplateColumns: COLONNE, gap: 12, padding: "0 16px 8px", alignItems: "center" }}>
                      <span />
                      <input type="search" data-testid="cerca-progetti" value={query} onChange={(e) => setQuery(e.target.value)}
                        placeholder={t("welcome.cerca")} aria-label={t("welcome.cerca")} style={campoFiltro} />
                      {filtro("saved", t("welcome.colSalvato"))}
                      {filtro("version", t("welcome.colVersione"))}
                      <select data-testid="filter-engine" aria-label={t("welcome.colMotore")} value={filtroMotore}
                        onChange={(e) => setFiltroMotore(e.target.value as "tutti" | "web" | "lvgl")} style={{ ...campoFiltro, padding: "3px 2px" }}>
                        <option value="tutti">{t("welcome.tutti")}</option><option value="web">WEB</option><option value="lvgl">LVGL</option>
                      </select>
                      <select data-testid="filter-screen" aria-label={t("welcome.colSchermo")} value={filters.screen}
                        onChange={(e) => setFilters({ ...filters, screen: e.target.value })} style={{ ...campoFiltro, padding: "3px 2px" }}>
                        <option value="">{t("welcome.tutti")}</option>
                        {screensOf(vivi).map((r) => <option key={r} value={r}>{r}</option>)}
                      </select>
                      {filtro("tags", t("welcome.colTag"), "≥")}
                      {filtro("sources", t("welcome.colDriver"), "≥")}
                      {filtro("size", t("welcome.filtroMB"), "≥ MB")}
                      {filtering
                        ? <button type="button" data-testid="clear-filters" onClick={clearFilters} style={{ ...BTN_GHOST, padding: "4px 8px", fontSize: 12 }}>{t("welcome.togliFiltriBreve")}</button>
                        : <span />}
                    </div>
                  </div>
                )}
                {colonne && shown.length === 0 && (
                  <div style={{ padding: 32, textAlign: "center", color: tenue }}>{t("welcome.nessunRisultato")}</div>
                )}
                {/* Companies are headings (choice of the maintainer, 07-10-2026).
                    Before the first company that is not yours there is one
                    notice, said once and not on every row. */}
                {(raggruppaTech ? raggruppa(shown) : senzaRaggruppare(shown)).map((g, i, tutti) => (
                  <div key={`${g.altra ? "1" : "0"}-${g.titolo ?? ""}`}>
                    {g.altra && !tutti[i - 1]?.altra && (
                      <div style={{ display: "flex", alignItems: "center", gap: 8, padding: "14px 16px 6px", borderBottom: linea, fontSize: 11, color: tenue }}>
                        <IconaUI nome="bandiera" px={13} /><span>{t("welcome.altreAziende")}</span>
                      </div>
                    )}
                    {raggruppaTech && intestazione(g.titolo ?? t("welcome.senzaFormato"))}
                    {perAzienda(g.elenco).map((az) => (
                      <div key={az.azienda ?? ""}>
                        {az.azienda && intestazione(az.azienda)}
                        {az.elenco.map(riga)}
                      </div>
                    ))}
                  </div>
                ))}
              </div>
            )}

            {/* L'archivio: il progetto resta al suo posto, per riprenderlo o
                spostarlo nel cestino. */}
            {!loading && sezione === "archiviati" && archiviati.length === 0 && vuoto(t("welcome.nessunArchiviato"))}
            {!loading && sezione === "archiviati" && archiviati.map((p) => (
              <div key={p.riferimento} data-testid={`archiviato-${p.riferimento}`} style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: 10, padding: "10px 14px", marginBottom: 8, border: linea, borderRadius: 8, background: "var(--brand-surface, #1e293b)" }}>
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div style={{ fontSize: 15, fontWeight: 600 }}>{p.name}{p.azienda ? ` · ${p.azienda}` : ""}</div>
                  <div style={{ fontSize: 12, color: tenue }}>
                    {t("welcome.archiviatoIl", { date: formatDate(p.archiviato?.quando_ms ?? null), da: p.archiviato?.da || "?" })}
                  </div>
                </div>
                <button type="button" data-testid={`unarchive-${p.riferimento}`} disabled={actionBusy === p.riferimento}
                  style={{ ...BTN_GHOST, padding: "6px 12px", fontSize: 13 }} onClick={() => handleArchivia(p, false)}>{t("welcome.ripristina")}</button>
                <button type="button" title={t("editor.delete")} disabled={actionBusy === p.riferimento}
                  style={{ ...BTN_GHOST, padding: "6px 10px" }} onClick={() => handleTrash(p)}><IconaUI nome="chiudi" titolo={t("editor.delete")} /></button>
              </div>
            ))}

            {/* The trash (13-11-2026), with the days left. */}
            {!loading && sezione === "cestino" && (
              <div data-testid="cestino-titolo" style={{ fontSize: 13, marginBottom: 4 }}>
                {t("welcome.cestino", { n: nelCestino.length, giorni: GIORNI_CESTINO })}
              </div>
            )}
            {!loading && sezione === "cestino" && <div style={{ fontSize: 12, color: tenue, marginBottom: 12 }}>{t("welcome.cestinoNota")}</div>}
            {!loading && sezione === "cestino" && nelCestino.length === 0 && vuoto(t("welcome.cestinoVuoto"))}
            {!loading && sezione === "cestino" && nelCestino.map((p) => {
              const giorni = giorniAllaCancellazione(p.cestino!.scade_ms, Date.now());
              return (
                <div key={p.riferimento} data-testid={`cestino-${p.riferimento}`} style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: 10, padding: "10px 14px", marginBottom: 8, border: linea, borderRadius: 8, background: "var(--brand-surface, #1e293b)" }}>
                  <div data-testid={`cestino-giorni-${p.riferimento}`}
                    title={t("welcome.cestinoScade", { date: formatDate(p.cestino!.scade_ms) })}
                    style={{
                      width: 52, flexShrink: 0, textAlign: "center", padding: "4px 0", borderRadius: 6,
                      background: giorni <= 3 ? "var(--sws-danger-bg, #7f1d1d55)" : "var(--brand-bg, #0f172a)",
                      color: giorni <= 3 ? "var(--brand-danger-soft, #fca5a5)" : "var(--brand-text-2, #cbd5e1)",
                    }}>
                    <div style={{ fontSize: 18, fontWeight: 700, lineHeight: 1.1 }}>{giorni}</div>
                    <div style={{ fontSize: 10 }}>{t("welcome.cestinoGiorni", { count: giorni })}</div>
                  </div>
                  <div style={{ flex: 1, minWidth: 0 }}>
                    <div style={{ fontSize: 15, fontWeight: 600 }}>{p.name}{p.azienda ? ` · ${p.azienda}` : ""}</div>
                    <div style={{ fontSize: 12, color: tenue }}>
                      {t("welcome.cestinoIl", { date: formatDate(p.cestino!.quando_ms), da: p.cestino!.da || "?" })}
                    </div>
                  </div>
                  <button type="button" data-testid={`untrash-${p.riferimento}`} disabled={actionBusy === p.riferimento}
                    style={{ ...BTN_GHOST, padding: "6px 12px", fontSize: 13 }} onClick={() => handleUntrash(p)}>{t("welcome.ripristina")}</button>
                  <button type="button" data-testid={`delete-now-${p.riferimento}`} disabled={actionBusy === p.riferimento}
                    style={{ ...BTN_GHOST, padding: "6px 12px", fontSize: 13 }} onClick={() => handleDelete(p)}>{t("welcome.eliminaOra")}</button>
                </div>
              );
            })}
          </div>
        </main>
      </div>
    </div>
  );
}
