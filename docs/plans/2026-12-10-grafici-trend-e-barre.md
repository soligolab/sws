# Trend e grafico a barre: un oggetto professionale (piano, 10-12-2026)

Sessione di piano del 10-12-2026 (host `ufficio`), approvato dal maintainer lo stesso giorno. Stato: **in corso**.
T1 e T2 in `main` dall'11-12-2026 (dev.41, dev.42; le correzioni del collaudo nella dev.43). T3 in `main` dal
12-12-2026 (`b38627c1`), ancora senza dev. Il collaudo di T1-T3 è in `docs/COLLAUDI_IN_SOSPESO.md`. Il ramo dopo è T4.

## Context

Il maintainer usa `trend` e `bar_chart` nella pagina **Energy** di CasaDomotica e non gli piace come si comportano.
Parole sue (10-12-2026, con `/riprendi`): «aprimao un piano per migliorare il grafico a barre […] Poi, difetti e
migliorie che servono nel grafico trend». Il risultato atteso: un trend che si legge col dito senza perdere la
finestra dei valori, con lo zoom che torna indietro, lo spostamento e i marker con le misure; un grafico a barre con
scala comune, griglia, etichette ruotate, colori automatici, legenda ordinata e la qualità per barra. Tutto sui due
motori, web e LVGL.

## Il punto di partenza misurato (10-12-2026)

**La pagina Energy vera** (`sws-vps:~/sws-vps/progetti/CasaDomotica/synoptics/Energy.yaml`, letta senza toccarla):
- un `bar_chart` 654×277 con **17 serie**, ognuna con il suo `min`/`max` (Proxmox 0-250, Casa 0-8000, Rete −8000..8000,
  Batteria −4000..4000); **10 serie con lo stesso verde** `#22c55e`; legenda accesa, nomi spenti, `bar_gap: 0.25`;
- due `trend` piccoli (244×190 e 320×190), `window_s: 86400`, 4 tracce ciascuno; una traccia senza colore.

**Il trend oggi** (`TrendCanvas.tsx`, `TrendExpanded.tsx`, LVGL `trend.rs`; stesso gesto sui due motori, 8 px e 500 ms):
- col dito la finestra dei valori c'è solo finché il dito è giù (`TrendCanvas.tsx:1352-1367`, `trend.rs:362-365`);
  dopo 500 ms fermi parte il riquadro di zoom e la finestra sparisce (`TrendCanvas.tsx:1316-1325`);
- lo zoom è uno stato solo (`trendZoom`, `SvgCanvas.tsx:4176`; `customRange`, `TrendExpanded.tsx:100`;
  `Vista::Zoom`, `trend.rs:234`). ⟲ non azzera lo spostamento ◀/▶, e il manuale (`08_historian.md:163`) dice altro;
- lo spostamento c'è solo con ◀/▶; nella vista estesa (solo web) c'è il modo ✛ con i cursori A/B, il campione più
  vicino, senza unità né decimali del tag (`fmtValue`, `TrendCanvas.tsx:350`);
- **il server calcola già le statistiche pesate sul tempo**: `GET /api/history/:tag/stats` (`router.rs:4840`) con
  `sws_historian::statistiche_nel_tempo` (`sws-historian/src/lib.rs:712`, valore tenuto fino al campione dopo,
  `VALIDITA_MS`). È la base delle misure fra marker;
- test: `tests/trendTouch.test.tsx`, `tests/trendQuality.test.tsx`, i test Rust in `trend.rs` (dal 1965).

**Il grafico a barre oggi** (web inline in `SvgCanvas.tsx:6246-6494`, LVGL `barre.rs:171-440`):
- la scala per serie è la decisione Q28 (`docs/archive/2026-09-12-q28-scala-bar-chart.md`): con scale diverse non ci
  sono tacche, griglia, linea dello zero né soglie; le tacche sono equidistanti, senza numeri tondi;
- `grid_color`/`axis_color` stanno in ogni file (li scrive `riempiPredefiniti`) ma nessun motore li legge;
- nomi senza rotazione né accorciamento (in orizzontale una colonna fissa di 42 px); valori che coprono la barra piena
  o escono dal riquadro; legenda a 2 colonne per riga, righe di 13 px, **senza limite d'altezza**;
- il colore vuoto prende `PALETTE[i % 6]` (`TrendCanvas.tsx:55`, LVGL `trend::TAVOLOZZA`);
- un tag che non arriva o è Bad disegna 0, come un dato buono;
- piccoli difetti: caselle del pannello che sembrano spente quando il campo manca (`EditorShell.tsx:5150`),
  `warn_low`/`alarm_low` non modificabili, titolo Y sopra le tacche, legenda LVGL a passi fissi di 13 px, la creazione
  scrive `min:0, max:100` (`oggettiNuovi.ts:96-103`), tre errori nel manuale (`05_widget_reference.md:547-564`), nessuna
  pagina nel validatore.

## Le decisioni del maintainer (10-12-2026)

**Trend**, su tutti e due i motori, marker e misure compresi:
1. **Tocco breve**: la finestra dei valori si ferma in quel punto (un istante, quindi scorre coi dati) e resta. Un
   tocco lontano dalla linea la sposta lì; un tocco sulla linea (entro 10 px) la chiude.
2. **Trascinamento senza zoom**: legge i valori come oggi; al rilascio la finestra resta dove si alza il dito.
3. **Tenere premuto 500 ms e trascinare**: il riquadro di zoom, come oggi; la finestra fissa non sparisce.
4. **Pila degli zoom**: ↶ torna allo zoom prima; ⟲ torna al presente e azzera anche ◀/▶. ⟲ si vede quando la vista non
   è «live».
5. **Trascinamento con lo zoom**: sposta il grafico nel tempo; cambia lo zoom in cima alla pila; dati ricaricati al
   rilascio; non oltre l'adesso. **Col mouse**, durante lo zoom trascinare sposta e **Shift+trascina** zooma; senza
   zoom il mouse resta come oggi.
6. **Vista estesa, marker**: un tocco breve mette un marker; massimo per oggetto (`trend_max_markers`, default **2**);
   oltre il massimo sparisce il più vecchio; un tocco su un marker lo toglie; «Pulisci marker» li toglie tutti e i
   numeri ripartono da M1. Nella vista estesa i marker prendono il posto della finestra fissa e del modo ✛ A/B.
7. **Misure**, coppia scelta con «da» e «a» (default gli ultimi due). Per traccia: Δt, i valori ai due marker e Δ;
   min, max, media pesata sul tempo; integrale (W → Wh/kWh, portate «/h», «/min», «/s» → la quantità, altre unità
   «unità·h»); pendenza (Δ all'ora); per le tracce on/off il tempo acceso e le commutazioni. Unità e decimali del tag
   anche nella finestra dei valori.

**Grafico a barre**:
8. **Scala per oggetto**: per serie (come oggi, il default) o comune, con l'asse a numeri tondi automatico.
9. **Griglia**: stile (linee, tratteggio, punti, nessuna), spessore, una linea marcata ogni N, linea dello zero. Poi
   gli stessi campi sul trend.
10. **Due angoli** (0, 45, 90°): nomi sotto le colonne e valori. Un testo non si taglia: ci sta, si accorcia con «…»,
    o non si disegna.
11. **Colori**: il pulsante «Colori automatici» scrive in ogni serie un colore di una tavolozza di 8 tinte provate per
    il contrasto con lo sfondo; due barre vicine mai uguali.
12. **Legenda**: per riga o per colonna; sotto, a destra o sopra; colonne automatiche o da 1 a 6; il valore accanto al
    nome; un tocco su una voce nasconde o mostra la barra; la legenda non schiaccia più le barre.
13. **Extra**: qualità per barra (grigia tratteggiata e «?»), colore per i negativi, binario del fondo scala,
    ordinamento per valore.
14. **Ordine**: prima il trend (sono difetti d'uso), poi le barre, poi la griglia sul trend.
    **Cambiato il 12-12-2026**, dopo T4: il maintainer fa prima le barre («Farei prima la fase B»). L'ordine di oggi è
    **B1-B6, poi T5, poi G1**.
    **Cambiato ancora il 12-12-2026**, dopo B6: T5 va dopo il piano del gauge. Il maintainer: «T5 possiamo rimandarla
    dopo i gauge, lvgl non è urgente». L'ordine di oggi è **G1, poi il [piano del gauge](../archive/2026-12-12-revisione-gauge.md),
    poi T5**. Il piano resta vivo per T5, che è lavoro vero (un ramo).

## Le basi comuni (il modello già in uso nel repo)

La logica pura sta una volta in TS (`sws-editor/src/canvas/`) e una in Rust (`sws-core/src/`), e tutte e due leggono
lo stesso fixture in `tests/fixtures/` (Rust con `include_str!`, come `data_ora.rs:196` e `tubazioni.rs:575`). La
larghezza dei testi entra come funzione, come fa già `trend.rs` (`misura_trend`, `lvgl_render.rs:10372`); nei fixture
una stima fissa (`caratteri × px × 0,6`, quella di `qualityDot.ts`).

| Logica | TS | Rust | Fixture |
|---|---|---|---|
| Gesti e pila delle viste del trend | `canvas/trendGesture.ts` | `sws-core/src/trend_gesture.rs` | `trend-gestures.json` |
| Formato delle misure | `canvas/trendMeasures.ts` | `sws-core/src/trend_measures.rs` | `trend-measures.json` (`format`) |
| Calcolo delle misure | — (server) | `sws-historian` `measures_between()` | `trend-measures.json` (`compute`) |
| Disposizione del grafico a barre | `canvas/barChart/barLayout.ts` | `sws-core/src/bar_layout.rs` | `bar-layout.json` |
| Numeri tondi dell'asse | `canvas/niceTicks.ts` | `sws-core/src/nice_ticks.rs` | `nice-ticks.json` |

**La macchina dei gesti** (uguale sui due motori; 8 px, 500 ms, 10 px di margine del dito):

| Stato | Evento | Dopo |
|---|---|---|
| Fermo | giù | Premuto (dito: lettura in x0) |
| Premuto | si muove > 8 px, senza zoom | Lettura (il mouse: riquadro di zoom, come oggi) |
| Premuto | si muove > 8 px, con zoom | Spostamento (il mouse con Shift: riquadro di zoom) |
| Premuto | fermo per 500 ms | Selezione; sparisce la lettura di passaggio, la finestra fissa resta |
| Lettura | su | finestra fissa all'istante del dito (nella vista estesa no); Fermo |
| Spostamento | su | lo zoom in cima alla pila si sposta, limitato all'adesso, nuova richiesta; Fermo |
| Selezione | su dopo > 8 px | zoom nuovo nella pila (Y solo su scala comune lineare); Fermo |
| Premuto o Selezione | su entro 8 px | tocco, in quest'ordine: voce di legenda → pulsante disegnato → fuori dal grafico niente → vista estesa: marker (toglie se entro 10 px da uno) → entro 10 px dalla finestra: la chiude → altrimenti finestra qui |
| qualunque | annullato | Fermo; uno spostamento a metà si annulla |

La pila: una base (`Live{finestra}` o `Indietro{ms}`) e una lista di zoom. Operazioni: aggiungi, sposta (cambia la
cima), indietro, azzera (torna a Live), ◀/▶ (solo senza zoom), preset (toglie gli zoom). Un caso del fixture:
contesto + eventi → effetti + stato finale.

**Le misure** si calcolano sul server, dai campioni veri dell'intervallo [da, a], non dai dati caricati (i secchi
perdono i bordi e le commutazioni): così i due motori danno gli stessi numeri. Il valore a un marker è quello in
vigore in quell'istante (tenuto fino al campione dopo), come la media dell'historian; un buco dà «—». Un campione Bad
chiude il valore prima e lascia un buco. Una traccia è on/off se tutti i campioni sono `Bool` (senza campioni: il
`data_type` del tag): allora tempo acceso e commutazioni, niente integrale né pendenza. Δt e tempo acceso nello stile
di `fmtOffset` («2h05m», «3d04h»); integrale scalato in modo che 1 ≤ |x| < 1000.

**La disposizione del grafico a barre**, in ordine: ordinamento → scala (per serie, comune, impilata) e tacche →
fascia della legenda con il limite → fascia del titolo Y → fascia delle tacche (mai più stretta di oggi) → fascia dei
nomi (con l'angolo) → margine in alto → area del grafico, barre, binari, posto dei valori, accorciamenti, celle e zone
di tocco della legenda, griglia, zero, soglie. Con i campi assenti e `font_size` 10 il fixture tiene i numeri di oggi.
Numeri tondi: passo (1, 2, 5, 10) × 10ⁿ arrotondato per eccesso, decimali `max(0, −floor(log10 passo))`, testo con
`toFixed`; estremi arrotondati solo se la scala viene dall'unione delle serie o dai valori, `obj.min`/`obj.max`
espliciti restano esatti.

## Le fasi (una sessione e una dev ciascuna, un ramo alla volta da `main`)

Ogni fase chiude con la stessa lista, che qui non si ripete: `types/index.ts`; `synoptic.rs` + `synoptic_schema.rs`;
`model.rs` (`check_lvgl_parity.sh`); `gen_synoptic_schema.py` (`check_synoptic_schema.sh`); `CAMPI_SCALATI` o
`CAMPI_FISSI` in `scalaPagina.ts`; `oggettiNuovi.ts`; `EditorShell.tsx` + `campiPannelloProprieta.json`; `it.json` ed
`en.json`; i gemelli `demo-items-web`/`-lvgl`; il manuale (`05_widget_reference.md`, `08_historian.md`); una
sottopagina del validatore con la sezione «where — objects, action, Correct if»; `CHANGELOG.md`, `NOVITA.yaml` it/en;
`docs/COLLAUDI_IN_SOSPESO.md`; la definition of done; `scripts/build_dev.sh`.

**T1 — Trend: la macchina dei gesti e la finestra fissa** (ramo `feat/trend-pinned-reading`)
- `trendGesture.ts`, `trend_gesture.rs`, `trend-gestures.json`. Sul web la macchina prende il posto di `ditoRef`,
  `tenutaRef` e `handleMouseUp` (`TrendCanvas.tsx:1304-1382`); uno stato `pin` (un istante) con linea e riquadro.
- Su LVGL `Stato.premi/trascina/rilascia` (`trend.rs:326-388`) passano dalla macchina; `Stato.pin`; `disegna_dito`
  (1344) disegna la finestra fissa; `aggiorna_trend` (`lvgl_render.rs:10615`) tiene lo sfondo in cache.
- Fino a T4 la vista estesa usa ancora i cursori A/B.
- Test: il fixture in vitest e in Rust; casi nuovi in `trendTouch.test.tsx`; un test a pixel in `trend.rs`.
- Si prova: tocco ferma, tocco lontano sposta, tocco sulla linea chiude, trascinare legge e resta, tenere e
  trascinare zooma e la finestra resta.

**T2 — Trend: pila degli zoom, indietro, azzera, spostamento** (`feat/trend-view-stack`)
- La pila nel modulo puro, con i suoi casi nel fixture. Sul web un hook `useTrendView` prende il posto di `trendZoom`
  (`SvgCanvas.tsx:4176`), di `offsetMs` e di `customRange` (`TrendExpanded.tsx:100`); ↶ accanto a ⟲.
- Durante lo spostamento il grafico si ridisegna con l'intervallo spostato; la richiesta parte al rilascio.
- LVGL: `Vista` diventa base + lista di zoom; `Pulsante::Indietro` a sinistra di ⟲ (`trend.rs:1777`); durante lo
  spostamento si spostano i pixel dello sfondo in cache, al rilascio il ridisegno pieno. Si misura con
  `tempi::misura` sul WP630 e sul TC620.
- Il manuale `08_historian.md:163` si corregge.
- Si prova: due zoom e due ↶; spostamento che si ferma all'adesso; ◀ ◀, zoom, ⟲: si torna al presente.

**T3 — Trend: le misure sul server, unità nelle letture** (`feat/trend-measures-api`)
- `sws-historian`: `measures_between()` con `tratti` e `VALIDITA_MS`, sui casi `compute` del fixture.
- `sws-web`: `GET /api/history/measures?tags=&from_ms=&to_ms=` nelle due tabelle delle rotte, con l'ancora da
  `ultimo_prima`. Un pannello nuovo con un gateway vecchio riceve 404 e mostra «—».
- `applica_predefiniti_tag` (`synoptic.rs:965`) scrive anche `trend_tags[i].unit`/`decimals` per il pannello, come per
  `pipe_labels`; i due campi nel `TrendTrace` di `model.rs:897` e nel tipo TS.
- `trendMeasures.ts`/`trend_measures.rs` (formato); `api.getHistoryMeasures` in `client.ts`;
  `fetch_history_measures` in `client.rs`.
- La finestra dei valori mostra `valore(decimali) + unità` sui due motori; senza dati del tag resta `fmtValue`.
- Si prova: «21,4 °C» nelle letture; `curl` della rotta sui tag del validatore.
- **Fatto il 12-12-2026** (ramo `feat/trend-measures-api`, host `ufficio`). Le decisioni del maintainer prima del
  codice (11-12-2026, notte): i prefissi k, M, G, T valgono per **tutte** le unità, non solo per l'energia; anche il
  valore attuale in alto a destra (una traccia sola) usa decimali e unità; un campione Uncertain conta come buono;
  il separatore dei decimali resta il punto, come nelle etichette dei tubi. Tre scostamenti dal testo sopra:
  - `fetch_history_measures` in `client.rs` entra con **T5**: il viewer LVGL è un binario, e una funzione non usata è
    un avviso di clippy (`-D warnings`). Il tipo della risposta è già condiviso (`sws_core::trend_measures::Measures`);
  - un runtime più vecchio non risponde 404: legge la rotta come `/api/history/:tag` col tag «measures» e risponde
    `[]`. Il client riconosce i due casi (`api.getHistoryMeasures` → `null`);
  - sotto il minuto le durate sono in secondi («30s»): `fmtOffset` arrotonda 30 s a «1m», e un Δt fra marker vuole i
    secondi. Sopra le 24 h, i giorni («3d04h»).
  I testi delle misure sono già tutti in `measure_texts` / `measureTexts` (una tabella per traccia, con «—» dove
  manca il valore): T4 e T5 li impaginano. Nel validatore c'è `o_p15_trend_one`, un trend a una traccia.

**T4 — Trend: marker e misure sul web** (`feat/trend-markers-web`)
- Campo `trend_max_markers` (assente = 2, `CAMPI_FISSI`), sezione «Marker di misura» del pannello del trend.
- Via il modo ✛ (`TrendExpanded.tsx:109, 303-313`; `TrendCanvas.tsx:449, 673-683, 1110-1181`).
- Vista estesa: tocco = marker, «Pulisci marker», menu «da» e «a», la tabella delle misure sotto il grafico.
- Si prova: 1200 W costanti per 30 min danno 600 Wh; un'onda quadra on/off dà circa il 50 % e le commutazioni giuste;
  una portata in m³/h dà m³.
- **Fatto il 12-12-2026** (ramo `feat/trend-markers-web`, host `ufficio`). Le decisioni del maintainer prima del
  codice: le misure vanno **sempre dal marker prima a quello dopo**, in qualunque ordine li nominano «da» e «a»; la
  tabella mostra **solo le tracce visibili**; `trend_max_markers` accetta **da 2 a 6**. Come è fatto:
  - le regole della lista (numeri, massimo, coppia, pulizia) sono in `canvas/trendMarkers.ts`, sul fixture
    `tests/fixtures/trend-markers.json`: T5 scrive il gemello Rust in `sws-core` e legge lo stesso file. Dopo ogni
    marker nuovo la coppia sono gli ultimi due; togliere un marker della coppia la riporta sugli ultimi due rimasti;
    un massimo più basso (campo cambiato a vista aperta) toglie i più vecchi;
  - la tabella sta in `TrendMeasuresPanel.tsx`, sotto il grafico, al più il 40 % dell'altezza. Una richiesta per
    coppia, con tutti i tag: nascondere una traccia non richiede di nuovo. Le colonne «Acceso» e «Commutazioni» solo
    con una traccia on/off visibile;
  - i colori dei marker (`MARKER_COLOR` ambra per la coppia, `MARKER_OTHER_COLOR` grigio, l'intervallo ombreggiato)
    stanno in `TrendCanvas.tsx`, da riprendere uguali su LVGL;
  - nel validatore una sottopagina nuova, `v_p16` «Trend markers», invece di oggetti su `v_p15` (non c'era posto):
    `p16.power` 1200 W, `p16.pump` booleano calcolato da un'onda quadra (un generatore non scrive un booleano: il tipo
    lo rifiuta), `p16.flow` a triangolo in m³/h.

**T5 — Trend: marker e misure su LVGL** (`feat/trend-markers-lvgl`)
- `trend.rs`: la lista dei marker e la coppia in `Stato`; `Pulsante::PulisciMarker`, `Da`, `A`. Su LVGL non ci sono
  menu: «da» e «a» sono pulsanti che passano al marker dopo a ogni tocco (ripiego dichiarato).
- Le misure in una fascia in basso nello schermo intero; il grafico si accorcia, le colonne calano con la larghezza.
- `client.rs`: `TrendFeed` ha la richiesta e la risposta delle misure, servite dal poller che c'è.
- Si prova: sul pannello, a schermo intero, la stessa coppia di marker dà gli stessi numeri del web.
- **Fatto il 13-12-2026** (ramo `feat/trend-markers-lvgl`, sessione B su `ut1-HP-EliteBook-850-G6`). Le decisioni del
  maintainer prima del codice: la fascia delle misure compare **dal primo marker** (senza marker il grafico resta alto
  come prima); le colonne calano **per priorità** (restano Traccia, Δ, Media, Integrale e, con una traccia on/off,
  Acceso e Commutazioni; escono prima Pendenza, poi i valori ai marker, poi min e max). Come è fatto:
  - le regole in `sws-core/src/trend_markers.rs`, sullo stesso fixture del web, più `cycle` per i pulsanti «da» e «a»;
  - a schermo intero il contesto del gesto ha `markers_mode`: un tocco è un marker, non la finestra dei valori.
    Tornando al riquadro i marker spariscono, come chiudendo la vista estesa del web;
  - la richiesta delle misure sta nel poller del trend (`TrendFeed::measures_request` / `measures_answer`);
  - scostamento dal testo: l'aiuto senza marker sta in cima al grafico, non fra i pulsanti in basso. In basso, a schermo
    intero, le etichette del tempo stanno già sotto i preset e sotto ◀ ▶. È un difetto di prima: B lo ha segnalato al
    maintainer il 13-12-2026.
  - istantanee LVGL in `sws/tmp/trend-markers/` (1280×800).

**B1 — Barre: una disposizione per i due motori, senza campi nuovi** (`feat/bar-layout`)
- La geometria di `SvgCanvas.tsx:6246-6494` passa in `canvas/barChart/BarChart.tsx` + `barLayout.ts`;
  `bar_layout.rs` in `sws-core`; `barre.rs` legge la disposizione; via `centro_titolo` (445-456).
- Le fasce seguono le formule che LVGL usa già (`18+corpo`, `25+minore`, `minore+4`): a `font_size` 10 sono i numeri
  di oggi del web. Il plx800 (font 13,5) si sposta di circa 3,5 px nell'IDE e diventa uguale al pannello.
- Test: i casi «oggi» del fixture; `barLayout.test.ts`; i test Rust; quelli di `barre.rs` restano verdi.
- Si prova: «Grafici e tabelle» dei gemelli, la CPU di tc620 e plx800, nell'IDE e sul pannello. Validatore: la pagina
  nuova del grafico a barre, font 10 e 14 accanto.

- **Fatto il 12-12-2026** (ramo `feat/bar-layout`, host `ufficio`), prima di T5 per scelta del maintainer. Come è
  fatto, e i due scostamenti dal testo sopra:
  - la disposizione dà, per ogni barra, il rettangolo, il raggio, il valore e il nome (un testo dice il suo ruolo:
    valore, sulla barra, nome, tacca, legenda; il ruolo dà il colore). Le coordinate sono relative all'angolo
    dell'oggetto; la `y` di un testo è la linea di base, e `barre.rs` aggiunge i suoi 2 px come prima;
  - il componente si chiama `BarChartContent` e disegna solo l'interno: cornice, selezione e mouse restano in
    `SvgCanvas.tsx`;
  - `centro_titolo` resta come funzione di `barre.rs`, ma legge la disposizione (dà `None` senza titolo): non ha più
    formule sue;
  - prima del refactoring una fotografia del markup web e dei pixel LVGL su nove casi (in `tmp/b1-snap/`, non nel
    repo): dopo, col corpo 10, il web è identico e LVGL anche nei pixel; cambiano solo i corpi 13,5 e 14, come atteso.

**B2 — Barre: testi mai tagliati e piccoli difetti, senza campi nuovi** (`fix/bar-labels`)
- Valori: sopra la barra, poi dentro la punta (`#0f172a`), altrimenti niente; mai un numero accorciato. Segmenti
  impilati: misura vera al posto di `segH>12`/`segW>26`.
- Nomi accorciati con «…» alla larghezza della colonna; in orizzontale la colonna dei nomi è `max(42, il più largo+6)`,
  al più il 40 % della larghezza.
- Titolo Y con la sua fascia; in orizzontale le tacche hanno il loro posto in basso.
- Legenda al più il 35 % dell'altezza; nomi con «…»; quello che non ci sta diventa una voce «+k».
- Pannello: le caselle leggono `obj[k] !== false`; `warn_low`/`alarm_low`; la creazione non scrive più `min`/`max`.
- Manuale riscritto (`bar_gap` è una frazione; default 0..100; `bar_mode`, `bar_ticks`, `bar_show_legend`).
- Si prova: nomi lunghi, 17 serie, una barra al 100 %, il titolo Y con le tacche.

- **Fatto il 12-12-2026** (ramo `fix/bar-labels`, host `ufficio`). Come è fatto, e gli scostamenti dal testo sopra:
  - la misura entra come funzione (`barLayout(c, measure)`, `layout(c, measure)`): il browser misura con un canvas e il
    font della pagina (`canvas/textWidth.ts`, `measureSynopticText`), il pannello con `misura_trend` (`misura_barre`
    in `lvgl_render.rs`); i casi condivisi con la stima 0,6 × corpo per carattere. Un nome può accorciarsi a una
    lettera diversa sui due motori: le foto della pagina nuova `v_p18` lo mostrano («Photovolt…» sul web,
    «Photovol…» sul pannello);
  - l'ingresso ha `yTitle` (il testo) al posto di `hasYTitle`, e l'uscita il testo del titolo già accorciato:
    `centro_titolo` restituisce anche il testo; la legenda ha `legendMore` («+k») e una voce può restare senza testo;
  - un valore negativo su una scala che parte da 0 ha una barra senza lunghezza: il valore va dall'altra parte dello
    zero invece di sparire (aggiunta, il testo sopra non lo diceva);
  - sul web il testo sulla barra non è più in grassetto: il pannello non lo è, e la misura è col peso normale;
  - fra il corpo del testo e la sua linea di base: 0,8 sopra, 0,2 sotto, centro a 0,4 (col corpo 10 sono i 4 e gli
    11 px di prima); col corpo 10 la legenda resta com'era, con un corpo più grande il quadratino scende a metà riga;
  - la fascia del titolo è larga corpo + 4 px, a sinistra di tutto (anche in orizzontale, prima della colonna dei
    nomi);
  - le stesse posizioni per il resto: col corpo 10 e senza titolo Y i casi di B1 non cambiano, salvo i valori delle
    barre quasi piene (ora sopra, nella fascia alta) e le tacche orizzontali (la loro fascia sotto);
  - nel validatore una sottopagina nuova, `v_p18` «Bar chart texts», invece di oggetti su `v_p17` (non c'era posto).

**B3 — Barre: scala comune, asse tondo, griglia** (`feat/bar-scale-grid`)
- Campi (assenti = l'aspetto di oggi): `bar_scale` `per_series`|`shared`; `grid_style` `lines`|`dashed`|`dots`|`none`;
  `grid_line_width` (px, 1, `CAMPI_SCALATI`); `grid_major_every` (1, `CAMPI_FISSI`: le tacche sono le linee marcate,
  N−1 linee sottili fra due tacche, `grid_color` al 50 %); `zero_line` (vero).
- `axis_color` colora i numeri delle tacche (il loro colore di oggi), `grid_color` la griglia; le linee degli assi
  restano `#334155`. Le coppie `bar_chart`/`axis_color` e `grid_color` entrano nella lista LVGL di
  `colori-predefiniti.json` e in `TABELLA` (`lvgl_render.rs:4199`).
- Scala comune: `obj.min`/`obj.max` se ci sono, poi l'unione dei min/max delle serie, poi i valori. `bar_ticks` è il
  numero di tacche desiderato (assente = automatico). L'impilata ha l'asse tondo solo con `bar_scale: shared`.
- Pannello: sezione «Scala» (per serie o comune; min/max dell'oggetto con comune e impilata, delle serie con per
  serie); sezione «Griglia», spenta con la scala per serie e un testo che dice perché.
- Test: `nice-ticks.json` nei due linguaggi; casi di disposizione; un test a pixel per i punti.
- Si prova: le stesse serie per serie e comuni; i quattro stili di griglia; la linea marcata ogni N.
- **Fatto il 12-12-2026** (ramo `feat/bar-scale-grid`, host `ufficio`). Le scelte del maintainer dello stesso giorno:
  senza `bar_ticks` le tacche vengono dalla lunghezza dell'asse (circa una ogni quattro righe di testo, 40 px col
  corpo 10, da 3 a 11); con `min`/`max` espliciti le tacche stanno solo sui numeri tondi e gli estremi non tondi
  restano senza numero; nell'unione una serie senza `min`/`max` conta come 0..100; un grafico nuovo resta per serie.
  Gli scostamenti dal testo sopra:
  - il passo è 1, 2, **2,5** o 5 × 10ⁿ, non 1, 2, 5: con 1, 2, 5 la scala 0..100 con 5 tacche dava solo 0, 50, 100.
    I decimali sono `max(0, extra − esponente)`, con extra = 1 per il 2,5 (25 → 0 decimali, 0,25 → 2);
  - senza `min`/`max` nelle serie la scala comune comprende sempre lo zero, come l'impilata;
  - il `min`/`max` delle serie resta nel pannello con le barre affiancate anche con la scala comune: entra
    nell'unione, e nasconderlo lascerebbe un campo invisibile che cambia l'asse. Il testo sopra la lista delle serie
    cambia con la scala;
  - la «Griglia» è un blocco della sezione «Stile», non una sezione nuova: le sezioni sono un elenco comune a tutti i
    tipi. Il blocco è attivo con la scala comune o con le barre impilate (lì la scala è una sola anche per serie);
  - le linee degli assi stanno ora sopra la griglia, sui due motori: prima la linea della tacca a 0 copriva l'asse in
    basso. È l'unico cambio visibile sui grafici di prima con le tacche;
  - `bar_ticks` passa dalla sezione «Stile» alla sezione «Scala», accanto alla scelta della scala;
  - nel validatore la sottopagina `v_p19` «Bar chart scale and grid», sette controlli.

**B4 — Barre: gli angoli dei nomi e dei valori** (`feat/bar-label-angles`)
- `bar_label_angle`, `bar_value_angle`: 0|45|90, assente 0, `CAMPI_FISSI`; solo in verticale.
- La fascia dei nomi cresce a `min(w·sinθ + px·cosθ + 8, 40 % h)`; l'accorciamento segue la direzione ruotata.
- Web: `rotate(-θ)` attorno all'ancora, `textAnchor="end"`. LVGL: un angolo in `trend::Testo`, `scrivi_testi`
  (`lvgl_render.rs:10392`) usa `transform_angle` e lo rimette a 0 quando riusa un'etichetta; il canvas delle barre
  non scorre; a un cambio di valore si ridisegna solo l'area delle barre. Si misura `tempi::misura("canvas.barre")`.
- Si prova: 12 nomi lunghi a 0, 45 e 90°.
- **Le scelte del maintainer** (12-12-2026, prima del codice):
  - i valori non hanno un angolo. Hanno una spunta, «Valori in verticale» (`bar_values_vertical`, assente = falso),
    che li mette a 90°. Vale per le barre affiancate e per i segmenti dell'impilata. A 45° un valore «non ha molto
    senso». I nomi tengono l'angolo 0, 45 o 90°;
  - la fascia sopra il grafico resta fissa. Un valore in verticale va sopra la barra se ci sta, poi dentro la punta,
    altrimenti niente: la regola di B2, con la misura del testo ruotato;
  - un nome ruotato non esce dalla cornice e si accorcia con «…». Se le colonne sono troppo strette, i nomi ruotati si
    sovrappongono, e allora non si disegnano;
  - in orizzontale i due campi sono spenti nel pannello, con un testo che dice perché.
- **Fatto il 12-12-2026** (ramo `feat/bar-label-angles`, host `ufficio`). Come è fatto, e gli scostamenti dal testo
  sopra:
  - un testo ruotato arriva dalla disposizione come il suo centro con l'angolo, non come l'ancora con
    `textAnchor="end"`: il web lo gira come il titolo Y, LVGL col perno al centro dell'etichetta;
  - le barre impilate non hanno nomi sotto la colonna (sono nella legenda): l'angolo dei nomi non vale lì, e nel
    pannello è grigio con un testo;
  - un limite noto: con le colonne troppo strette i nomi ruotati non si disegnano, ma la loro fascia resta. La
    larghezza delle colonne dipende dalle tacche, che dipendono dalla fascia;
  - LVGL: le etichette sono `FLOATING` (un nome a 90° sul bordo allargava il canvas, e l'immagine si ripeteva), e un
    cambio di valore ridisegna solo il rettangolo dei pixel cambiati. Non è misurato sul pannello: è la voce B4-5 del
    collaudo;
  - la pagina `v_p20` del validatore, fotografata col runtime di prova: web e LVGL danno gli stessi testi.

**B5 — Barre: la legenda** (`feat/bar-legend`)
- `bar_legend_position` `bottom`|`right`|`top`; `bar_legend_order` `rows`|`columns`; `bar_legend_columns` (0 =
  automatico, 1-6; assente = 2 sotto e sopra, 1 a destra); `bar_legend_values` (falso).
- Tocco su una voce (solo a runtime, non si salva): sul web `onClick` in visualizzazione; su LVGL il canvas diventa
  cliccabile con una coda dei tocchi come `CodaTocchi`, zone dalla disposizione, l'insieme nascosto in `BarreVive`; lo
  scorrimento delle pagine resta. Una barra nascosta tiene il suo posto, la voce diventa grigia; nell'impilata il
  segmento nascosto esce dal totale.
- Si prova: 8 serie in ogni posizione e ordine, coi valori, poi i tocchi.
- **Fatto il 12-12-2026** (ramo `feat/bar-legend`, host `ufficio`). Come è fatto, e gli scostamenti dal testo sopra:
  - colonne automatiche: sotto e sopra quante ne stanno nella larghezza, al più 6 e al più le serie; a destra quante
    servono per far stare le voci in altezza, entro il 40 % della larghezza. La voce è larga quanto il nome più lungo,
    più il valore più largo se c'è;
  - a destra la legenda comincia all'altezza del grafico; sopra, il grafico e la fascia dei valori scendono sotto la
    legenda. Il limite del 35 % dell'altezza e la voce «+k» di B2 restano per sotto e sopra;
  - il valore ha la precedenza sul nome: non si accorcia mai, e se non ci sta non si disegna;
  - nell'orizzontale con la legenda a destra, i valori dopo la punta e l'ultimo numero dell'asse si fermavano al
    riquadro, sotto la legenda: ora si fermano alla legenda (visto nell'istantanea LVGL);
  - LVGL: il canvas diventa cliccabile solo con la legenda, e prende `LV_EVENT_SHORT_CLICKED`, che LVGL non manda dopo
    uno scorrimento: la pagina scorre ancora. La coda dei tocchi si svuota a ogni fotogramma, con la stessa
    disposizione del disegno;
  - una serie nascosta vale 0 per i totali, per la scala presa dai valori e per l'impilata; la voce resta grigia col
    suo valore;
  - la pagina `v_p21` del validatore, fotografata col runtime di prova prima e dopo i tocchi (`--tocca` sul viewer
    LVGL): web e LVGL danno la stessa legenda.

**B6 — Barre: colori e qualità per barra** (`feat/bar-colors-quality`)
- «Colori automatici» (solo editor): la tavolozza chiara o scura secondo la luminanza di `bg_color` (gli aiuti di
  `theme.ts:165/191`), ripetuta oltre 8 serie. Chiara `#257de0 #f47230 #00b894 #f2a600 #ee7fac #008a17 #6a4ce2
  #ec4647`; scura `#338ced #e76624 #00a888 #d28e05 #e24d8b #0aac23 #9887ef #eb6263`. `PALETTE` resta com'è.
- Qualità: `bad_value_style` (assente = acceso) e `stale_after_s`; una barra Bad, mai ricevuta (`maiRicevuto`) o
  vecchia è grigia tratteggiata alta quanto il binario, con «?» al posto del valore.
- `bar_series[i].negative_color` (assente = `color`); `bar_track` (falso; il colore della serie al 15 % da min a max);
  `bar_sort` `none`|`desc`|`asc` (solo affiancate; la legenda tiene l'ordine dichiarato).
- Si prova: un tag Bad, una serie negativa, l'ordinamento, i colori automatici su sfondo chiaro e scuro.
- **Le scelte del maintainer** (12-12-2026, prima del codice):
  - impilata: un segmento Bad, mai ricevuto o vecchio non si disegna, come una serie nascosta; il totale sopra la
    colonna diventa «?», perché non è più vero; la voce della legenda ha «?»;
  - `bar_sort` ordina sulla lunghezza disegnata (con la scala comune è lo stesso che il valore). Le barre Bad vanno in
    fondo; una serie nascosta tiene il posto del suo valore vero, così un tocco sulla legenda non riordina;
  - `bar_track` vale solo per le affiancate, come `bar_sort`: nelle impilate il campo è grigio nel pannello, con un
    testo che dice perché.
- **Fatto il 12-12-2026** (ramo `feat/bar-colors-quality`, host `ufficio`). Come è fatto, e gli scostamenti dal testo
  sopra:
  - il «?» di una barra senza valore si vede anche con `bar_show_values` spento: è il segno Bad dell'oggetto, che si
    toglie solo con `bad_value_style: none`;
  - la sezione «Indicatore qualità» c'era solo con il tag di stato: ora c'è anche per il grafico a barre, con il segno
    Bad e «Stale dopo» (una sezione per dato); il pallino di qualità resta legato al tag di stato;
  - un orario 0 vale «non si sa» e non «vecchio» anche sul web, come `stantio` di LVGL: prima, con `stale_after_s`, il
    web e il pannello davano risposte diverse per un tag senza orario;
  - la tavolozza si sceglie con `readableOn` (il contrasto WCAG) sullo sfondo del grafico, poi sul suo valore
    predefinito, poi sullo sfondo della pagina;
  - **un limite visto nel validatore**: su uno sfondo chiaro i testi del grafico (valori, nomi, legenda) hanno i colori
    fissi pensati per lo sfondo scuro, e si leggono male. Il grafico `o_p22_auto` ha valori e nomi spenti per questo.
    Non è di B6: è un'osservazione in coda per il maintainer;
  - l'istantanea LVGL ha il tempo simulato e il poller rimette i valori del runtime: per provare «Write 150 W» il web
    ha premuto il pulsante ogni 2 s mentre il viewer fotografava.

**G1 — Trend: la griglia delle barre** (`feat/trend-grid`)
- `grid_style`, `grid_line_width`, `grid_major_every`, `zero_line` anche sul trend, con `niceTicks` al posto delle 4
  divisioni fisse (`TrendCanvas.tsx:873-909`, `trend.rs:1045-1095`). Assenti = l'aspetto di oggi.
- **Le scelte del maintainer** (12-12-2026): i numeri dell'asse Y sono **sempre** tondi (cambiano tutti i trend senza
  toccare i file); l'asse del tempo **resta a 4 divisioni** (stile, spessore e linee marcate valgono anche per le
  linee verticali); `zero_line` è **spenta se manca** (sulle barre resta accesa).
- **Fatto il 12-12-2026** (ramo `feat/trend-grid`, host `ufficio`). Un modulo comune: `canvas/trendGrid.ts` e
  `sws-core/src/trend_grid.rs`, fixture `tests/fixtures/trend-grid.json` (18 casi e 3 scale proprie), rigenerato con
  `SWS_RIGENERA_TREND_GRID=1 pnpm exec vitest run tests/trendGrid.test.ts`. Le regole scelte in sessione:
  - circa 5 numeri (`niceAxis(lo, hi, 5, …)`), come i 5 di prima; 0..250 dà 0, 100, 200, 300, perché il passo 50
    darebbe 6 numeri;
  - una scala dai valori si allarga al passo, una scala fissa o uno zoom Y tengono gli estremi; la mappa delle tracce
    e l'inversione dello zoom usano la scala allargata;
  - una traccia con `own_scale` ha i suoi numeri tondi alle loro altezze: non sono più allineati alle linee della
    scala condivisa;
  - senza tracce sulla scala condivisa le linee orizzontali restano a 4 divisioni; la scala logaritmica tiene le 4
    divisioni e i numeri di prima;
  - la linea dello zero ha il colore delle linee d'asse del grafico a barre (`#334155`), solo con lo zero dentro la
    scala;
  - il numero più alto porta l'unità, come prima.
  Validatore `v_p23` «Trend grid», istantanee web e LVGL in `tmp/g1-shots/`.

## Compatibilità

- **Nessun file cambia da solo.** I campi nuovi assenti danno l'aspetto di oggi. Niente regole `valore` nuove in
  `predefiniti-campi.json` per i booleani e gli elenchi: si scriverebbero in ogni grafico all'apertura.
- **Comportamenti che cambiano senza toccare i file**: i gesti del trend; ⟲ che azzera anche ◀/▶; la vista estesa con i
  marker al posto di ✛; le unità nelle letture; le barre Bad o mai ricevute tratteggiate invece che a 0 (nel cloud,
  che non raggiunge il broker di casa, le barre della pagina Energy diventano tutte «?»: è il dato vero).
- **CasaDomotica**: nessun adeguamento obbligatorio. A fine B6 la sessione propone per la pagina Energy, solo col sì
  del maintainer e con la copia di sicurezza: `bar_scale: shared`, la legenda a destra per colonne, i colori
  automatici, il colore dei negativi per Rete e Batteria.
- **Template**: `demo-items-*` (`o_bar`), `tc620-sistema` CPU, `plx800-io` CPU restano uguali (il plx800 si allinea al
  pannello, B1). Circa 25 trend nei template: cambiano solo i comportamenti.

## Verifica

1. Per ogni fase: `cargo check`, `pnpm build`, `./scripts/check_static.sh`, `cargo test` (con `-p sws-core
   -p sws-lvgl-viewer`, e `-p sws-historian -p sws-web` in T3), `pnpm exec vitest run`: verdi.
2. Il fixture condiviso della fase passa in vitest e in Rust con gli stessi casi.
3. La prova locale con `./scripts/start_editor_develop.sh` e il validatore; l'istantanea LVGL (`docs/HOWTO.md` §6) per
   il confronto coi pixel del web.
4. La dev con `scripts/build_dev.sh`, poi il collaudo con `/test-changes`: per il trend sul TC620 col dito (web) e su
   un pannello LVGL; per le barre sulla pagina del validatore. Le prestazioni LVGL (T2, B4) con `tempi::misura`.

## Prima del primo ramo (fatto il 10-12-2026, sera)

1. `./scripts/session_start.sh`, poi `main` in avanti veloce da `599029b8` a `6c7c570d` (10 commit dell'ufficio).
2. Il maintainer aveva scelto di chiudere prima il ramo dei token (`feat/canvas-tokens`, fase 2b), per la regola «un
   ramo alla volta». **Era già chiuso**: in ufficio la fase 2b è entrata in `main` come `07cf21ed` e la fase 2c come
   `494c9b41`, collaudate. Il codice del ramo locale ha lo stesso patch-id di `07cf21ed`: i due rami locali
   (`feat/canvas-tokens` e la copia `wip/ufficio-2026-12-10-canvas-tokens`) sono stati eliminati. La copia `wip/` su
   origin resta finché il maintainer non dice di toglierla.
3. Questo piano e la sua riga in `docs/plans/README.md`, commit meta su `main`.
4. Il prossimo passo è T1.
