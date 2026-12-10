import { useTranslation } from "react-i18next";
import { useAppStore } from "@/store";
import { usePannelloCollegato } from "@/pannelloCollegato";

/** Il nome del pannello collegato, in barra accanto a «Deploy» (28-10-2026).
 *
 *  Fino a oggi lo stato del collegamento si leggeva in due posti dove si va
 *  *apposta*: `RuntimeCtrl` e Configurazione → Istanza → Device → Connessione.
 *  In barra c'era il pallino verde, che dice «collegato» e non dice **a chi**.
 *  Il 28-10-2026 è costato un'ora: l'IDE era collegato al pannello di casa e il
 *  maintainer cercava il broker dell'ufficio.
 *
 *  Due scelte, prese qui:
 *  - **Si vede solo il pannello collegato**, non quelli abbinati. Quelli sono
 *    un elenco e vivono nella scheda Connessione; qui serve l'unico nome che
 *    cambia il risultato di quello che si sta per fare.
 *  - **È cliccabile** e porta a quella scheda. Non sta *dentro* il pulsante
 *    Deploy perché quel clic scollega, e un bottone dentro un bottone non è
 *    HTML valido: è una pastiglia sua, prima.
 *
 *  **Diventa rossa quando la sessione col pannello non vale più** (stesso
 *  giorno, seconda parte). Il collegamento c'è, il nome è giusto, e niente
 *  funziona: fino a oggi quel caso si leggeva solo nella scheda Connessione,
 *  mentre in barra il pallino restava verde. Il lato server prova a rientrare
 *  da solo (`remote_relay.rs`); questa pastiglia è ciò che resta da dire
 *  quando non ci riesce. */
export function DispositivoCollegato() {
  const { t } = useTranslation();
  const navigateToConfig = useAppStore((s) => s.navigateToConfig);
  const autenticato = useAppStore((s) => s.remoteAutenticato);
  const nome = usePannelloCollegato();
  if (!nome) return null;
  return (
    <button
      data-testid="dispositivo-collegato"
      data-autenticato={autenticato ? "1" : "0"}
      onClick={() => navigateToConfig("runtime")}
      title={autenticato
        ? t("header.dispositivoCollegatoTitle", { dispositivo: nome })
        : t("header.dispositivoScadutoTitle", { dispositivo: nome })}
      style={{
        display: "inline-flex", alignItems: "center", gap: 6, background: "transparent", border: "none",
        padding: 0, cursor: "pointer", fontSize: 12,
        color: autenticato ? "var(--brand-text-2, #cbd5e1)" : "var(--brand-danger-soft, #fca5a5)",
        maxWidth: 240, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap",
      }}
    ><span aria-hidden style={{
        width: 8, height: 8, borderRadius: "50%", flexShrink: 0,
        background: autenticato ? "var(--brand-success, #16a34a)" : "var(--brand-danger, #ef4444)",
      }} />{nome}</button>
  );
}
