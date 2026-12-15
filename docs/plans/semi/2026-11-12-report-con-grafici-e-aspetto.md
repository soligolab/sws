# Report con grafici, riepiloghi e un aspetto configurabile

> **Seme — decisione.** Nato il 12-11-2026, mentre CasaDomotica passava a un report settimanale su consumi e stato
> del sistema. Richiesta del maintainer: «il generatore di report va migliorato per poter includere grafici, riepiloghi
> di un dato, e deve essere configurabile l'aspetto di ciascun report». **Quando questo lavoro comincerà, il primo
> passo è una sessione di plan approfondita e dedicata** per sviscerarne tutti i dettagli: qui ci sono solo l'idea e
> le misure di oggi.

> **Dal 15-12-2026**: riepiloghi, grafici e aspetto sono nel piano
> [il report a sezioni](../../archive/2026-12-15-report-a-sezioni.md), dopo la sessione di plan. Questo seme resta per il
> **designer visuale** (template editabili, trascinamento), **KPI e kanban**, i **grafici nativi di Excel** e il
> **riassunto fatto dall'IA**. Vale ancora la regola: prima di ognuno, la sua sessione di plan.

## L'idea

Oggi un report è una sequenza di tabelle. Il maintainer lo vuole come un documento:
- **grafici**: l'andamento di un tag, più tag sovrapposti, barre per giorno;
- **riepiloghi di un dato**: per esempio il consumo della settimana di un contatore, il massimo con la sua ora, il
  tempo sopra una soglia;
- **un aspetto configurabile per ciascun report**: titolo, logo, colori, quali sezioni e in che ordine.

## Le misure di oggi (12-11-2026)

- **Il modello.** `ReportDef` in `sws-runtime/crates/sws-core/src/project.rs`: `id`, `titolo`, `periodo` (turno,
  giorno, settimana, mese), `quando` (cron), `tags`, `intervallo_min`, `allarmi`, `formati` (`pdf`, `xlsx`),
  `email`, `conserva`. Niente che parli di aspetto o di sezioni.
- **Il codice.** Sta in `sws-runtime/crates/sws-web/src/report/` (`dati.rs`, `pdf.rs`, `xlsx.rs`, `mod.rs`): 1 623
  righe. Per ogni tag dà minimo, massimo e media, più l'andamento a intervalli, e in fondo gli allarmi del periodo.
- **Il PDF è scritto a mano, di proposito** (P3, 26-10-2026): PDF 1.4 con Helvetica, nessuna dipendenza nuova,
  perché il piano CRA tratta ogni crate come superficie da dichiarare. Un grafico in PDF vuol dire o disegnarlo a
  mano (linee e rettangoli PDF), o una dipendenza (da pesare col CRA), o passare da un SVG.
- **Il caso che l'ha fatto nascere.** Il `report_1` di CasaDomotica, «Casa — consumi e stato del sistema» (12-11),
  ha 32 tag:
  - per i contatori cumulativi (pompa di calore, prese, rack) il consumo della settimana va calcolato a mano come
    massimo meno minimo;
  - gli «oggi» dell'inverter richiedono di leggere il massimo di ogni giorno.

  È il primo riepilogo che manca. La colonna «consumo» per i contatori è stata proposta per la rc.16.

## Da decidere nella sessione di plan

- **Dove si descrive l'aspetto:** nel `ReportDef` o in un modello di report riusabile, sul modello delle cornici.
- **Quali grafici, e come si disegnano** nel PDF scritto a mano e nell'Excel (che i grafici li ha nativi).
- **Quali riepiloghi**, e come si dichiarano per un tag (contatore, misura istantanea, stato).
- **Se l'editor dei report diventa visuale**, con un'anteprima.
- **Le lingue del report**, e se segue la lingua dei contenuti.

## Aggiunta del 18-11-2026 — Report designer: template editabili, KPI, kanban

> Appunto preso in velocità dal maintainer in una riunione; non è un seme a parte perché il tema è questo. Vale la regola del seme: la sessione di plan viene prima.

Un **report designer**:
- **template di base editabili**;
- **KPI**, **kanban**;
- **intestazione**, **titolo**, **logo**, ecc.

- Si sovrappone al seme [report con grafici, riepiloghi e un aspetto configurabile](2026-11-12-report-con-grafici-e-aspetto.md): nella sessione di plan i due vanno guardati insieme, probabilmente come un lavoro solo. Anche il piano archiviato sui [report programmati](../../archive/2026-10-26-report-programmati.md) dice com'è fatto oggi.
- Il [riassunto IA dello stato dell'impianto](2026-11-12-report-con-grafici-e-aspetto.md) è pensato per entrare in un report.

## Aggiunta del 18-11-2026 — Un riassunto dello stato dell'impianto fatto dall'IA

> Appunto preso in velocità dal maintainer in una riunione; non è un seme a parte perché il tema è questo. Vale la regola del seme: la sessione di plan viene prima.

Usare l'**IA** per fare un **riassunto dello stato dell'impianto**, per esempio sugli **andamenti del giorno prima**, da poter **inserire nel report**.

- Dipende dal [report designer](2026-11-12-report-con-grafici-e-aspetto.md) e dallo storico; usa [l'IA a scelta del cliente](../../archive/2026-11-17-ia-a-scelta-del-cliente.md) (compreso il modello in casa, per chi non vuole mandare i dati fuori).
- Da decidere: quali dati vanno al modello, chi paga, cosa succede se il riassunto è sbagliato.

## Aggiunta del 15-12-2026 — cosa resta dopo il piano «report a sezioni»

Il piano [report a sezioni](../../archive/2026-12-15-report-a-sezioni.md) ha fatto sezioni, grafici, aspetto e
anteprima. Restano qui, oltre al designer visuale, a KPI e kanban, ai grafici nativi di Excel e al riassunto IA:

- **I messaggi degli allarmi tradotti.** In un progetto con più lingue il messaggio di un allarme è una chiave
  (`{{t1416}}`). La tabella degli allarmi del report scrive la chiave, non il testo. Visto il 15-12-2026 sul report
  del validatore. Il difetto c'era già nei report di prima. La correzione: `sws-web/src/report/dati.rs` risolve la
  chiave con le lingue del progetto, nella lingua dei contenuti.
- **Il grafico della sezione energia**: le barre per giorno dell'oggetto «Energia» dentro il report. Oggi si usa una
  sezione `chart` sui tag `energy.*`.
- **L'anteprima con i tag nuovi**: l'anteprima fatta dal pannello legge descrizione e unità dal progetto che il
  pannello ha. Un tag non ancora mandato col deploy esce senza dati.
