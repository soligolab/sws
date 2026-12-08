import { useTranslation } from "react-i18next";
import { TagInput } from "@/components/TagInput";
import { useAppStore } from "@/store";
import type { OrdineModbus, RegisterMapping } from "@/types";
import { S } from "@/config/comuni";
import { registriMappatura, type AreaModbus } from "@/config/sorgenti/modbusRegistri";
import { CampoNumero } from "@/components/CampoNumero";
import { testoValoreTag } from "@/editor/RigaTagLive";
import type { TestReadState } from "@/config/sorgenti/useTestRead";

const AREE: AreaModbus[] = ["holding", "input", "coil", "discrete"];
/** I formati sul filo (catalogo, 04-10-2026): «dal tipo» è il vuoto. */
const FORMATI = ["", "i16", "u16", "i32", "u32", "f32", "i64", "u64", "f64"];
const ORDINI: OrdineModbus[] = ["abcd", "cdab", "badc", "dcba"];

/** Ordine di parole e byte della sorgente (Fase 3, 04-10-2026). */
export function CampoOrdineModbus({ value, onChange }: { value: OrdineModbus | undefined; onChange: (o: OrdineModbus) => void }) {
  const { t } = useTranslation();
  return (
    <div>
      <label style={{ fontSize: 11, color: "var(--brand-text-subtle, #64748b)", display: "block", marginBottom: 3 }}>{t("cfg.modbusOrdine")}</label>
      <select style={S.input} value={value ?? "abcd"} onChange={(e) => onChange(e.target.value as OrdineModbus)} title={t("cfg.modbusOrdineHint")}>
        {ORDINI.map((o) => <option key={o} value={o}>{t(`cfg.modbusOrdini.${o}`)}</option>)}
      </select>
    </div>
  );
}

/** The width of the column «Variable (tag ID)»: as the longest name, so no
 *  name is cut (the maintainer, 05-12-2026: «tronca il nome dei tag contenuti,
 *  sarebbe bene fosse a larghezza dinamica»). About 7 px a character at 12 px,
 *  plus the ▾ of the field and the ＋; at least 180 px, at most 560 px. */
export function tagColumnWidth(tags: string[]): number {
  const longest = tags.reduce((n, tag) => Math.max(n, tag.length), 0);
  return Math.min(560, Math.max(180, Math.round(longest * 7.2) + 76));
}

/** The columns after the name, in px: value, area, address, format, bit, scale,
 *  read-only, registers, delete. Without a minimum the browser shrinks them
 *  until their menus show one letter (08-12-2026). */
const COLUMNS = { live: 80, area: 120, address: 80, format: 90, bit: 56, scale: 76, readOnly: 32, registers: 110, remove: 40 };

export function mappingTableMinWidth(tagWidth: number, live: boolean): number {
  const { live: value, ...rest } = COLUMNS;
  return tagWidth + (live ? value : 0) + Object.values(rest).reduce((a, b) => a + b, 0);
}

/** The ✕ stays in view when the table scrolls: removing rows is the first thing
 *  to do after «From the catalogue». */
const STICKY_RIGHT = { position: "sticky", right: 0, background: "var(--brand-surface, #1e293b)" } as const;

/** La tabella delle mappature, la stessa per Modbus TCP e RTU (prima erano due
 *  copie). Le colonne nuove della Fase 3: l'area e i registri **calcolati** dal
 *  tipo del tag — non si scrivono a mano. */
export function TabellaRegistriModbus({ registri, setRegister, removeRegister, onQuickCreate, live }: {
  registri: RegisterMapping[];
  setRegister: (idx: number, patch: Partial<RegisterMapping>) => void;
  removeRegister: (idx: number) => void;
  onQuickCreate: (idx: number, prefill: string) => void;
  /** The test read of the device (05-12-2026): a «Value» column. */
  live?: TestReadState;
}) {
  const { t } = useTranslation();
  const project = useAppStore((s) => s.project);
  const tagWidth = tagColumnWidth(registri.map((r) => r.tag));
  return (
    <>
      <div style={{ marginBottom: 6, display: "flex", alignItems: "center", gap: 10 }}>
        <span style={{ fontSize: 12, color: "var(--brand-text-subtle, #64748b)", fontWeight: 600, letterSpacing: 0.5 }}>
          {t("cfg.modbusMappature")}
        </span>
        {live && registri.length > 0 && (
          <button data-testid="modbus-live-toggle" style={{ ...S.btn("ghost"), padding: "2px 8px", fontSize: 11 }}
            title={t("cfg.modbusLiveHint")} onClick={() => live.setRunning(!live.running)}>
            {live.running ? t("cfg.modbusLiveStop") : t("cfg.modbusLiveStart")}
          </button>
        )}
        {live?.running && live.error && (
          <span data-testid="modbus-live-error" style={{ fontSize: 11, color: "var(--brand-danger-soft, #fca5a5)" }}>
            {t("cfg.modbusLiveNotRead", { reason: live.error })}
          </span>
        )}
      </div>
      {/* The names keep their width: a narrow window scrolls the table. */}
      <div style={{ overflowX: "auto" }}>
      <table style={{ ...S.table, marginBottom: 8, minWidth: mappingTableMinWidth(tagWidth, !!live) }}>
        <thead>
          <tr>
            <th data-testid="modbus-col-tag" style={{ ...S.th, width: tagWidth }}>{t("cfg.variableTagId")}</th>
            {live && <th style={{ ...S.th, width: COLUMNS.live }} title={t("cfg.modbusLiveHint")}>{t("cfg.modbusLiveValue")}</th>}
            <th style={{ ...S.th, width: COLUMNS.area }}>{t("cfg.modbusArea")}</th>
            <th style={{ ...S.th, width: COLUMNS.address }}>{t("cfg.registerAddr")}</th>
            <th style={{ ...S.th, width: COLUMNS.format }} title={t("cfg.modbusFormatoHint")}>{t("cfg.modbusFormato")}</th>
            <th style={{ ...S.th, width: COLUMNS.bit }} title={t("cfg.modbusBitHint")}>{t("cfg.modbusBitCol")}</th>
            <th style={{ ...S.th, width: COLUMNS.scale }}>{t("cfg.scale")}</th>
            <th style={{ ...S.th, width: COLUMNS.readOnly }} title={t("cfg.modbusSolaLetturaHint")}>{t("cfg.modbusSolaLettura")}</th>
            <th style={{ ...S.th, minWidth: COLUMNS.registers }}>{t("cfg.modbusRegistri")}</th>
            <th style={{ ...S.th, width: COLUMNS.remove, ...STICKY_RIGHT }} />
          </tr>
        </thead>
        <tbody>
          {registri.length === 0 && (
            <tr>
              <td colSpan={live ? 10 : 9} style={{ ...S.td, color: "var(--brand-text-subtle, #94a3b8)", textAlign: "center", padding: 12 }}>
                {t("cfgUi.noRegistersAddAMapping")}
              </td>
            </tr>
          )}
          {registri.map((r, i) => {
            const reg = registriMappatura(r.tag, r.area, project, r);
            const scalaAttiva = reg.storico || !!r.formato;
            const aBit = r.area === "coil" || r.area === "discrete";
            return (
              <tr key={i} style={{ background: i % 2 === 0 ? "transparent" : "var(--brand-bg, #0f172a)33" }}>
                <td style={S.td}>
                  {/* A `width` on the header is only a wish: the table shrank
                      the column and cut every name (08-12-2026). */}
                  <div style={{ display: "flex", gap: 4, minWidth: tagWidth }}>
                    {/* `flex: 1`: without it the field kept its own width
                        (about 170 px) and cut the names (05-12-2026). */}
                    <div style={{ flex: 1, minWidth: 0 }} title={r.tag}>
                      <TagInput style={S.inputSm} placeholder="pump1.speed" value={r.tag} onChange={(v) => setRegister(i, { tag: v })} />
                    </div>
                    <button style={{ ...S.btn("ghost"), padding: "4px 7px", fontSize: 14, lineHeight: 1 }} title={t("cfg.createTag")}
                      onClick={() => onQuickCreate(i, r.tag)}>＋</button>
                  </div>
                </td>
                {live && <LiveCell result={live.running ? live.results?.[i] : undefined} />}
                <td style={S.td}>
                  <select style={S.inputSm} value={r.area ?? "holding"}
                    onChange={(e) => setRegister(i, { area: e.target.value === "holding" ? undefined : e.target.value as AreaModbus })}>
                    {AREE.map((a) => <option key={a} value={a}>{t(`cfg.modbusAree.${a}`)}</option>)}
                  </select>
                </td>
                <td style={S.td}>
                  <CampoNumero style={S.inputSm} min={0} value={r.address}
                    onTesto={(e) => setRegister(i, { address: Number(e) })} />
                </td>
                <td style={S.td}>
                  <select style={S.inputSm} value={r.formato ?? ""} disabled={aBit || r.bit !== undefined}
                    onChange={(e) => setRegister(i, { formato: e.target.value || undefined })}>
                    {FORMATI.map((f) => <option key={f} value={f}>{f || t("cfg.modbusDalTipo")}</option>)}
                  </select>
                </td>
                <td style={S.td}>
                  <CampoNumero style={S.inputSm} min={0} max={15} value={r.bit ?? ""} disabled={aBit}
                    onTesto={(e) => setRegister(i, { bit: e === "" ? undefined : Math.max(0, Math.min(15, Number(e))) })} />
                </td>
                <td style={S.td}>
                  <CampoNumero style={S.inputSm} step="0.001" value={r.scale}
                    onTesto={(e) => setRegister(i, { scale: Number(e) })}
                    disabled={!scalaAttiva} title={scalaAttiva ? undefined : t("cfg.modbusScalaSoloStorici")} />
                </td>
                <td style={{ ...S.td, textAlign: "center" }}>
                  <input type="checkbox" checked={!!r.sola_lettura} title={t("cfg.modbusSolaLetturaHint")}
                    onChange={(e) => setRegister(i, { sola_lettura: e.target.checked || undefined })} />
                </td>
                <td style={{ ...S.td, color: "var(--brand-text-subtle, #64748b)", fontSize: 11 }}
                  title={reg.storico ? t("cfg.modbusStoricoHint") : undefined}>
                  {t(aBit ? "cfg.modbusBit" : "cfg.modbusRegistriN", { n: reg.n, tipo: reg.dettaglio })}
                  {reg.storico && " " + t("cfg.modbusComePrima")}
                </td>
                <td style={{ ...S.td, textAlign: "right", ...STICKY_RIGHT }}>
                  <button style={S.btn("danger")} onClick={() => removeRegister(i)}>✕</button>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      </div>
    </>
  );
}

/** The value of a row from the test read: green when read, red with the
 *  reason when not, a dash before the first answer. */
function LiveCell({ result }: { result: { value?: unknown; error?: string } | undefined }) {
  const read = result && result.value !== undefined;
  return (
    <td data-testid="modbus-live-value" style={{ ...S.td, fontFamily: "monospace", fontSize: 12, whiteSpace: "nowrap",
      color: read ? "var(--sws-success-text, #34d399)" : result?.error ? "var(--brand-danger-soft, #fca5a5)" : "var(--brand-text-subtle, #64748b)" }}
      title={result?.error}>
      {read ? testoValoreTag(result!.value) : result?.error ? "✕" : "—"}
    </td>
  );
}
