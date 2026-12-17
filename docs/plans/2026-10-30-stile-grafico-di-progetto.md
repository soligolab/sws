# Uno stile grafico di progetto per tutti gli oggetti — piano

> **Stato: in corso** — S0 approvata il 17-12-2026, S1 scritta il 17-12-2026 sul ramo `feat/object-style`
> (sessione di plan del 16-12-2026). Fase 4 del piano
> [aspetto grafico unificato](../archive/2026-12-06-aspetto-grafico-unificato.md). La prima fase (S0) è una tavola da approvare:
> nessun codice di prodotto prima del sì del maintainer sulla tavola.

## Le decisioni del maintainer (16-12-2026)

| Domanda | Decisione |
|---|---|
| Fin dove arriva lo stile | **Uno stile con nome per tutti i 40 tipi di oggetto**, non solo un default per gauge, slider e pipe |
| Dove si modifica | La scheda Configurazione → Progetto → «Stile», con **due sezioni**: «Simboli» (com'è oggi) e «Oggetti». Un Save solo. `symbol_style` resta com'è nel file |

## Le misure nel codice (16-12-2026)

- **I tipi sono 40**: 39 nella tavolozza più `faceplate` (`sws-editor/src/types/index.ts:11-65`,
  `sws-lvgl-viewer/src/lvgl_render.rs:70-112`).
- **Solo 3 tipi hanno uno stile con nome**: `gauge_style` (classic, arc, ring, instrument, isa), `slider_style`
  (classico, pillola, piastra, isa), `pipe_style` (11 valori). L'unico valore comune è `isa`, e il pipe non lo ha.
- **34 tipi non hanno nessuno stile.** Il loro aspetto viene da campi sparsi (colori, raggi, font), con i default di
  `tests/fixtures/colori-predefiniti.json` (33 tipi) e `tests/fixtures/predefiniti-campi.json`.
- **I default fissi sono scritti negli oggetti.** `riempiPredefiniti` (`sws-editor/src/predefinitiCampi.ts:139`) li
  scrive alla creazione e a ogni apertura della pagina (`store/normalizzaOggetti.ts:22-25`). Restano assenti solo le
  regole `auto`, `vuoto` e `da_progetto`. Uno stile di progetto non raggiunge un valore già scritto.
- **Il precedente è `project.symbol_style`** (`sws-core/src/project.rs:3301`, `stile_simboli.rs`,
  `symbols/stileProgetto.ts`): precedenza oggetto → progetto → disegno. I tre colori di stato sono `da_progetto`: non
  si scrivono mai, e `togliColoriDiProgetto` (`coloriPredefiniti.ts:141`) toglie all'apertura i valori uguali alla
  tabella. Il pannello LVGL legge `symbol_style` con una sua `GET /api/project` (`simbolo_lib.rs:65-93`).
- **Il server compone già le pagine per i viewer**: `get_synoptic` (`sws-web/src/router.rs:9316`) applica
  `applica_predefiniti_tag` prima di dare la pagina al viewer web e al pannello LVGL.
- **Il tono della pagina**: i default del gauge seguono la pagina scura o chiara; i colori `auto` anche. I colori
  dello slider `isa` sono fissi (`COLORI_ISA`, `canvas/slider/geometria.ts:39`).
- **I preset del gauge** (`canvas/gauge/gaugePresets.ts`) e i segnaposto grigi del pannello proprietà presumono
  «assente = stile dell'oggetto o classic». Con lo stile di progetto devono conoscerlo.
- **Quattro valori esistono solo sul web**: `led_shape` square e triangle, `pie_mode: pie`, `alarm_viewer_mode:
  table`, `fill_gradient: radial`. Uno stile di progetto non li può scegliere.
- **Chi si appoggia a «assente» oggi**: nel validatore 28 gauge, 21 pipe, 11 led, 1 slider; nei gemelli
  `demo-items-*` 1 gauge, 2 slider, 4 pipe, 4 led. Sono il banco di regressione per «senza stile = come oggi».

## Le scelte di default della sessione

1. **La chiave è `project.object_style`**, facoltativa: `{ name: <stile> }`. Assente = l'aspetto di oggi, per ogni
   progetto esistente. Nessuna chiave esistente cambia.
2. **Uno stile è una tabella**, in una fixture comune `tests/fixtures/object-styles.json`: per ogni stile e per ogni
   tipo, campo → regola (un valore, o un tono `auto` con la coppia pagina scura / pagina chiara). Per gauge, slider e
   pipe la tabella sceglie il loro stile con nome (`gauge_style: isa`). Per gli altri tipi sceglie i valori dei campi
   che i due motori disegnano già.
3. **La precedenza**: campo dell'oggetto → tabella dello stile di progetto → default di oggi.
4. **Chi risolve**: un solo modulo in `sws-core` (`object_style.rs`) col gemello TypeScript e la parità sulla fixture.
   Il server lo applica in `get_synoptic`, anche agli oggetti annidati (celle di `grid`, figli dei faceplate, oggetti
   della cornice): il viewer web e il pannello LVGL ricevono i campi già pieni. L'editor risolve col gemello. Il
   pannello LVGL non vuole codice per tipo, finché lo stile usa campi che esistono.
5. **I campi che lo stile governa diventano «dallo stile»**, come i `da_progetto` dei simboli: l'IDE non li scrive
   più alla creazione, e all'apertura toglie i valori uguali al default di oggi. Il limite è quello dei simboli: un
   colore scelto a mano e uguale al default segue lo stile.
6. **Un aspetto che i campi di oggi non sanno dire** (per esempio un bottone piatto senza bordo) vuole un campo
   nuovo sui due motori. Si decide caso per caso sulla tavola di S0, non prima.
7. **I nomi degli stili** proposti: `classic` (uguale ad assente), `isa101`, `home`. Si decidono sulla tavola di S0.
8. **Lo stile non sceglie mai un valore che esiste solo sul web.** Un test sulla fixture lo vieta.

## Le fasi

- **S0 — la tavola (nessun codice di prodotto).** Una pagina HTML in `sws/tmp/stile-progetto/`: ogni tipo in ogni
  stile proposto, su pagina scura e su pagina chiara, disegnato dal canvas web vero. Con la tavola: i nomi degli
  stili, i valori per tipo, l'elenco dei campi nuovi che servono, e la domanda sullo slider `isa` (colori fissi o
  che seguono la pagina). Il maintainer approva o corregge. La skill `/revisione-oggetto` dà il metodo per tipo.
- **S1 — il meccanismo.** `object_style` nel modello (Rust e TS), la fixture, il modulo `object_style.rs` col
  gemello e la parità, l'applicazione in `get_synoptic` (anche gli annidati), i campi «dallo stile» e la pulizia
  all'apertura, la guardia in `check_static.sh`. Con una tabella di prova di un tipo solo.
- **S2 — la scheda «Stile».** Due sezioni, un Save in testata, la barra verde, l'anteprima dal vero. La rotta
  `PUT /api/project/object-style` col corpo severo, come `symbol-style`.
- **S3 — le tabelle, a gruppi di tipi.** (a) gauge, slider, pipe e il volume dei simboli; (b) i comandi: button,
  navbutton, page_navigator, checkbox, radio, setpoint, lang_selector, lang_button; (c) gli indicatori: led,
  state_lamp, progress_bar, kpi_tile, text, clock, sparkline; (d) grafici e tabelle: trend, bar_chart, pie_chart,
  xy_plot, table, text_list, data_log, energy_view, recipe_panel; (e) gli allarmi: alarm_viewer, alarm_bell,
  alarm_banner, alarm_history; (f) le forme e il resto, se la tavola dice che lo stile le tocca. Ogni gruppo: la
  tabella, gli eventuali campi nuovi sui due motori, le istantanee web e LVGL affiancate.
- **S4 — il pannello proprietà e l'assistente.** I segnaposto dicono «dallo stile»; i preset del gauge e
  `gaugeStyleChangePatch` conoscono lo stile di progetto; lo schema e la regola del prompt dell'IA
  (`synoptic_schema.rs`, `ai/prompt.rs:291`).
- **S5 — le prove e i documenti.** Una pagina del validatore con ogni tipo senza stile proprio, e la sezione nel suo
  README; i gemelli `demo-items-*`; il manuale; `NOVITA.yaml`; le voci di collaudo.

## S0 — la tavola è pronta, aspetta l'approvazione (16-12-2026)

La tavola è `sws/tmp/stile-progetto/tavola.html` (non committata; `gen.py`, `run.sh` e `board.py` la rifanno). Mostra
i 40 tipi in `classic`, `isa101` e `home`, su pagina scura e chiara, dal viewer web vero. Quello che ha misurato:

- Con i campi di oggi lo stile cambia quasi solo i colori. Raggi, bordi e forme sono fissi nel codice.
- **N2 — su pagina chiara 14 tipi non si leggono, in ogni stile.** I testi interni sono chiari fissi: table, data_log,
  recipe_panel, alarm_history, alarm_bell, kpi_tile, trend, bar_chart, pie_chart, setpoint, lang_selector,
  energy_view, e le etichette di pipe e slider. Devono seguire la luminanza del fondo dell'oggetto, sui due motori.
  Proposta: una fase prima di S3.
- **N1** — il bottone vuole `corner_radius`, `stroke`, `stroke_width` (gruppo b di S3). **N3** — `corner_radius` per
  dieci riquadri: proposta, un seme.
- Classic su pagina chiara ha già difetti oggi (riquadri scuri, testo scuro su scuro in navbutton, clock, kpi_tile).
- Otto domande al maintainer sono in testa alla tavola: nomi, led ISA, slider `isa`, forme, accento di `home`,
  classic su pagina chiara, ordine di N1-N3, valori delle tabelle.

## S0 — le decisioni del maintainer (17-12-2026)

Sette domande su otto hanno una risposta. La tavola è rifatta con queste decisioni (quattro colonne, otto pagine).

1. **Quattro stili**: `classic`, `isa101`, `home`, e un quarto «industriale blu» (riquadri grigio-blu, accento
   `#3b82f6` / `#2563eb`, angoli vivi, gauge `instrument`, slider `piastra`, pipe `metallo`). Il nome `industrial` è
   una proposta, non ancora confermata.
2. **Led in `isa101`**: acceso chiaro, spento scuro, senza verde.
3. **Slider `isa`**: i colori restano fissi.
4. **Forme**: una forma senza colore suo (rect, ellipse, polygon; il tratto di line e polyline) prende un grigio
   dallo stile. `text` e `image` restano fuori. Il gruppo (f) di S3 entra nel piano.
5. **Accento di `home`**: verde acqua `#14b8a6` / `#0d9488`.
6. **Classic segue il tono della pagina.** Su pagina chiara prende fondi e bordi chiari; su pagina scura non cambia.
   **Attenzione:** questa decisione cambia l'aspetto dei progetti esistenti con pagine chiare. Le frasi «senza
   `object_style` l'aspetto resta quello di oggi» (sezione CasaDomotica) e il punto 2 della verifica valgono ora solo
   per le pagine scure. Prima di S1 si contano le pagine chiare di CasaDomotica, e la modifica chiede il suo sì.
7. **N2 è una fase prima di S3; N1 e N3 entrano in S3** (N3 non va in un seme).
8. **I valori delle tabelle**: aperta. Il maintainer li guarda tipo per tipo sulla tavola.

Il 17-12-2026 il maintainer ha confermato il nome `industrial` e ha dato il via al codice. I valori delle tabelle
(domanda 8) partono da quelli della tavola; si correggono tipo per tipo in S3.

## Le fasi dopo le decisioni (17-12-2026)

| Fase | Cosa | Stato |
|---|---|---|
| S0 | La tavola | **fatta**, approvata |
| S1 | Il meccanismo, con una tabella di prova (led in `isa101`) | **scritta** sul ramo `feat/object-style`, da collaudare |
| S2 | La scheda «Stile» con la sezione «Oggetti», e la rotta `PUT /api/project/object-style` | **scritta** sul ramo `feat/object-style`, da collaudare |
| N2 | I testi interni di 14 tipi seguono la luminanza del fondo dell'oggetto, sui due motori | **scritta** sul ramo `feat/object-style`, da collaudare |
| S3 | Le tabelle dei quattro stili a gruppi di tipi (a-f), con N1 (campi del bottone) e N3 (`corner_radius` di dieci riquadri). Il gruppo (f) dà il grigio alle forme senza colore. La tabella `classic` riceve i valori per la pagina chiara (decisione 6) | **scritta** sul ramo `feat/object-style`, da collaudare |
| S4 | Il pannello proprietà («dallo stile») e l'assistente | **scritta** sul ramo `feat/object-style`, da collaudare |
| S5 | La pagina del validatore, i gemelli, il manuale, `NOVITA.yaml`, il collaudo | **scritta** sul ramo `feat/object-style`, da collaudare |

## S1 — com'è fatta (17-12-2026)

- **La tabella è un file solo**: `sws-editor/src/objectStyles.json`. L'editor lo importa, `sws-core/src/object_style.rs`
  lo include (come il viewer LVGL fa con `i18n/it.json`). Il piano diceva «una fixture in `tests/fixtures/`»: una
  fixture chiede due copie scritte a mano, una per motore. `tests/fixtures/object-styles.json` tiene solo i casi di
  parità fra `object_style.rs` e `objectStyle.ts`.
- **Una regola** è un valore, o una coppia `{ dark, light }`. Un tono assente dalla coppia vuol dire «il default di
  oggi»: serve alla tabella `classic`, che su pagina scura non cambia niente.
- **Il server** (`get_synoptic`, solo con `?cornice=1`) riempie i campi assenti nella pagina composta: oggetti della
  pagina, oggetti della cornice, figli delle celle di griglia e delle sotto-celle.
- **L'editor** risolve nel canvas (`styleAndDefaults` in `SvgObjectCorpo`): da lì passano tutti gli oggetti, anche i
  figli di griglie e faceplate. Un campo governato assente prende lo stile, poi il default fisso di oggi.
- **I campi governati** (l'unione delle tabelle, per tipo) non si scrivono più alla creazione e all'apertura
  (`fissiDelTipo`), e all'apertura perdono il valore uguale al default di oggi (`dropStyleDefaults`). I template sono
  già riscritti: 21 file, solo `on_color` e `off_color` dei led uguali al default.
- **La guardia** `scripts/check_stile_oggetti.sh` è in `check_static.sh`: tipi veri, campi dello schema, nessun valore
  solo web, un file solo per i due motori.

**Quello che S1 non fa, e dove va:**

- **I figli dei faceplate sul pannello LVGL.** Il pannello compone i faceplate da sé, con la definizione che legge da
  un'altra rotta, senza il tono della pagina. **Risolto in S3**: il pannello riceve il nome dello stile.
- **Il segnaposto del pannello proprietà** mostra ancora il default di oggi, anche con uno stile attivo: è S4.

## S2 — com'è fatta (17-12-2026)

- **La scheda Configurazione → Progetto → Stile** ha due sezioni, «Simboli» e «Oggetti», e un Save solo. Ogni sezione
  scrive la sua chiave, e solo se è cambiata.
- **La sezione «Oggetti»**: l'elenco dei quattro stili e un'anteprima dal vero. L'anteprima è il canvas del viewer
  con la bozza, su pagina scura e su pagina chiara. Per ora mostra due led, il solo tipo che lo stile cambia.
- **La rotta `PUT /api/project/object-style`**: corpo `null` o `{ "name": "classic" }` toglie la chiave dal file; un
  nome fuori tabella è un 400.
- **Il validatore** avvisa quando `object_style.name` non è nella tabella: le pagine si disegnano con `classic`.

## N2 — com'è fatta (17-12-2026)

- **La regola**: il fondo che l'oggetto disegna davvero (il suo campo, o il default che il motore dipinge) decide il
  tono dei testi: luminanza oltre 0.5 = testo scuro. Senza fondo, il tono della pagina. Su fondo scuro restano i
  colori di prima, pixel per pixel; su fondo chiaro prendono il gemello scuro.
- **Gli aiuti**: `surfaceIsLight`, `objectTextColor`, `objectSecondaryTextColor` (`theme.ts`) e i gemelli
  `surface_is_light`, `object_text_rgb`, `object_secondary_text_rgb` (`lvgl_render.rs`). Per tipo: `tableInk.ts`,
  `chartInks.ts`, `widgetInks.ts` sul web; `tabella.rs`, `trend.rs`, `barre.rs`, `energia.rs` sul pannello. Le tinte
  delle tabelle stanno in `tests/fixtures/inchiostri-tabella.json`, lette dai test dei due motori.
- **Differenze fra i motori che c'erano già** e restano: energy_view sul pannello non dipinge il fondo (decide la
  pagina); il setpoint sul pannello non dipinge `bg_color`; il titolo di alarm_history sul pannello sta sulla pagina;
  la banda delle misure del trend a schermo intero sul pannello. I colori semantici (verde, rosso, giallo) non cambiano.
- Una cosa cambia anche su pagina scura: il lang_selector del pannello disegna il suo `fill`, come il web.

## S3 — com'è fatta (17-12-2026)

- **Le tabelle**: 232 regole in `objectStyles.json`. `isa101`, `home` e `industrial` hanno 34 tipi; `classic` ne ha
  21, con i soli valori per la pagina chiara (decisione 6). Ogni campo della tabella è disegnato dai due motori con lo
  stesso significato: un agente per gruppo l'ha verificato riga per riga nel codice, e un revisore l'ha ricontrollato.
- **I valori della tavola corretti** (domanda 8), perché non si leggevano o non erano il campo giusto:
  - `setpoint.fill` → `setpoint.confirm_fill`, `lang_selector.bg_color` → `lang_selector.fill`: i motori dipingono
    quei campi;
  - `isa101.pipe.fill_color` su pagina chiara `#1e293b` (era uguale al corpo del tubo); `gauge.stroke` su pagina
    chiara `#1e293b` in `isa101`, `industrial` e `classic` (l'ago bianco non si leggeva);
  - `home.button.color` e `home.page_navigator.nav_active_color` blu notte su pagina scura (bianco su verde acqua è
    2,5:1); `home.setpoint.confirm_fill` corretto per il simbolo bianco;
  - `progress_bar.fill` `#64748b` in `isa101`, `#0d9488` in `home` (il valore scritto sopra la barra);
  - `home.trend/bar_chart.axis_color`: i due toni erano scambiati; le linee di `industrial` e `home` più scure;
  - `page_navigator.corner_radius` come il navbutton; `button.stroke_width: 0` in `isa101` e `home`.
- **N1**: il bottone ha `corner_radius`, `stroke`, `stroke_width` sui due motori e nel pannello. Assente = il disegno
  di oggi (web 6 px, LVGL il raggio del tema).
- **N3**: `corner_radius` per kpi_tile, table, data_log, recipe_panel, alarm_history, trend, bar_chart, pie_chart,
  xy_plot, progress_bar, sui due motori e nel pannello. Assente = il raggio di oggi.
- **I figli dei faceplate sul pannello LVGL**: il pannello legge `object_style` da `GET /api/project`, come fa per
  `symbol_style`, e lo applica ai figli dei faceplate, sulla pagina e nella finestra.
- **La regola dei riempimenti vecchi** (`legacyFill`, `LEGACY_FILL_TYPES`): un `bg_color` ferma il `fill` dello stile
  solo per rect, button e navbutton, i tipi che disegnano `fill ?? bg_color`. Per gli altri `bg_color` è un fondo suo.
- **Correzioni sui motori nate dalle tabelle**: il flusso del tubo senza `fill_color` usa il default del tubo, non più
  `#e2e8f0`; il tubo nuovo non scrive più `pipe_style: metallo`; su LVGL un `fill: none` di polyline e polygon non
  riempie; le righe delle tabelle LVGL non escono dagli angoli tondi.
- **I template**: 822 valori uguali al default tolti da 85 file; il disegno senza stile non cambia (verificato: solo
  chiavi tolte, nessun valore cambiato).

**Da guardare col maintainer, tipo per tipo (domanda 8):** il bordo delle griglie in `home` è molto tenue; il led
spento in `home` e `industrial` su pagina chiara è tenue; in `industrial` il `fill` del gauge `instrument` si vede
solo nel triangolo fuori scala; la spunta bianca della checkbox su `#94a3b8` è 2,6:1.

**Differenze fra i motori che c'erano già:** energy_view sul pannello non dipinge il fondo; alarm_banner non è nello
stile (il web copre il fondo col tema); il bordo della progress_bar esiste solo sul web.

## S4 — com'è fatta (17-12-2026)

- **Il pannello** (`EditorShell.tsx`, `fromProjectStyle`): un campo governato e assente mostra il valore che il canvas
  disegna, con la stessa catena (campo, stile, default) e la stessa fonte dello stile (la bozza della scheda Stile,
  poi il progetto; `useProjectObjectStyle` in `editor/namedStyle.ts`). I colori passano da `CampoColore` con
  `dalloStile` (corsivo, «stile», ↺); `none` diventa «nessuno». I numeri usano il valore dello stile come ripiego:
  scrivere lo stesso valore toglie il campo.
- **Le tendine con nome** (`gauge_style`, `slider_style`, `pipe_style`): «(dallo stile)» accanto al valore dello
  stile; scegliere quel valore toglie il campo. `GaugeThumb` e `AnteprimaTubo` disegnano con lo stile del progetto.
- **L'assistente**: `synoptic_schema.rs` (generato da `gen_synoptic_schema.py`) dice per tipo quali campi governa
  lo stile, dalla stessa unione di `object_style::governed`; il prompt (`ai/prompt.rs`, `ai/mod.rs`) aggiunge un
  blocco sullo stile quando il progetto ne ha uno, e chiede di non scrivere i campi governati.
- **Punti aperti**: nel pannello il tono della pagina viene dallo sfondo risolto, senza i valori dei tag (un caso
  raro: sfondo legato a un tag); in `home` e `industrial` su pagina chiara il menù dell'accento del gauge dice
  «Custom», perché il colore dello stile non è nell'elenco degli accenti; il text_list della palette nasce con
  `text_list_default_color: #ef4444`, una scelta di disegno che nasconde lo stile (decide il maintainer).

## S5 — com'è fatta (17-12-2026)

- **Il validatore**: pagine `v_p35` (scura) e `v_p36` (chiara) con una riga per tipo governato e una riga B di campi
  scritti a mano; le prove nel README.
- **Le istantanee** web e LVGL affiancate, per `none` e i quattro stili sui due toni: `tmp/s45/snap/tavola.html`.
  Hanno trovato e fatto correggere quattro difetti dei motori: `line` verso l'alto su LVGL, torta LVGL a ore 12,
  messaggi dell'alarm_viewer LVGL, tubo `tube` dritto invisibile sul web.
- **L'orologio** (regressione di S3, trovata dalle istantanee): su pagina chiara il riquadro chiaro dello stile e il
  testo chiaro scritto della cornice non si leggevano. Decisione del maintainer: il tono viene dalla fascia, non
  dalla pagina (`tone_from_surface` in `objectStyles.json`). La regola: l'ultimo oggetto disegnato prima
  dell'orologio che contiene il suo centro e dipinge un hex pieno. I tipi che fanno da fondo e il loro campo sono in
  `surfaces` (rect, button, navbutton e i riquadri con `bg_color` governato). `none`, sfumature, `var()` e oggetti
  nascosti non contano; la rotazione non conta. I figli di griglie e faceplate, e la finestra di faceplate LVGL,
  tengono il tono della pagina. Senza `color`, il testo dell'orologio segue il suo riquadro (N2). Parità nella
  sezione `surface` di `tests/fixtures/object-styles.json`. Un orologio senza riquadro non fa da fondo a un altro
  orologio. Nell'editor, la definizione di un faceplate non usa la regola: i suoi oggetti sono figli di faceplate.
  Effetto da sapere: con `classic` su una pagina scura, un orologio sopra un pannello chiaro prende il riquadro
  chiaro (`#e2e8f0`), che prima di S1 non aveva.
- **Manuale e `NOVITA.yaml`**: la sezione sullo stile degli oggetti in `04_editor_guide.md`, i campi in
  `05_widget_reference.md`, una voce in `compatibilita` sulle pagine chiare (chiede il sì del maintainer).
- **Differenze fra i motori che c'erano già**, viste nelle istantanee e non corrette: ellisse a pillola su LVGL;
  bottone attivo del page_navigator col colore del marchio sul web e `#3b82f6` su LVGL; lang_selector senza fill
  `#334155` sul web e `#1e293b` su LVGL; slider senza valore grigio sul web e pieno su LVGL; alarm_bell LVGL senza
  badge; testi in italiano su pagina inglese in alarm_history e recipe_panel LVGL.
- **Domanda 8, ancora aperta**: in `home` su pagina scura il testo del bottone è blu notte anche su un `fill` rosso
  scritto a mano.

## Ultracode

S0, S1 e S2 sono in sequenza: spento. S3 è lavoro largo su gruppi di tipi indipendenti: lì conviene acceso.

## CasaDomotica

Nessuna chiave cambia e senza `object_style` l'aspetto resta quello di oggi. Una cosa da dire prima di S1: la pulizia
all'apertura toglie dai file i valori uguali ai default. I file cambiano al primo salvataggio, l'aspetto no. Dopo S5,
una proposta possibile: uno stile di progetto per la casa. Entra solo se il maintainer la sceglie.

## Verifica

1. La parità Rust/TS sulla fixture; il test che vieta i valori solo web.
2. Senza `object_style`: le istantanee del validatore e dei gemelli sono uguali a prima, pixel per pixel, sui due
   motori.
3. Con uno stile: ogni tipo senza campo proprio lo segue; un campo scritto a mano vince.
4. La definition of done intera, più `check_demo_templates.sh` e la prova sul pannello LVGL.

## Fuori da questo piano

I quattro valori che esistono solo sul web (`led_shape`, `pie_mode: pie`, `alarm_viewer_mode: table`,
`fill_gradient: radial`) restano come sono. I vocabolari misti (classic / classico) non si traducono qui: vale la
regola dei commit `refactor(en):`.

---

## Il seme, com'era

**Seme, non piano d'esecuzione.** Nato il 30-10-2026 dalla revisione dello slider
([piano](../archive/2026-10-30-revisione-slider.md)). **Quando si comincia questo lavoro, il primo passo è una sessione di
plan approfondita per sviscerarne tutti i dettagli.**

## L'idea

Lo slider avrà quattro stili per oggetto (`slider_style`: classico, pillola, piastra, ISA-101). Un integratore che
vuole «tutto ISA-101», o «tutto domotica», oggi dovrebbe sceglierlo oggetto per oggetto, e per ogni tipo con un
campo diverso. Serve uno **stile di progetto** che dia il default a tutti i tipi, sovrascrivibile per oggetto.

## Cosa c'è oggi (30-10-2026)

- Il precedente è `project.symbol_style` (`sws-editor/src/symbols/stileProgetto.ts`,
  `sws-runtime/crates/sws-core/src/stile_simboli.rs`): volume da 0 (piatto, ISA-101) a 100, valido per i simboli.
- Sui sinottici **non ci sono temi**: il tema chiaro/scuro dell'app veste solo l'IDE. Il colore del testo segue la
  luminanza dello sfondo della pagina (Q18).
- I default stanno in `tests/fixtures/colori-predefiniti.json` e `predefiniti-campi.json`, letti dai due motori.

## Le domande da sciogliere

- Uno stile di progetto è un **insieme di default** per tipo (tabelle come quelle di oggi, una per stile) o un campo
  che ogni tipo interpreta a modo suo?
- Come convive con `symbol_style`: lo assorbe o resta accanto?
- Cosa vuol dire «ISA-101» per i tipi che non hanno stili (gauge, bottone, progress_bar)?
