// The end piece of a pipe, chosen from a list with a preview (03-12-2026, the
// maintainer at the collaudo of the dev.22: «nel menù a tendina vedere
// l'anteprima e … l'immagine della flangia selezionata»). The preview is the
// same drawing of the canvas (`svgTubo`): a short piece of the pipe with the
// end piece on its right end.

import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { TendinaFluttuante } from "@/components/TendinaFluttuante";
import { svgTubo, type StileTubo } from "@/canvas/stiliTubo";
import { CONTORNO_DISEGNO, useStileProgetto } from "@/symbols/stileProgetto";

/** A piece of pipe with `estremita` on its right end, as SVG markup. */
function miniatura(id: string, stile: StileTubo, estremita: string | undefined, stroke: string | undefined,
  prog: ReturnType<typeof useStileProgetto>): string {
  const d = 10;
  return svgTubo({
    id, punti: [{ x: 6, y: 14 }, { x: 52, y: 14 }], stile, d, stroke,
    materiali: prog?.materials ?? {},
    volume: Math.min(100, Math.max(0, prog?.volume ?? 100)) / 100,
    contorno: [prog?.outline_color ?? CONTORNO_DISEGNO, prog?.outline_width ?? 1],
    estremita: ["none", estremita], bocche: [d, d],
  });
}

export function ScegliEstremita({ id, valore, opzioni, stile, stroke, onChange, testId }: {
  /** Unique per field: the ids of the gradients of the previews. */
  id: string;
  valore: string;
  /** The values in the order of the list; `auto` and `none` included. */
  opzioni: readonly string[];
  stile: StileTubo;
  stroke?: string;
  onChange: (v: string) => void;
  testId?: string;
}) {
  const { t } = useTranslation();
  const prog = useStileProgetto();
  const [aperta, setAperta] = useState(false);
  const ancora = useRef<HTMLButtonElement>(null);
  const tendina = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!aperta) return;
    const fuori = (e: MouseEvent) => {
      const n = e.target as Node;
      if (!ancora.current?.contains(n) && !tendina.current?.contains(n)) setAperta(false);
    };
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape") setAperta(false); };
    document.addEventListener("mousedown", fuori);
    document.addEventListener("keydown", esc);
    return () => { document.removeEventListener("mousedown", fuori); document.removeEventListener("keydown", esc); };
  }, [aperta]);
  const nome = (v: string) => (v === "none" ? t("props.noneM") : t(`props.estremita.${v}`));
  const anteprima = (v: string, chiave: string) => (
    <svg viewBox="0 0 64 28" width={64} height={28} aria-hidden="true" style={{ flex: "none", display: "block" }}
      dangerouslySetInnerHTML={{ __html: miniatura(`${id}-${chiave}`, stile, v === "auto" ? undefined : v, stroke, prog) }} />
  );
  return (
    <>
      <button type="button" ref={ancora} data-testid={testId} aria-haspopup="listbox" aria-expanded={aperta}
        onClick={() => setAperta((a) => !a)}
        style={{
          display: "flex", alignItems: "center", gap: 6, width: "100%", padding: "2px 6px", cursor: "pointer",
          background: "var(--brand-bg, #0f172a)", color: "inherit", fontSize: 12, textAlign: "left",
          border: "1px solid var(--brand-surface-2, #334155)", borderRadius: 4,
        }}>
        {anteprima(valore, "scelta")}
        <span style={{ flex: 1, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{nome(valore)}</span>
        <span aria-hidden="true">▾</span>
      </button>
      {aperta && (
        <TendinaFluttuante role="listbox" ancora={ancora} rif={tendina} altezzaMax={360} larghezzaMax={260}
          stile={{
            background: "var(--brand-bg, #0f172a)", border: "1px solid var(--brand-surface-2, #334155)",
            borderRadius: 4, boxShadow: "0 6px 18px rgba(0,0,0,.4)", overflowY: "auto",
          }}>
          {opzioni.map((v) => (
            <div key={v} role="option" aria-selected={v === valore} data-testid={testId ? `${testId}-${v}` : undefined}
              onMouseDown={(e) => { e.preventDefault(); onChange(v); setAperta(false); }}
              style={{
                display: "flex", alignItems: "center", gap: 8, padding: "3px 8px", cursor: "pointer", fontSize: 12,
                background: v === valore ? "var(--brand-surface-2, #334155)" : undefined,
              }}>
              {anteprima(v, v)}
              <span>{nome(v)}</span>
            </div>
          ))}
        </TendinaFluttuante>
      )}
    </>
  );
}
