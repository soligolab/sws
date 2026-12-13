# Le unità di misura da un menu a tendina, con «custom» (seme, 12-12-2026)

> **Diventato il piano [quattro semi in una sessione](../plans/2026-12-13-quattro-semi-in-una-sessione.md)** il 13-12-2026,
> dopo la sessione di plan col maintainer (sessione B). Le decisioni stanno nel piano; questo file resta come referto.

Richiesta del maintainer, 12-12-2026, durante la fase B1 del piano trend e barre: «dove ci sono campi per impostare le
unità di misura prevedere un oggetto menù a tendina con le unità del sistema internazionale e poi un "custom"».

**Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita e dedicata, per definire ogni
dettaglio.** Questo file è materiale di partenza, non un piano d'esecuzione.

## L'idea

Ogni campo che chiede un'unità di misura diventa un solo componente: un menu a tendina con le unità del sistema
internazionale (SI), e in fondo la voce «custom», che apre un campo di testo libero. Il valore salvato resta una
stringa (`unit: "kW"`), quindi i progetti di oggi non cambiano.

## Cosa c'è oggi (misurato il 12-12-2026)

Tutti i campi sono testo libero. Sono 13 posti in 7 file:

| Dove | File |
|---|---|
| sette pannelli proprietà di oggetti (gauge, testo, barre, trend e altri), campo `unit` | `sws-editor/src/editor/EditorShell.tsx:4211, 4314, 4433, 4571, 5198, 5278, 5325` |
| l'unità di una traccia del trend | `EditorShell.tsx:6809` |
| l'unità del tag (scheda Tags) | `sws-editor/src/tag/TagMetaPanel.tsx:104` |
| l'unità di un tag calcolato | `sws-editor/src/tag/TagExpressionPanel.tsx:49` |
| l'unità di un membro di un tipo strutturato | `sws-editor/src/config/schede/TipiTab.tsx:330` |
| l'unità di un ingresso di un simbolo | `sws-editor/src/symbols/editor/SymbolSheetCard.tsx:125` |
| la creazione rapida di un tag | `sws-editor/src/components/QuickCreateTagModal.tsx:87` (segnaposto «°C, bar, %») |

L'unità del tag è anche un dato del runtime: le misure del trend (fase T3) riconoscono i prefissi SI su 16 unità di
base (`PREFIXED_BASES` in `sws-runtime/crates/sws-core/src/trend_measures.rs:157`) e scelgono l'unità dell'integrale
(W → Wh, «/h» → la quantità). Un elenco chiuso di unità renderebbe quel riconoscimento più sicuro.

## Le domande per la sessione di plan

- **L'elenco**: solo le unità SI e le derivate (W, Pa, m³/h…), o anche quelle d'uso comune in un impianto (bar, °C,
  %, kWh, l/min, rpm)? Con i prefissi già pronti (kW, MW) o un prefisso scelto a parte?
- **I gruppi**: un menu piatto o diviso per grandezza (potenza, pressione, temperatura, portata…)? Una ricerca nel
  menu?
- **«custom»**: un testo libero come oggi. Un'unità di un progetto vecchio che non è nell'elenco si apre come «custom»
  col suo testo.
- **Una sola sorgente**: l'elenco in un file condiviso fra IDE e runtime (come i fixture di `tests/fixtures/`), così le
  misure del trend e la tendina non divergono.
- **La lingua**: le unità non si traducono, ma i nomi delle grandezze dei gruppi sì (it/en).
- **Il campo legato a un tag**: dove il campo `unit` dell'oggetto vuoto prende l'unità del tag, la tendina deve dirlo
  (per esempio «dal tag: kW»).
