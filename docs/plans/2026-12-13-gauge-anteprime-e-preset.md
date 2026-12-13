# Il gauge: anteprime nei menù di stile e lancetta, preset pronti, il font (piano, 13-12-2026)

> **Piano approvato dal maintainer il 13-12-2026**, sessione B sul portatile. Nato dal seme dello stesso giorno, dopo la
> sessione di plan; il testo del seme è nella storia di git di questo file. Stato: **in corso**, ramo
> `feat/gauge-presets`.

## Context

Il maintainer, 13-12-2026, provando i gauge della dev.49: «nei menù a tendina delle opzioni di stile e dell'indice
dello strumento vorrei vedere l'anteprima. Servirebbero poi dei preset, sempre con anteprima, e come prima scelta, che
combinano lo stile, l'indice e lo schema dei colori/font […] il preset è appunto solo un modo per applicare ai campi
degli stili già definiti». Il lavoro è della **sessione B** (portatile `ut1-HP-EliteBook-850-G6`), prima di T5 della
sua coda. È una decisione del maintainer dello stesso giorno.

**Le decisioni del maintainer (13-12-2026)**:
1. **Il font entra**: il gauge legge `font_family` sui due motori, e i preset lo possono scrivere.
2. **Il preset non si salva nel file.** Il menù riconosce il preset confrontando i campi; un campo cambiato dà
   «Personalizzato». Il formato non ha campi nuovi.
3. **Un preset riparte pulito.** Toglie i campi di disegno e i colori del gauge, poi scrive i suoi, solo quelli diversi
   dal default del suo stile. Scala, soglie, zone, testi, tag e misure del testo restano.
4. **Le anomalie del collaudo del gauge (GA1…GA5) vanno nella «Coda di B»** finché B lavora sui preset: in questo
   tempo i file del gauge sono di B. Il maintainer l'ha deciso dopo il commit di A `ed8530f9`, che faceva aspettare B
   fino alla fine del collaudo: A aggiorna «Le aree» del piano delle due sessioni.

**Le decisioni dopo la tavola dei preset (13-12-2026, pomeriggio).** Il maintainer ha visto i 7 preset nella tavola
`tmp/gauge-presets/tavola-preset.html` («i preset sono solo 7? mi aspettavo più opzioni») e ha scelto:
5. **Forma e accento in due menù vicini**, sulla stessa riga: «Preset» sceglie la forma, «Accento» il colore dell'arco
   (`fill`). Parte 3b.
6. **L'accento sostituisce «Colore dell'arco»** (regola UI 2, un posto per dato): 7 colori con anteprima, più «Altro
   colore» e il collegamento a un tag. Il campo esce dal gruppo «Arco».
7. **Cambiare forma non cambia l'accento.** Il preset non possiede più `fill`, e il riconoscimento lo ignora.
8. **18 forme**, quarto di cerchio compreso.
9. **Il centro del gauge segue gli angoli**, sui due motori: parte 5 di questo piano, sullo stesso ramo.

Ramo `feat/gauge-presets` da `main`, un commit per parte, uno squash. Protocollo di `main` del piano
[lavoro in due sessioni](2026-12-13-lavoro-in-due-sessioni.md).

## Parte 1 — il gauge legge `font_family`

- **Web**: `GaugeDrawing` (`canvas/gauge/Gauge.tsx`) riceve `fontFamily` e lo mette su ogni `<text>`, con
  `cssFamiglia(obj.font_family)` (`font/famiglie.ts`, come `SvgCanvas.tsx:5073`). Il calcolo della disposizione non
  cambia: `gauge-layout.json` resta com'è.
- **LVGL**: le etichette del gauge passano da `scrivi_testi` (`lvgl_render.rs:10493`), che sceglie il font con
  `font_testo(px, grassetto)`. Una variante che riceve la famiglia usa `lvgl_font::per(famiglia, grassetto, px)`
  (`lvgl_font.rs:341`); `scrivi_testi` resta per trend e barre con famiglia `None`. `GaugeVivo` tiene la famiglia
  dell'oggetto. La misura di `misura_testo` usa lo stesso font.
- **IDE**: il campo «Font» del gauge nella sezione Testo. Il `<select>` di `font_family` dell'oggetto `text`
  (`EditorShell.tsx:3990-4010`, con `FAMIGLIE` e il caso «solo web») diventa una funzione locale usata dai due.
- I preset usano solo famiglie che scrivono lettere: `sans`, `mono`, `serif`. I font a segmenti e a matrice non
  mostrano bene le etichette; restano disponibili a mano.

## Parte 2 — il menù con anteprime per stile e lancetta

- **Un componente comune** `components/MenuConAnteprima.tsx`, preso da `editor/ScegliEstremita.tsx`: il pulsante con
  l'anteprima della scelta e la tendina in `TendinaFluttuante`, chiusura con clic fuori ed Esc, `role="listbox"`.
  Riceve le opzioni, il nome di ogni opzione e una funzione che disegna l'anteprima. `ScegliEstremita` lo usa e non
  cambia aspetto (i suoi test restano verdi).
- **L'anteprima del gauge** (`canvas/gauge/GaugeThumb.tsx`): lo stesso `gaugeLayout` + `GaugeDrawing` dell'oggetto
  (regola UI 1). Si disegna alla **misura vera dell'oggetto**, rimpicciolita con un `viewBox` in circa 64×56 px, sul
  colore di fondo della pagina e col tono della pagina (`DarkPage`). Il valore è quello del tag se c'è, altrimenti il
  62 % della scala. Le soglie sono quelle dell'oggetto.
- **Stile**: ogni voce mostra l'oggetto con quello stile, già con `gaugeStyleChangePatch` applicato, cioè come
  diventerà. La scelta scrive lo stesso patch di oggi.
- **Lancetta**: ogni voce mostra l'oggetto con quella forma. La scelta scrive come `sceltaStile` (il default dello
  stile → campo assente, in grigio).

## Parte 3 — i preset

- **La tabella** `canvas/gauge/gaugePresets.ts`: `{ id, style, fields }`, dove `fields` è un pezzo di
  `SynopticObject`. I nomi nei file di lingua (`props.gaugePreset.<id>`), inglese e italiano.
- **I campi che un preset possiede** (`GAUGE_PRESET_FIELDS`): `gauge_style`, tutti i `GAUGE_STYLE_FIELDS`, i colori
  `fill`, `stroke`, `color`, `gauge_sp_color`, e `font_family`. Non possiede: `min`, `max`, soglie, zone, `unit`,
  `decimals`, `label`, `show_value`, i corpi dei testi, i tag, le misure dell'oggetto.
- **Applicare** (`applyGaugePreset(obj, preset)`, pura): tutti i campi posseduti diventano assenti, poi si scrivono i
  campi del preset diversi dal default del suo stile (`gaugeStyleDefaults` col raggio dell'oggetto).
- **Ctrl+Z torna a prima del preset** (richiesta del maintainer, 13-12-2026: «se applico il preset il CTRL Z deve poter
  tornare allo step precedente se non mi piace»). Il preset è **un solo passo** della cronologia, e non si unisce mai
  al passo prima o dopo. Oggi `updateObject` (`store/index.ts:2429`) unisce le modifiche agli stessi campi fatte entro
  `UNIONE_MS` (1,5 s): due preset scelti di fila diventerebbero un passo solo, e Ctrl+Z salterebbe il primo. Quindi
  `updateObject` riceve un'opzione che spinge la voce senza unione, con un'etichetta sua
  (`history.applyPreset`, «Preset del gauge»). Ctrl+Y rifà il preset.
- **Riconoscere** (`gaugePresetOf(obj)`, pura): un preset vale se ogni campo posseduto è uguale al preset (assente =
  assente). Altrimenti il menù dice «Personalizzato», con l'anteprima dell'oggetto com'è.
- **Il menù «Preset»** è il primo campo della sezione Stile, con `MenuConAnteprima`: l'anteprima di ogni voce è
  l'oggetto col preset applicato.
- **I colori dei preset**: un preset non scrive un colore che dipende dal tono della pagina. Lascia i colori «auto»
  dello stile (che seguono pagina chiara e scura) e scrive solo colori d'accento che stanno bene sui due toni.
- **I preset di partenza** (sette, da rivedere al collaudo):

| id | stile | lancetta | colori | font |
|---|---|---|---|---|
| `classic` | classico | dello stile | dello stile | pagina |
| `modern_arc` | arco | nessuna | arco blu `#3b82f6` | `sans` |
| `arc_needle` | arco | affusolata, lunga (90 %) | arco blu, lancetta arancio `#f97316` | `sans` |
| `quiet_ring` | anello | nessuna | arco grigio-azzurro `#64748b` | `sans` |
| `digital_ring` | anello | nessuna | arco verde `#22c55e` | `mono` |
| `pressure_gauge` | strumento | affusolata | dello stile | `serif` |
| `isa101` | ISA-101 | triangolo | dello stile | `sans` |

## Parte 3b — 18 forme e il menù «Accento» (decisioni 5-8)

- **Le forme** (`GAUGE_PRESETS`), nell'ordine del menù, in griglia di tre colonne con l'anteprima sopra il nome:
  - classici: `classic`, `classic_tapered` (lancetta affusolata 5 px, mozzo 8), `dashboard` (lancetta affusolata lunga
    95 %, mozzo 10, 6 numeri, 4 tacche minori lunghe 10), `classic_semi` (da −90° a 90°);
  - archi: `modern_arc`, `arc_needle` (lancetta affusolata lunga 90 %, arancio `#f97316`), `arc_thick` (20 px, punte
    piatte), `arc_thin` (4 px, senza numeri), `arc_semi` (da −90° a 90°), `quarter` (da −90° a 0°);
  - anelli: `quiet_ring` (6 px), `digital_ring` (`mono`), `ring_kpi` (16 px, punte tonde);
  - strumenti: `pressure_gauge` (`serif`), `instrument_dark` (quadrante `#1e293b`, cornice `#64748b`),
    `instrument_light` (quadrante bianco, cornice `#94a3b8`, tacche e numeri `#475569`), `speedo` (da −90° a 90°);
  - `isa101`.

  Il font è `sans` dove non è detto altro; il classico resta col font della pagina.
- **Il preset non possiede `fill`**: lo toglie da `GAUGE_PRESET_FIELDS`. Il riconoscimento non lo guarda.
- **L'accento** (`GAUGE_ACCENTS`): verde `#22c55e` (il default), blu `#3b82f6`, ciano `#06b6d4`, verde acqua `#14b8a6`,
  indaco `#6366f1`, viola `#8b5cf6`, ardesia `#64748b`. Niente giallo, arancio o rosso: sono i colori delle soglie. Un
  `fill` fuori dall'elenco dà «Personalizzato». La scelta scrive `fill` ed è un passo suo della cronologia
  («Accento del gauge»). In fondo alla tendina c'è «Altro colore» (il `CampoColore` di sempre); il collegamento a un tag
  resta (`BindableInput` su `fill`): con un collegamento l'accento va su una riga sua.
- **Dove sta**: la prima riga della sezione «Stile», «Preset» a sinistra e «Accento» a destra. Per gli stili senza arco
  del valore (strumento, ISA) l'accento non c'è, come oggi «Colore dell'arco», e «Preset» prende la riga intera.

## Parte 5 — il centro del gauge segue gli angoli (decisione 9)

Oggi centro e raggio (`gaugeGeometry`, `gauge_style::geometry`) dipendono solo dallo stile e dalla casella. Con angoli
diversi da quelli dello stile il disegno resta dov'era: a 180° metà casella è vuota, il quarto di cerchio sta in un
angolo.

- **La regola** (fatta e vista sulla tavola il 13-12-2026): con angoli diversi da quelli dello stile, la figura si
  ingrandisce fino a riempire la casella, fuori dalla fascia dell'etichetta e a 2 px dai bordi, e va nel mezzo. La
  figura è l'arco fra gli angoli più il centro, il valore (sotto il centro nel classico; al centro, col triangolo
  d'avviso e il riquadro ISA, negli altri) e i numeri min e max alle estremità, con la larghezza del testo stimata
  (caratteri × corpo × 0,6, uguale sui due motori).
- **Con gli angoli dello stile non cambia niente**: la funzione restituisce la geometria di oggi, esatta. Neanche con
  un quadrante o una cornice (lo strumento, il tachimetro): il quadrante resta tondo e al suo posto.
- **Il raggio cresce al più del doppio.** Le parti in px dipendono dal raggio: tre passi di calcolo, uguali sui due
  motori.
- **Sui due motori**: `gaugeGeometryOf` e `geometry_of`, con sei casi nuovi nel fixture `gauge-layout.json`. Due casi
  che c'erano cambiano, come atteso: il semicerchio da −90 a 90 (scende nella casella) e l'arco con gli angoli del
  classico (−135…135, più piccolo per stare nella casella).
- **La prima idea**, scartata dopo la tavola: riempire la zona che la figura dello stile occupa nella casella. Il
  semicerchio classico restava piccolo, perché i numeri ai lati non avevano posto.
- **Compatibilità**: un gauge che ha già angoli suoi cambia posto e misura. CasaDomotica: si controlla se ha gauge con
  `gauge_start_angle` o `gauge_end_angle`, e si propone al maintainer.

## Fuori da questo piano

- LVGL non cambia per anteprime e preset: disegna i campi che il preset scrive.
- I preset salvati dal progetto e gli altri oggetti (slider, seme
  [parametri di disegno](semi/2026-12-12-parametri-di-disegno-degli-oggetti.md)) restano nel seme: il
  componente del menù è già comune.
- CasaDomotica: nessun file cambia da solo.

## Documenti e validatore

- Il piano [lavoro in due sessioni](2026-12-13-lavoro-in-due-sessioni.md): in «Sessione B» la voce 0, questo
  piano; nelle aree, i file del gauge a B finché il piano è aperto, con le anomalie di GA1…GA5 nella «Coda di B».
- Validatore (`examples/templates/sws-validator`): la pagina `v_p31` «Gauge presets», un gauge per preset (pagina
  scura) e la riga «Font» con `mono` e `serif`; la sezione nel `README.md` con «where — objects, action, Correct if».
  Il validatore è un'area di A: lo si scrive nel piano delle due sessioni.
- `CHANGELOG.md`, `NOVITA.yaml` (due voci it/en), `docs/COLLAUDI_IN_SOSPESO.md` (voci GP1…GP5).

## File principali

- `sws-editor/src/canvas/gauge/Gauge.tsx`, `gaugeStyle.ts`, nuovi `gaugePresets.ts` e `GaugeThumb.tsx`
- `sws-editor/src/components/MenuConAnteprima.tsx` (nuovo), `src/editor/ScegliEstremita.tsx`
- `sws-editor/src/editor/EditorShell.tsx` (sezione del gauge, righe 4246-4410; campo font, 3990-4010)
- `sws-editor/src/store/index.ts` (`updateObject`, l'opzione senza unione)
- `sws-editor/src/i18n/en.json`, `it.json`
- `sws-runtime/crates/sws-lvgl-viewer/src/lvgl_render.rs` (`GaugeVivo`, `scrivi_testi`), `lvgl_font.rs` (solo uso)

## Verifica

1. Test vitest nuovi: `applyGaugePreset` (pulizia, solo i campi diversi dal default, un solo patch);
   `gaugePresetOf` («Personalizzato» dopo un cambio); lo store: un preset, poi `undo()` → l'oggetto è identico a prima,
   `redo()` → di nuovo il preset; due preset entro 1,5 s → due passi di annulla; il menù con le anteprime (una per voce, la scelta scrive il
   patch giusto); il font sui `<text>` del gauge. `ScegliEstremita` invariato.
2. Test Rust: la famiglia del gauge arriva alle etichette (`lvgl_font::per` col nome; `None` = come oggi).
3. Definition of done sul ramo, dopo `session_start.sh` e `git rebase main`: `cargo check`, `cargo fmt --check`,
   `cargo clippy -- -D warnings`, `cargo test`, `pnpm build`, `pnpm lint`, `pnpm type-check`,
   `pnpm exec vitest run`, `./scripts/check_static.sh` (anche `check_demo_templates.sh`, `check_colori_ide.sh`).
4. A mano con `./scripts/start_editor_develop.sh`: le anteprime nei tre menù, su pagina chiara e scura; un preset,
   poi un campo cambiato → «Personalizzato»; Ctrl+Z dopo un preset torna al gauge di prima, anche dopo due preset di
   fila (uno alla volta). Istantanee delle anteprime e della
   pagina `v_p31` in `sws/tmp/gauge-presets/`.
5. Su LVGL: la pagina `v_p31` col viewer locale (istantanea web e LVGL a confronto, come per le fasi del gauge).
6. Collaudo del maintainer con `/test-changes` sulla dev che A costruisce; poi il piano va in archivio.

Ultracode: spento, non conviene. Tre parti in sequenza sugli stessi file.
