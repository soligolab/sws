# L'IA sui campi, secondo giro: allarmi, animazioni, codice Python

> **Piano dalla sessione di plan del 15-12-2026**, sul portatile. Stato: **pronto**, nessun ramo aperto. Era un seme
> del 20-11-2026, nato col piano [l'IA sui campi](../archive/2026-11-20-ia-sui-campi.md) (λ e Formato, finito). Il
> maintainer l'ha messo «in considerazione per le prossime attività» il 15-12-2026. Il testo del seme è in fondo.

## Le decisioni del maintainer (15-12-2026)

| Domanda | Decisione |
|---|---|
| Gli allarmi | l'IA propone **livelli interi**: condizione, severità, messaggio, banda morta. Si vede prima → dopo per livello, e si accetta livello per livello |
| Il codice Python | un **pannello accanto all'editor**, con la differenza riga per riga. Lavora anche su una selezione |

## Le misure nel codice (15-12-2026)

- `sws-web/src/ai/field_assist.rs` ha 434 righe. `POST /api/ai/field` conosce due tipi: `tag_expression` e `format`.
  La risposta è un valore di testo per campo.
- `sws-editor/src/components/AiFieldButton.tsx` ha 232 righe: il pulsante e il pop-up prima → dopo.
- `AlarmCondition` (`sws-core/src/alarm.rs:77`) ha 8 forme: `Above`, `Below`, `BoolEquals`, `BoolTrue`,
  `BoolFalse`, `And`, `Or`, `Not`.
- L'editor del codice è `components/PythonEditor.tsx` (CodeMirror), usato anche da `editor/LogicaEditor.tsx`.
- `RegoleIaPerScopo` (`sws-core/src/project.rs:3248`) non ha la voce per i campi.

## Le scelte di default della sessione

Il maintainer le può cambiare prima che il lavoro parta.

1. **Una rotta sola, `POST /api/ai/field`**, con tre tipi nuovi: `alarm_levels`, `symbol_animation`, `code_edit`.
   La risposta smette di essere solo testo: ogni tipo ha il suo schema JSON, validato dal runtime prima di tornare
   all'IDE. Una risposta che non passa lo schema è un errore mostrato, non una proposta.
2. **L'IA non scrive mai da sola.** Ogni proposta si vede e si accetta, come oggi. Il Save resta quello della scheda.
3. **Le regole del progetto per lo scopo `fields`**: sì, una voce nuova in `RegoleIaPerScopo`. Serve a dire, per
   esempio, «i messaggi d'allarme in italiano, con il nome dell'impianto».
4. **Cosa va al modello.** Allarmi: il tag (nome, tipo, unità, campo di misura), i livelli di oggi, le severità del
   progetto. Codice: il file o la selezione, i nomi dei tag e delle funzioni; **nessun valore vivo**. Il fornitore è
   quello scelto dal cliente ([l'IA a scelta del cliente](../archive/2026-11-17-ia-a-scelta-del-cliente.md)).
5. **Il codice proposto passa dagli stessi controlli di quello scritto a mano** (avvisi della sandbox, completamento):
   il pannello li mostra sulla proposta prima dell'accettazione.
6. **Le animazioni partono da una misura** (fase A2): il seme non sa ancora quali campi sono testo libero.

## Le fasi

Ogni fase è un ramo solo e una dev.

- **A1 — gli allarmi.** Il tipo `alarm_levels` in `field_assist.rs`, con lo schema dei livelli preso da
  `sws-core`. Nell'IDE: il pulsante sulla sezione dei livelli di un allarme, la finestra prima → dopo per livello,
  «accetta» per livello e «accetta tutti». La voce `fields` in `RegoleIaPerScopo` e nella scheda dell'IA.
- **A2 — le animazioni dei simboli.** Prima la misura: i campi di «Anima…» nella scheda «Pezzo», quali sono testo
  e quali scelte. Poi il tipo `symbol_animation`, con la stessa finestra di A1. Se la misura dice che è un altro
  lavoro, la fase si ferma e si scrive la domanda per il maintainer.
- **A3 — il codice Python.** Il pannello accanto a `PythonEditor.tsx`: richiesta, proposta, differenza riga per
  riga, accetta o rifiuta, per file o per selezione. Il tipo `code_edit`. Vale per funzioni, script e la logica.
- **A4 — prove e documenti.** I test con un fornitore finto (come per λ e Formato). Il validatore non ha una
  pagina per l'IDE: le prove vanno nel suo `README.md`, come controlli «IDE». Manuale, `CHANGELOG.md`,
  `NOVITA.yaml`, voci IA-1…IA-n in `docs/COLLAUDI_IN_SOSPESO.md`.

## Cosa resta fuori

- I valori vivi dentro il codice: è il seme [valori sul codice Python](semi/2026-11-05-valori-sul-codice-python.md).
- Il secondo giro della sandbox degli script.
- Il riassunto dello stato dell'impianto per i report: è nel seme
  [report con grafici](semi/2026-11-12-report-con-grafici-e-aspetto.md).

## CasaDomotica

Niente da adeguare: nessun formato cambia. Dopo A1, una proposta possibile: rivedere con l'IA i livelli di due o tre
allarmi di casa. Solo dopo il sì del maintainer.

## Verifica

1. La definition of done a ogni fase.
2. A1: una proposta con una condizione che lo schema non conosce viene rifiutata con un messaggio.
3. A3: accettare una proposta e annullare (Ctrl+Z) riporta il codice di prima.
4. La conferma del maintainer con `/test-changes`, nell'IDE locale e nel cloud.

---

## Il seme del 20-11-2026

### Cosa c'è (20-11-2026)
- `POST /api/ai/field` (`ai/field_assist.rs`) conosce due tipi: `tag_expression` (con i vicini `unit` e `decimals`)
  e `format`. Il pulsante è `components/AiFieldButton.tsx`; lo usano `TagsTab.tsx` (riga dell'espressione λ) e il
  campo «Formato» del pannello proprietà (`EditorShell.tsx`, `formatInput`).
- Le proposte sono **testo**: un valore per campo, applicato tutto o niente.

### Cosa resta, e perché non è un campo di testo
- **Le condizioni d'allarme** non sono testo: un allarme ha dei **livelli**, ognuno con una condizione scelta da un
  elenco (`AlarmCondition` in `sws-core/src/alarm.rs`: soglie, uguaglianze, booleani, `Not`…), una severità, un
  messaggio e una banda morta. L'IA dovrebbe proporre **livelli interi** (JSON validato con lo schema
  dell'allarme), mostrati come prima → dopo per livello. È un altro tipo di risposta.
- **Le regole delle animazioni dei simboli** (scheda «Pezzo» dell'editor dei simboli, «Anima…»): da misurare quali
  campi sono testo libero e quali scelte da elenco.
- **Il codice Python** di funzioni e script: un campo grande, dove l'IA servirebbe più come «modifica questo pezzo»
  che come «scrivi il campo». Si lega al seme [valori sul codice Python](semi/2026-11-05-valori-sul-codice-python.md) e
  alla sandbox (`sandbox-degli-script-secondo-giro`).

### Le domande del seme
1. Per gli allarmi: proporre livelli interi, o solo la condizione di un livello scelto?
2. Per il codice: un pop-up come per i campi, o un pannello accanto all'editor del codice con la differenza riga per
   riga?
3. Le regole del progetto per lo scopo `fields` (`RegoleIaPerScopo` oggi non ha la voce): servono?
