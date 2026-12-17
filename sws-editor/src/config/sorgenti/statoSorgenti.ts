/** Lo stato delle sorgenti e dei loro dispositivi, per i pallini dell'albero
 *  della Configurazione e delle card (04-10-2026).
 *
 *  Con un dispositivo connesso lo stato è **il suo**: l'albero dei tag mostra i
 *  valori del pannello, e al collaudo del 04-10-2026 i pallini erano invece
 *  quelli del runtime dell'IDE sul PC (bus rosso: «/dev/ttyCOM2 non esiste»)
 *  sopra variabili che si aggiornavano. Un runtime del pannello che non ha la
 *  rotta (anteriore alla rc.23) dà pallini grigi, non quelli del PC.
 *
 *  Un solo polling di `GET /api/sources/stato` (ogni 5 s) finché almeno un
 *  componente lo guarda: l'albero e la card aperta non ne fanno due. È lo
 *  stato del runtime con cui l'IDE parla. Una sorgente assente dalla risposta
 *  non è avviata (ferma, disarmata, o mai salvata): «non attiva».
 */
import { useSyncExternalStore } from "react";
import { api } from "@/api/client";
import { useAppStore } from "@/store";
import type { StatoCollegamento, StatoSorgente } from "@/types";

const INTERVALLO_MS = 5000;

let istantanea: Record<string, StatoSorgente> = {};
const ascoltatori = new Set<() => void>();
let timer: ReturnType<typeof setInterval> | null = null;

async function leggi() {
  try {
    istantanea = useAppStore.getState().remoteConnected ? await api.remoteStatoSorgenti() : await api.statoSorgenti();
  } catch {
    // Nessun progetto aperto, o un runtime di prima che non ha l'endpoint:
    // niente pallini, nessun errore a schermo.
    istantanea = {};
  }
  ascoltatori.forEach((f) => f());
}

function iscrivi(f: () => void): () => void {
  ascoltatori.add(f);
  if (timer === null) {
    void leggi();
    timer = setInterval(() => void leggi(), INTERVALLO_MS);
  }
  return () => {
    ascoltatori.delete(f);
    if (ascoltatori.size === 0 && timer !== null) {
      clearInterval(timer);
      timer = null;
    }
  };
}

export function useStatoSorgenti(): Record<string, StatoSorgente> {
  return useSyncExternalStore(iscrivi, () => istantanea, () => istantanea);
}

/** Il colore di un pallino: risponde (con o senza errori parziali), non
 *  risponde, non attivo, e in messa in servizio (17-12-2026): il bus seriale ha
 *  prestato la porta alla messa in servizio di un modulo e non legge niente. */
export type ColoreStato = "ok" | "parziale" | "errore" | "spento" | "messaInServizio";

export function coloreStato(s: StatoCollegamento | undefined): ColoreStato {
  if (!s || s.stato === "mai_connesso") return "spento";
  if (s.stato === "non_risponde") return "errore";
  if (s.stato === "in_messa_in_servizio") return "messaInServizio";
  return s.errore ? "parziale" : "ok";
}

export const COLORI_STATO: Record<ColoreStato, string> = {
  ok: "var(--brand-success, #22c55e)",
  parziale: "var(--brand-warning, #f59e0b)",
  errore: "var(--brand-danger, #ef4444)",
  spento: "var(--brand-text-subtle, #64748b)",
  messaInServizio: "var(--brand-info, #0ea5e9)",
};

/** Il motivo da mostrare accanto al testo dello stato. In messa in servizio il
 *  runtime lo scrive per gli IDE di prima, che non conoscono lo stato: qui il
 *  testo tradotto basta. */
export function motivoStato(s: StatoCollegamento | undefined): string | undefined {
  return s?.stato === "in_messa_in_servizio" ? undefined : s?.errore;
}

/** Lo stato di un dispositivo dentro lo stato del suo bus: l'unità Modbus o
 *  l'id di un dispositivo MQTT (08-11-2026). */
export function statoDispositivo(s: StatoSorgente | undefined, dispositivo: number | string): StatoCollegamento | undefined {
  return s?.dispositivi?.[String(dispositivo)];
}

/** Lo stato di una sorgente contando i suoi dispositivi (08-11-2026): il bus
 *  risponde ma un dispositivo no → «risponde, con errori», col nome di chi
 *  manca nel motivo. Prima una presa staccata dentro una sorgente di trenta
 *  dispositivi lasciava il pallino verde. */
export function statoComplessivo(s: StatoSorgente | undefined): StatoCollegamento | undefined {
  if (!s || s.stato !== "ok" || s.errore) return s;
  const muti = Object.entries(s.dispositivi ?? {}).filter(([, d]) => d.stato === "non_risponde").map(([id]) => id);
  return muti.length ? { ...s, errore: muti.join(", ") } : s;
}
