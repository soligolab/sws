# Il report a sezioni: riepiloghi, grafici e aspetto

> **Piano dalla sessione di plan del 15-12-2026**, sul portatile. Stato: **in corso** — **FATTO** il 15-12-2026, fasi R1-R5. Resta il collaudo del maintainer: voci RS-1…RS-11 in `docs/COLLAUDI_IN_SOSPESO.md`.
> Nasce dal seme [report con grafici, riepiloghi e un aspetto configurabile](../plans/semi/2026-11-12-report-con-grafici-e-aspetto.md),
> che il maintainer ha messo «in considerazione per le prossime attività» il 15-12-2026. Il seme resta vivo per le
> parti che questo piano non prende: il designer visuale, il kanban, il riassunto fatto dall'IA.

## L'idea

Oggi un report è una sequenza fissa di tre tabelle: riepilogo, andamento, allarmi. Con questo piano un report diventa
un **elenco ordinato di sezioni**, più un **aspetto**. Il maintainer sceglie le sezioni e il loro ordine nel modulo
dell'IDE, e vede un'anteprima PDF.

## Le decisioni del maintainer (15-12-2026)

| Domanda | Decisione |
|---|---|
| Il perimetro | sezioni dichiarate e aspetto, configurate nel modulo dell'IDE con un'anteprima PDF. Il designer visuale e il kanban restano nel seme |
| I grafici nel PDF | vettoriali, scritti a mano con gli operatori PDF. Nessun crate nuovo |
| I grafici nell'Excel | no: l'Excel porta solo i dati, un foglio per sezione |
| Il riassunto dell'IA | fuori dal piano. Il piano prevede solo il posto: la sezione «testo» |

## Le misure nel codice (15-12-2026)

- `ReportDef` (`sws-core/src/project.rs:2904`) ha 10 campi: `id`, `titolo`, `periodo`, `quando`, `tags`,
  `intervallo_min`, `allarmi`, `formati`, `email`, `conserva`. È lo stesso del 12-11-2026.
- `sws-web/src/report/` ha 1.603 righe: `dati.rs` 368, `mod.rs` 584, `pdf.rs` 390, `xlsx.rs` 261.
- `dati::componi` produce `DatiReport { tabelle: Vec<Tabella> }`. I due scrittori impaginano solo tabelle.
- `pdf.rs` sa scrivere testo (Helvetica, WinAnsi) e rettangoli grigi. Non ha linee, colori, immagini.
- `sws-web` ha già i crate `png` e `image`: un logo PNG o JPEG si legge senza dipendenze nuove.
- Le parole del report sono in `dati::parole(lingua)`, in italiano e in inglese, nel codice.
- La scheda dell'IDE è `sws-editor/src/config/schede/ReportsTab.tsx`, 228 righe.
- L'energia ha già i totali per periodo: `energy::api::summary_of` e `breakdown` (`sws-web/src/energy/api.rs`).

## Il modello

Due campi nuovi in `ReportDef`, con i nomi in inglese (regola del 13-11-2026). I campi esistenti non si rinominano
in questo piano.

```yaml
reports:
- id: report_1
  titolo: Casa — consumi e stato del sistema
  periodo: settimana
  look:                       # optional
    logo: assets/logo.png     # a file of the project
    accent_color: '#2563eb'
    subtitle: Via Roma 1
    orientation: portrait     # portrait | landscape
  sections:                   # optional; absent = the report of today
  - type: summary
    title: Consumi
    rows:
    - { tag: casa.pdc.kwh, measure: consumption }
    - { tag: casa.fv.potenza, measure: max_with_time }
    - { tag: casa.sala.temp, measure: time_above, threshold: 24 }
  - type: chart
    title: Potenze
    kind: line                # line | bars
    tags: [casa.fv.potenza, casa.rete.potenza]
    interval_min: 60
  - type: statistics          # min, max, mean, samples: the first table of today
    tags: [casa.sala.temp]
  - type: table               # the trend table of today
    tags: [casa.sala.temp]
  - type: energy              # the totals and the breakdown of the energy section
  - type: alarms
  - type: text
    text: Note del manutentore
```

- **Compatibilità.** Un report senza `sections` si comporta come oggi: riepilogo di `tags`, andamento, allarmi se
  `allarmi` è vero. Nessun progetto cambia. `tags`, `intervallo_min` e `allarmi` restano, e valgono solo senza
  `sections`.
- **Le misure di una riga di riepilogo** (`measure`): `min`, `max`, `mean`, `last`, `consumption` (ultimo meno
  primo, per un contatore cumulativo), `max_with_time`, `min_with_time`, `time_above` e `time_below` (con
  `threshold`), `time_on` (per un booleano), `daily_max` (una riga per giorno: gli «oggi» dell'inverter).
- **Il validatore del progetto** controlla: tipo di sezione conosciuto, tag esistenti, `threshold` presente dove
  serve, `logo` esistente.

## Le scelte di default della sessione

Il maintainer le può cambiare prima che il lavoro parta.

1. **L'aspetto sta nel `ReportDef`**, non in un modello riusabile. Un modello di report riusabile è il designer del
   seme. Il pulsante «Duplica» della scheda copre il caso «un altro report uguale».
2. **La finestra resta quella di oggi**: finisce quando il report parte. I periodi di calendario (il mese da 1 a 31)
   sono un punto della fase 3 del [piano energia](../plans/2026-11-01-gestione-energia.md): questo piano non li prende. La
   sezione `energy` usa la stessa finestra del report.
3. **La lingua** resta quella dei contenuti del progetto, come oggi. I testi nuovi entrano in `dati::parole`.
4. **I colori dei grafici** sono gli otto di `energy_view_model::PART_COLORS`. `accent_color` colora il titolo e le
   righe di testata.
5. **Un grafico ha al più 8 tracce.** Con più tag la sezione si divide in più grafici.
6. **Il logo** è PNG o JPEG, incorporato nel PDF come immagine (`/DCTDecode` per il JPEG, pixel grezzi con
   `/FlateDecode` per il PNG). È l'unica immagine a pixel del report.
7. **L'anteprima** è il PDF vero dell'ultimo periodo, fatto dal runtime: `POST /api/reports/preview` con il
   `ReportDef` non salvato. L'IDE lo mostra in un riquadro. Nell'IDE del cloud passa dal pannello collegato.

## Le fasi

Ogni fase è un ramo solo e una dev.

- **R1 — il modello e i riepiloghi.** `ReportSection` e `ReportLook` in `sws-core`. `dati.rs` passa da «tre
  tabelle» a «una lista di blocchi» (`Blocco::Tabella`, `Blocco::Grafico`, `Blocco::Testo`). Le misure del
  riepilogo, pure, con i test. Senza `sections` il PDF e l'Excel di oggi restano uguali byte per byte (test di
  confronto).
- **R2 — il PDF disegna.** `pdf.rs`: linee, colori, testo ruotato per l'asse, il logo. Il grafico a linee e quello
  a barre, con assi, griglia e legenda. Il disegno è una funzione pura sopra i dati del blocco. Test: il PDF si
  rilegge dalla sua xref, e un'istantanea di prova in `sws/tmp/report/`.
- **R3 — l'Excel e l'energia.** Un foglio per sezione, con i dati del grafico come tabella. La sezione `energy`
  legge i totali e la ripartizione del periodo.
- **R4 — l'IDE.** `ReportsTab.tsx`: l'elenco delle sezioni con aggiungi, togli e riordina; il modulo di ogni tipo;
  l'aspetto; l'anteprima PDF. Vale la regola «il Save sta in alto a destra». I testi in `i18n/*.json`.
- **R5 — prove e documenti.** Una pagina del validatore non basta (un report non è una pagina): il validatore
  prende un report `v_report_sections` con tutte le sezioni, e la sezione nel suo `README.md`. Manuale,
  `CHANGELOG.md`, `NOVITA.yaml`, voci RS-1…RS-n in `docs/COLLAUDI_IN_SOSPESO.md`.

## CasaDomotica, da proporre

Niente da adeguare: `report_1` non ha `sections` e resta uguale. Dopo R4, la proposta al maintainer: rifare
`report_1` con il consumo della settimana dei tre contatori (`consumption`), i massimi giornalieri dell'inverter
(`daily_max`) e un grafico delle potenze. Si fa solo dopo il suo sì, con la copia di sicurezza.

## Cosa resta nel seme

- Il report designer visuale, con i template editabili e il trascinamento.
- KPI e kanban.
- Il riassunto dello stato dell'impianto fatto dall'IA (entra come sezione `text` generata).
- I grafici nativi di Excel.

## Verifica

1. La definition of done a ogni fase.
2. R1: il report senza `sections` è uguale a prima, byte per byte.
3. R2: il PDF si apre in tre lettori (Chrome, Evince, Acrobat) e si stampa nitido.
4. R4: l'anteprima dell'IDE è lo stesso file che il report salva.
5. La conferma del maintainer: voci RS in `docs/COLLAUDI_IN_SOSPESO.md`, con `/test-changes`.

## Come è andata — R1 (15-12-2026)

- **Il modello** è in `sws-core/src/project.rs`: `ReportLook`, `ReportSection` (sette tipi), `ReportSummaryRow`,
  `ReportMeasure` (undici misure), con `ReportDef::effective_sections` e `all_tags`. Il gemello TypeScript è in
  `sws-editor/src/types/index.ts`. La scheda dell'IDE di oggi conserva `sections` e `look` quando salva (copia
  l'oggetto intero).
- **Un tipo in più del piano: `statistics`.** È la prima tabella del report di oggi (min, max, media, campioni).
  Serve a dire il report vecchio con le sezioni nuove.
- **Il compositore** `report/dati.rs` produce blocchi (`Blocco::Tabella`, `Grafico`, `Testo`). In R1 gli scrittori
  mostrano ogni blocco come tabella: un grafico è la tabella dei suoi dati, un testo una riga per ogni riga.
- **Byte per byte.** Il campione di 12 tag senza `sections` è uguale a quello di `main`, PDF e XLSX
  (`cmp` su `tmp/report/prima/` e `tmp/report/dopo/`).
- **Il consumo di un contatore** prende come inizio l'ultimo valore prima della finestra, per quanto vecchio. Le altre
  misure seguono le regole dello storico: un valore vale fino al campione dopo, per 11 minuti al più
  (`sws_historian::VALIDITA_MS`). Dove lo storico ha un buco, il tempo non conta.
- **La sezione `energy`** si legge e si valida, ma non scrive niente fino a R3.
- **Il validatore** controlla: tag delle sezioni, soglia dove serve, sezione senza tag o senza righe, sezione
  `energy` senza energia nel progetto, orientamento e colore dell'aspetto. Il controllo sul file del logo arriva con R2,
  che il logo lo usa.
- **Da sistemare in R2**: il blocco di testo ha una riga di testata vuota (si vede in
  `tmp/report/dopo/campione-sezioni.pdf`).

## Come è andata — R2 (15-12-2026)

- **Il grafico** è un modulo puro, `report/chart.rs`: dalla tabella dei dati a operazioni (linea, rettangolo, testo).
  `pdf.rs` le traduce in operatori PDF. Scala con passi tondi, griglia, etichette degli intervalli diradate, legenda
  su più righe. Un intervallo senza valore interrompe la linea. Le barre partono da zero. 6 test.
- **I colori delle tracce non sono quelli di `energy_view`** (scelta di default 4 del piano): quelli sono per lo
  sfondo scuro, e il giallo su carta bianca non si legge. Sono otto colori più scuri, in `chart::SERIES_COLORS`.
- **Più di 8 tag**: il blocco si divide in più grafici (`chart::split`).
- **Il testo** va a capo sulla larghezza della pagina; la riga grigia vuota di R1 non c'è più.
- **L'aspetto**: titolo e testate delle tabelle nel colore d'accento (la testata è il colore schiarito all'80 %),
  sottotitolo, A4 verticale con `orientation: portrait`.
- **Il logo**: PNG o JPEG dentro il progetto. Si riduce a 640×176 pixel al più, le parti trasparenti vanno su
  bianco, ed entra nel PDF come pixel compressi (`/FlateDecode`). Sta in alto a destra della prima pagina, in
  160×44 punti al più. Il JPEG non entra con `/DCTDecode` come diceva il piano: una strada sola per i due formati.
- **`flate2` è una dipendenza diretta nuova di `sws-web`, non un crate nuovo**: lo portavano già `png` e `zip`
  (`cargo tree -i flate2`).
- **Un logo che manca o non è un'immagine** lascia il report senza logo, con un avviso nel log. Un percorso
  assoluto o con `..` è rifiutato. Il validatore del progetto non controlla il file: non conosce la cartella.
- **Byte per byte**: il campione senza `sections` è ancora uguale a quello di `main` di prima di R1.
- **Non fatto**: la prova in tre lettori (Chrome, Evince, Acrobat) e in stampa. I PDF sono stati aperti solo con
  poppler (`pdftoppm`). Resta al collaudo. Gli esempi sono `tmp/report/dopo/campione-sezioni.pdf` e
  `campione-sezioni-verticale.pdf`.

## Come è andata — R3 (15-12-2026)

- **La sezione `energy`** scrive due tabelle: i totali del periodo per ruolo (Consumo, Prelievo, Immissione,
  Produzione, Autoconsumo in kWh, Autosufficienza in %; solo i ruoli che il progetto ha) e la ripartizione della
  casa per utilizzatore, dal più grande, col «non attribuito» in fondo. Usa le stesse strutture dell'oggetto
  «Energia» (`sws_core::energy_view_model::Summary`, `Breakdown`, `breakdown_rows`).
- **I dati** vengono da `energy::api::period_totals`, che riusa `summary_of` e la nuova `breakdown_of` (prima il
  calcolo stava dentro il gestore della rotta). La finestra è quella del report.
- **Senza motore dell'energia** (progetto senza sezione `energy`, o istanza IDE) la tabella dice «Nessun dato di
  energia». Il validatore del progetto avvisa già da R1.
- **L'Excel** aveva già un foglio per tabella: da R1 ogni blocco è una tabella, quindi un foglio. R3 aggiunge solo
  la prova: un testo dà le sue righe, un grafico i suoi dati come numeri, i nomi dei fogli doppi diventano unici.
- **Non fatto**: l'energia non ha un suo grafico nel report (le barre per giorno dell'oggetto «Energia»). Chi lo
  vuole oggi mette una sezione `chart` sui tag `energy.*`. Se serve, è un punto per R4 o per il seme.
- **La prova vera**: un runtime di prova col validatore e un report con tutte le sezioni, generato dalla rotta
  `POST /api/reports/:id/genera`. I file sono in `tmp/report/prova/`.
- **Tre difetti trovati dalla prova vera, corretti in R3**:
  1. Un tag senza `history: true` dava una riga vuota e nessun avviso. Ora il validatore del progetto avvisa, una
     volta per tag: `project.reports[<id>].history[<tag>]`, «il tag … non ha lo storico». È un avviso, non un errore.
  2. Una misura di tempo senza valore mostrava l'unità del tag. Ora mostra «h».
  3. Le etichette dell'asse dei grafici portavano la data intera e la prima usciva a sinistra. Ora, se tutti gli
     intervalli sono nello stesso giorno, l'etichetta è solo l'ora, e nessuna etichetta esce dal riquadro.
- **Compatibilità con CasaDomotica**: il controllo nuovo vale anche per i report vecchi (campo `tags`). Un report
  della casa che legge un tag senza storico riceve l'avviso. La sessione lo dice al maintainer; non tocca il progetto.

## Come è andata — R4 (15-12-2026)

- **Il form** (`ReportsTab.tsx`, `ReportSectionsEditor.tsx`, regole pure in `reportSections.ts`): una scheda per
  sezione, con titolo, ▲ ▼ e ×; sotto, i campi del suo tipo. Il riepilogo ha una riga per misura (tag, misura, soglia
  solo dove serve, descrizione). Il grafico ha tipo, passo e tag; oltre 8 tag il form dice quanti grafici escono.
- **Un report senza sezioni resta com'è**: tag, passo e allarmi. Il pulsante «Passa alle sezioni» li porta nelle tre
  sezioni di oggi (statistiche, tabella, allarmi) e li toglie dal report: un posto solo per ogni dato. Se si tolgono
  tutte le sezioni, torna il form semplice.
- **L'aspetto**: logo scelto fra le immagini PNG e JPEG del progetto, colore d'accento, sottotitolo, pagina
  orizzontale o verticale. Un aspetto senza campi non si salva.
- **L'anteprima**: `POST /api/reports/preview` riceve il `ReportDef` del form, salvato o no, e risponde col PDF. Non
  scrive file e non manda email. `genera` e l'anteprima partono dalla stessa funzione `prepara`. Con un pannello
  collegato passa da `POST /api/remote/reports/preview`. Il form mostra il PDF in un riquadro, con «Apri in una
  scheda».
- **La CSP** ha `frame-src 'self' blob:`: senza, il browser non apre il PDF nel riquadro.
- **La verifica 4** («l'anteprima è lo stesso file che il report salva»): provata su un runtime vero. Anteprima e
  «Genera ora» a 30 secondi di distanza danno due PDF della stessa misura (14.521 byte) con 33 byte diversi: la
  finestra finisce «adesso», quindi i numeri dell'ultimo intervallo cambiano. Il codice è lo stesso.
- **Limite noto**: l'anteprima fatta dal pannello legge descrizione, unità e decimali dei tag dal progetto che il
  pannello ha. Un tag creato nell'IDE e non ancora mandato col deploy esce senza dati.
- **Le istantanee** sono in `tmp/report/ide/`. Il browser senza schermo carica il PDF nel riquadro ma non ne disegna
  le pagine nell'istantanea: la pagina vera si guarda al collaudo.
- **Per R5**: il testo d'aiuto della scheda (`reportTab.intro`) parla ancora solo di tabelle; `NOVITA.yaml`; il
  manuale; il report `v_report_sections` nel validatore; le voci RS.

## Come è andata — R5 (15-12-2026)

- **Il validatore** ha il report `v_report_sections`, con una sezione di ogni tipo sui tag con lo storico
  (`p14.*`, `p15.level`, `p16.*`), e la sezione «Reports ▸ Report with sections» nel suo `README.md`, 10 controlli.
- **Il manuale** (`docs/manual/04_editor_guide.md`, «Le sezioni del report»), `NOVITA.yaml` (3 voci, it e en), il
  testo d'aiuto della scheda, le voci RS-1…RS-11 in `docs/COLLAUDI_IN_SOSPESO.md`.
- **La prova**: il report del validatore generato su un runtime vero, 3 pagine. Il validatore del progetto non dà
  avvisi sul report.
- **Trovato e non corretto** (c'era già): nella tabella degli allarmi un messaggio tradotto esce come chiave
  (`{{t1416}}`). Il punto è nel seme [report con grafici](../plans/semi/2026-11-12-report-con-grafici-e-aspetto.md).
- **Lasciato al seme**: il grafico proprio della sezione energia, il designer visuale, KPI e kanban, i grafici nativi
  di Excel, il riassunto dell'IA.
- **CasaDomotica**: nessuna modifica. La proposta per `report_1` resta da fare al maintainer.
