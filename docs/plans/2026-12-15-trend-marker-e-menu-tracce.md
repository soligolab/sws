# Il trend a tutto schermo: il marker che resta e il menù delle tracce (piano, 15-12-2026)

> **Piano approvato dal maintainer il 15-12-2026**, sessione sul portatile. Stato: **verifica**: le fasi T-A e T-B
> e la pagina del validatore sono fatte il 15-12-2026 (ramo `fix/trend-marker-and-series-menu`); resta il collaudo
> sul dispositivo (voci TM-1…TM-7). Il gemello di questa sessione è il piano
> [`energy_view` su LVGL](2026-12-15-energy-view-lvgl.md), che parte dopo.

## Context

Il maintainer, 15-12-2026, dopo una prova del trend sul viewer **web** di un dispositivo:

1. Nel trend ridotto il tocco apre il marker con la misura, e un secondo tocco lo chiude: corretto. A tutto schermo
   «il marker+pop-up sparisce appena tolgo il dito».
2. «Il menù delle tracce non è dinamico»: con 13 tracce (pagina Energy di CasaDomotica) si vedono solo le prime.
   Richiesta: un menù che si apre e accende o spegne le tracce.

Le cause misurate nel codice:

- **Marker.** I due motori usano la stessa macchina dei gesti (`sws-editor/src/canvas/trendGesture.ts`,
  `sws-core/src/trend_gesture.rs`, fixture `tests/fixtures/trend-gestures.json`). A tutto schermo `markersMode` è
  acceso. Un dito che si muove più di 8 px passa a `reading`, e il rilascio emette solo `readEnd`: niente marker,
  niente finestra (`trendGesture.ts:211-214`). Nel ridotto lo stesso gesto finisce con un `pin`. Inoltre con un solo
  marker il web non mostra nessun valore (`TrendMeasuresPanel.tsx:85-86`).
- **Legenda.** Una riga sola, senza a capo e senza limite (`TrendCanvas.tsx:1273-1303`, `trend.rs:1637-1710`). Le voci
  in più escono dal canvas o finiscono sotto i pulsanti. Nella vista estesa c'è una seconda riga di pulsanti
  (`TrendExpanded.tsx:298-324`) che con 13 tracce spinge fuori ⬇ CSV e ✕. Su LVGL la legenda lunga ruba il tocco a ⤢.

## Le decisioni del maintainer (15-12-2026)

| Domanda | Decisione |
|---|---|
| Cosa resta a tutto schermo dopo il tocco | il marker coi suoi valori, anche se il dito si muove o trascina; un tocco sul marker lo toglie; con due marker le misure, come oggi |
| Il menù delle tracce | sostituisce la riga della legenda solo quando la riga non ci sta |
| Motori | web e LVGL, in due fasi |

## Fase T-A: il gesto comune e il menù sul web

1. **Il rilascio dopo `reading` in `markersMode` mette un marker** in `clampToPlot(m.x)`: `trendGesture.ts` (`case
   "reading"`), il gemello in `trend_gesture.rs`, e il caso «markers mode: a drag reads and pins nothing» del fixture,
   che diventa «…puts a marker where the finger lifts». Casi nuovi: tocco con 12 px di tremolio; trascinamento.
2. **Un marker solo mostra i valori.** Con un marker il canvas disegna la finestra dei valori sul marker. Riusa il
   passo di lettura della finestra fissa (`TrendCanvas.tsx:1427-1502`) col tempo del marker. Con due marker resta
   `TrendMeasuresPanel`. Il testo d'aiuto `trendExpanded.markersHint` si aggiorna (it, en).
3. **La legenda che non ci sta diventa un pulsante.** Una funzione pura `legendFits(widths, available)` nei due file
   dei gesti, con un caso nel fixture. Lo spazio va da `PAD_LEFT` al bordo sinistro del primo pulsante. Se non ci sta,
   il canvas disegna una voce sola «Tracce 9/13» (testo in file di lingua), alta `buttonSide`; `tapAt` emette un
   effetto nuovo `legendMenu`.
4. **Il menù web**: componente nuovo `canvas/TrendSeriesMenu.tsx` su `TendinaFluttuante.tsx`. Una riga per traccia
   alta `TOUCH_MIN` (44 px): colore, nome, segno di qualità Bad, interruttore. In testa «Tutte» e «Nessuna». L'elenco
   scorre. Si chiude col tocco fuori. Scrive `localHidden` o `hiddenIndices`, come la legenda di oggi.
5. **Via la riga doppia della vista estesa** (`TrendExpanded.tsx:298-324`): regola «una sezione per dato». Resta la
   legenda del canvas, o il suo pulsante.
6. Test vitest: `trendGesture.test.ts` (fixture), `trendMarkersView.test.tsx` (tremolio, un marker coi valori), un
   test nuovo per il menù con 13 tracce.

## Fase T-B: lo stesso su LVGL

1. `trend.rs`: l'effetto `Marker` dopo `reading` arriva già dal codice comune. Con un marker il disegno riusa
   `leggi`/`disegna_dito` sul tempo del marker; prima si controlla cosa mostra oggi la banda delle misure
   (`trend.rs:1712-1719`), e si allinea al web.
2. La voce «Tracce n/m» nel canvas, con `legend_fits`. L'effetto `LegendMenu` apre un pannello sul top layer con
   `apri_finestra` (`lvgl_render.rs:5149`): righe di 44 px, «Tutte», «Nessuna», elenco che scorre. Aggiorna
   `Stato.nascoste`.
3. Test Rust in `trend.rs` e istantanee web e LVGL con 13 tracce in `sws/tmp/trend-menu/`
   (`sws-lvgl-viewer --istantanea … --tocca`).

## Prova, documenti, casa

- **Validatore**: una sottopagina «Charts ▸ Trend series menu» con un trend di 13 tracce, e la sezione nel `README.md`
  («where — objects, action, Correct if»). Il controllo 8 di «Charts ▸ Trend» si aggiorna (marker col dito che si
  muove, valori con un marker).
- `docs/COLLAUDI_IN_SOSPESO.md`: voci TM-1…TM-n (web e LVGL). `CHANGELOG.md` e `NOVITA.yaml` (it, en).
- **CasaDomotica, da proporre al maintainer**: sulla pagina Energy la riga della legenda diventa il pulsante
  «Tracce». Niente da cambiare in `project.yaml`.
- **Fuori dal piano**: le tracce spente non passano dal ridotto all'esteso e non si salvano (com'è oggi).

## Verifica

1. La definition of done: `cargo check`, `pnpm build`, `./scripts/check_static.sh`, `cargo test`,
   `pnpm exec vitest run`.
2. I casi nuovi del fixture verdi sui due motori; istantanee con 13 tracce, web e LVGL.
3. In Chrome con l'emulazione del tocco, a tutto schermo: tocco con tremolio → il marker e i valori restano; tocco
   sul marker → via.
4. La conferma del maintainer sul dispositivo: voci TM in `docs/COLLAUDI_IN_SOSPESO.md`, con `/test-changes` sulla
   prossima dev.

## Come è andata (15-12-2026)

Le due fasi sono fatte nello stesso giorno. Quattro differenze dal piano:

1. **Su LVGL l'elenco non usa `apri_finestra`.** Quella funzione apre una pagina del progetto, non un elenco. L'elenco
   è disegnato nel canvas del trend, come i suoi pulsanti (`disegna_menu` in `trend.rs`): è puro, e i test lo provano
   senza LVGL.
2. **Su LVGL «Tracce n/m» porta il trend a tutto schermo** e apre lì l'elenco. Nel riquadro (per esempio 300 px) le
   righe di 44 px non hanno posto. Con più righe dello schermo l'elenco scorre col dito. Il maintainer lo guarda al
   collaudo (TM-5).
3. **Sul web la voce «Tracce n/m» è un pulsante DOM**, come ↶ ⟲ «⬇ CSV» ⤢, non una voce disegnata nel canvas: la
   tendina (`TendinaFluttuante`) vuole un elemento a cui agganciarsi. L'effetto `legendMenu` della macchina comune
   lo usa solo LVGL. Il componente sta in `canvas/TrendSeriesMenu.tsx`, accanto al trend.
4. **Il testo d'aiuto dei marker è più corto del primo proposto**: su LVGL una riga più larga del grafico non si
   disegna. Web e LVGL hanno lo stesso testo (test `the_marker_texts_are_those_of_the_web`).

Un tocco che finisce col dito mosso sopra un marker lo toglie, come un tocco fermo: la regola è una sola, al punto
dove il dito si alza.

Le prove fatte: 139 test vitest del trend, i test Rust di `trend_gesture` e di `trend.rs`, tre istantanee LVGL di
`v_p32` in `tmp/trend-menu/` (la pagina, l'elenco aperto, una riga spenta). **Non fatta**: la prova in Chrome con
l'emulazione del tocco. La copre il collaudo TM-1…TM-4.
