# Il gauge: una base comune per i due motori, i difetti, i parametri di disegno e quattro stili nuovi

**Fatto, archiviato il 13-12-2026.** Le cinque fasi sono nella dev.49. Il collaudo sul TC620 e nell'IDE del cloud,
il 13-12-2026, ha passato GA1…GA5: web e LVGL uguali. Restano in `docs/COLLAUDI_IN_SOSPESO.md` GA1-7 e la parte LVGL
di GA1-8. Il lavoro dopo (preset, accento, font) sta nel piano `2026-12-13-gauge-anteprime-e-preset.md`.

**Piano d'esecuzione, approvato il 12-12-2026.** Nato da `/revisione-oggetto gauge`. La tavola con le istantanee di
oggi, l'anatomia, la matrice stili × stati × sfondo e le misure piccole di casa è in
[`allegati/2026-12-12-revisione-gauge/tavola.html`](allegati/2026-12-12-revisione-gauge/tavola.html). La scheda
dell'oggetto, con i fatti misurati, è `.claude/skills/revisione-oggetto/schede/gauge.md`.

## Context

Il maintainer, 12-12-2026, dopo la fase B4 del grafico a barre: «apriamo un plan per migliorare l'oggetto gauge che
ora è molto primitivo. Tra l'altro vorrei avere più stili grafici da selezionare». E poco dopo: «Vorrei anche più
controllo da ide dei parametri disegno come per esempio lo spessore dell'arco del gauge».

Oggi il gauge è diverso sui due motori. Il web lo disegna inline in `SvgCanvas.tsx` (circa 140 righe). LVGL usa
`lv_meter`, che lavora a numeri interi e ha un'altra geometria. Quasi ogni misura del disegno è fissa: l'arco di
10 px, il fondo scala `#334155`, la lancetta di 2 px, il perno di 6 px.

## Il punto di partenza misurato (12-12-2026)

**Web** (`SvgCanvas.tsx:5536-5677`):
- centro a 0,62 dell'altezza, raggio `R = min(0,38·w, 0,52·h)`; arco di fondo `#334155` e arco del valore di 10 px,
  estremi tondi; zone a opacità 0,55 fra i due;
- tacche numerate: `gauge_ticks` tacche equidistanti da `R−7` a `R+1`, `#64748b`, 1 px; numeri a `R+13`, con
  `toFixed(1)` se non interi, quindi non tondi; senza tacche, min e max sotto le estremità;
- tacche delle soglie di 2 px (gialle e rosse); setpoint come segmento da `R−12` a `R+6`, 2,5 px;
- lancetta di 2 px da 0,12·R dietro il centro a 0,82·R; perno di raggio 6 con un foro di 3 `#0f172a`;
- valore a `cy + 0,35·R`, unità sotto, etichetta in alto; un valore non numerico stampa «NaN»; un tag mai ricevuto
  mostra il minimo come se fosse un dato vero.

**LVGL** (`render_gauge`, `lvgl_render.rs:8235`; `angoli_gauge`, 8557; l'aggiornamento in `LiveKind::Gauge`, 20043):
- `lv_meter` arrotonda scala, valore, zone e setpoint: un gauge 49–51 Hz (`homeassistant-pro`, `pro3_rete_hz_g`)
  muove la lancetta solo su 49, 50 o 51;
- il quadrante è un quadrato di lato `min(w, h)` centrato nel riquadro: geometria diversa dal web;
- `show_value: false` non toglie il valore; le tacche delle soglie non ci sono; le zone sono a opacità piena; valore e
  unità sono grigi `#94a3b8` fissi (`color` non li tocca); `bg_color` non si disegna (visto nell'istantanea); il
  setpoint è una linea lunga dal centro; la lancetta è di 3 px; `transition_duration_ms` non c'è.

**Altro**: il manuale (`05_widget_reference.md`, «Gauge») dice «a semicerchio» (è 270°) e cita un campo `format` che
il gauge non legge. Il colore dell'arco (`fill`) non ha un campo con il suo nome nel pannello.

**Uso**: 41 gauge in 19 template, circa 20 in CasaDomotica (pagine Energy e Garage, da 70 a 100 px, potenze in W).
**Nessun** gauge, né nei template né in CasaDomotica, usa `gauge_ticks`, `gauge_zones` o `gauge_sp_tag`.

## Le decisioni del maintainer (12-12-2026)

1. **Uso**: domotica e impianti alla pari.
2. **Stili**: oltre al **classico** di oggi, che resta il default: **arco** (domotica), **strumento** (quadrante),
   **ISA** (piatto, ISA-101), **anello** (360°).
3. **LVGL**: un canvas con una geometria comune TS + Rust e un fixture, come il grafico a barre. `lv_meter` se ne va.
4. **I difetti** sono la prima fase di questo piano, non un ramo a parte.
5. **Parametri di disegno** nel pannello, in quattro gruppi: arco, lancetta, tacche e numeri, quadrante e testi.
6. **Lo stile dà il default.** Un parametro assente prende il valore dello stile, e il pannello lo mostra in grigio.
   Cambiare stile non riscrive niente nel file. È il modello dello slider (`aspettoStile`, `EditorShell.tsx:4386`).
7. **Tacche**: `gauge_ticks` resta «quante tacche, circa», e i valori diventano **tondi** (`niceTicks`, come
   `bar_ticks`). Le minori sono un numero fra due maggiori.
8. **Misure piccole**: il disegno **si adatta da solo**. Un testo che non ci sta non si disegna (la regola del grafico a
   barre); sotto i 120 px di lato spariscono le tacche minori e i numeri.
9. **Pannello**: **una sezione per parte** (Stile · Arco · Lancetta · Tacche e numeri · Quadrante · Testo · Scala ·
   Stati). Ogni parte tiene i suoi colori e le sue misure. Le sezioni che lo stile non usa si nascondono.
10. **Animazione su LVGL**: con `transition_duration_ms > 0` la lancetta scorre anche sul pannello.
11. **Gli altri oggetti**: lo stesso controllo dei parametri di disegno va in un **seme a parte**
    ([parametri di disegno degli oggetti](../plans/semi/2026-12-12-parametri-di-disegno-degli-oggetti.md)).

## La base comune

La logica pura sta una volta in TS e una in Rust, e tutte e due leggono lo stesso fixture, come per il grafico a barre:

| Logica | TS | Rust | Fixture |
|---|---|---|---|
| Disposizione del gauge | `canvas/gauge/gaugeLayout.ts` | `sws-core/src/gauge_layout.rs` | `tests/fixtures/gauge-layout.json` |
| Default per stile | `canvas/gauge/gaugeStyle.ts` | `sws-core/src/gauge_style.rs` | lo stesso fixture (`styles`) |
| Numeri tondi | `canvas/niceTicks.ts` (c'è) | `sws-core/src/nice_ticks.rs` (c'è) | `nice-ticks.json` (c'è) |

**La disposizione** riceve l'oggetto, il valore, il setpoint e una funzione per la larghezza dei testi (nel fixture la
stima `caratteri × px × 0,6`). Dà, in ordine di disegno: riquadro, quadrante e cornice, fondo scala, zone, fasce delle
soglie, arco del valore, tacche maggiori e minori, numeri, tacche delle soglie, setpoint, lancetta, perno, valore,
unità, etichetta, segno di fuori scala, segno di avviso. Ogni parte ha le sue coordinate, il colore e lo spessore. Il
web la disegna in SVG (`canvas/gauge/Gauge.tsx`), LVGL su un canvas con tiny-skia e i testi come etichette.

Si rigenera con `SWS_RIGENERA_GAUGE_LAYOUT=1 pnpm exec vitest run tests/gaugeLayout.test.ts`.

**Il valore assente**: un tag mai ricevuto o un valore non numerico danno «?» al posto del valore, come la barra del
grafico a barre (B6), senza arco del valore e senza lancetta. Un valore con qualità Bad resta disegnato: lo grigia
l'effetto generico (`bad_value_style`), come oggi.

**Il fuori scala**: sopra `max` o sotto `min` l'arco è pieno (o vuoto), il valore mostra il numero vero, e un piccolo
triangolo pieno sta fuori dall'arco all'estremità superata, mai sopra la lancetta.

## I campi nuovi e il default per stile

Ogni campo nuovo, assente, prende il default dello stile. **Il classico, senza campi, è il web di oggi**, al pixel: il
fixture tiene i casi «oggi» con i numeri della sezione misurata. I campi in px stanno in `CAMPI_SCALATI`, gli altri in
`CAMPI_FISSI` (`sws-editor/src/scala/scalaPagina.ts`). I colori nuovi stanno in `colori-predefiniti.json` **senza
valore** (il default viene dallo stile): così la creazione non li scrive, e cambiare stile cambia anche loro.

| Sezione | Campo | Tipo | Classico (assente) |
|---|---|---|---|
| Stile | `gauge_style` | `classic` \| `arc` \| `ring` \| `instrument` \| `isa` | `classic` |
| Arco | `gauge_start_angle`, `gauge_end_angle` (ci sono) | gradi | −135, 135 |
| Arco | `gauge_track_thickness` | px | 10 |
| Arco | `gauge_track_cap` | `round` \| `flat` | `round` |
| Arco | `gauge_track_color` | colore | `#334155` |
| Arco | `fill` (c'è), nel pannello «Colore dell'arco» | colore | `#22c55e` |
| Arco | `gauge_zone_opacity` | 0-100 | 55 |
| Lancetta | `gauge_needle_shape` | `line` \| `tapered` \| `triangle` \| `none` | `line` |
| Lancetta | `gauge_needle_width` | px | 2 |
| Lancetta | `gauge_needle_length` | % del raggio | 82 |
| Lancetta | `gauge_hub_size` | px (raggio; 0 = niente) | 6 |
| Lancetta | `stroke` (c'è), nel pannello «Colore della lancetta» | colore | `#e2e8f0` |
| Tacche e numeri | `gauge_ticks` (c'è) | numero, circa | 0: solo min e max |
| Tacche e numeri | `gauge_minor_ticks` | numero fra due maggiori | 0 |
| Tacche e numeri | `gauge_tick_length` | px (le minori a metà) | 8 |
| Tacche e numeri | `gauge_tick_width` | px | 1 |
| Tacche e numeri | `gauge_tick_color` | colore | `#64748b` |
| Tacche e numeri | `gauge_tick_labels` | vero/falso | vero |
| Quadrante | `gauge_dial_color` | colore | nessuno |
| Quadrante | `gauge_bezel_color` | colore | nessuno |
| Quadrante | `gauge_bezel_width` | px | 0 |
| Testo | `gauge_value_position` | `below` \| `center` | `below` (`cy + 0,35·R`) |
| Testo | `gauge_label_position` | `top` \| `bottom` | `top` |

I corpi dei testi non cambiano: valore, unità ed etichetta hanno il loro campo; i numeri delle tacche seguono
l'etichetta (regola «un campo per testo» del 25-10-2026). I valori dei campi nuovi sono in inglese (regola del codice
del 13-11-2026); quelli dello slider (`sotto`, `sopra`, `classico`…) restano com'erano finché un commit `refactor(en)`
non li traduce. Il nome dello stile ISA è `isa`, come in `slider_style`.

**Il default dei campi per gli stili nuovi** (R è il raggio; «auto» segue la luminanza dello sfondo della pagina, con
le coppie scuro/chiaro della tavola):

| Campo | Arco | Anello | Strumento | ISA |
|---|---|---|---|---|
| angoli | −120, 120 | 0, 360 | −135, 135 | −135, 135 |
| `gauge_track_thickness` | 0,24·R | 0,2·R | 0,07·R (le fasce delle soglie) | 2 |
| `gauge_track_cap` | `round` | `flat` | `flat` | `flat` |
| `gauge_track_color` | auto `#1e293b` / `#cbd5e1` | come l'arco | — | auto `#64748b` / `#9ca3af` |
| `gauge_needle_shape` | `none` | `none` | `tapered`, con la coda | `triangle`, fuori dall'arco |
| `gauge_needle_length` | — | — | 86 | — |
| `gauge_hub_size` | 0 | 0 | 0,08·R | 0 |
| `gauge_minor_ticks` | 0 | 0 | 4 (1 se il passo è 2·10ⁿ) | 0 |
| `gauge_tick_color` | auto `#94a3b8` / `#475569` | come l'arco | come l'arco | come l'arco |
| `gauge_dial_color` | — | — | auto `#1e293b` / `#ffffff` | — |
| `gauge_bezel_color`, `_width` | — | — | auto `#64748b` / `#94a3b8`, 2 | — |
| `gauge_value_position` | `center` | `center` | `below`, in una finestra | `center` |
| `gauge_label_position` | `bottom` | `bottom` | `bottom` | `bottom` |

**Il significato non è solo nel colore** (ISA-101): negli stili nuovi, in avviso e in allarme, accanto al valore c'è un
triangolo con «!» del colore della soglia. Nello stile ISA il riquadro del valore è contornato in avviso e pieno in
allarme; nello strumento la finestra del valore prende il contorno del colore della soglia.

## Le fasi (una sessione e una dev ciascuna, un ramo alla volta da `main`)

Ogni fase chiude con la stessa lista, che qui non si ripete: `types/index.ts`; `synoptic.rs` + `synoptic_schema.rs`;
`model.rs` (`check_lvgl_parity.sh`); `gen_synoptic_schema.py` (`check_synoptic_schema.sh`); `CAMPI_SCALATI` o
`CAMPI_FISSI` in `scalaPagina.ts`; `colori-predefiniti.json` e le copie (`check_colori.sh`); `oggettiNuovi.ts`;
`EditorShell.tsx` + `campiPannelloProprieta.json`; `it.json` ed `en.json` (`check_i18n_ui.sh`,
`check_i18n_parita.sh`); i gemelli `demo-items-web`/`-lvgl` (`check_demo_templates.sh`); il manuale
(`05_widget_reference.md`, `check_manuale_widget.sh`); una sottopagina del validatore nel gruppo nuovo «Gauges», con
la sezione «where — objects, action, Correct if» nel suo `README.md`; `CHANGELOG.md`, `NOVITA.yaml` it/en;
`docs/COLLAUDI_IN_SOSPESO.md`; la definition of done; `scripts/build_dev.sh`.

**Fase 1 — La base comune e i difetti** (ramo `feat/gauge-layout`; costo L, la più grossa)
1. `gaugeLayout.ts` + `gauge_layout.rs` + il fixture, con i casi «oggi» del web. Il web esce da `SvgCanvas.tsx` in
   `canvas/gauge/Gauge.tsx`, edit e runtime uguali, con l'hit-rect trasparente di oggi.
2. LVGL: un modulo `gauge.rs` nel viewer, sul modello di `barre.rs`. Canvas con tiny-skia; testi con `scrivi_testi`
   (etichette `LV_OBJ_FLAG_FLOATING`, fase B4); a ogni valore si ridisegna solo il rettangolo dei pixel cambiati
   (`pixmap_in_buffer_alfa_changed` + `invalida_zona`). Via `render_gauge`, `lv_meter` e il ramo `LiveKind::Gauge`;
   `angoli_gauge` (`flip_h`, `flip_v`) passa nella disposizione.
3. I difetti, sui due motori: decimali veri; la geometria del web; `show_value`; le tacche delle soglie; le zone a
   0,55; valore e unità col colore `color`; `bg_color` disegnato; il setpoint come segmento; «?» per il valore assente;
   il segno di fuori scala; il manuale corretto (270°, via `format`).
4. Test: il fixture in vitest e in Rust con gli stessi casi; un test a pixel in `gauge.rs`; `tempi::misura("canvas.gauge")`.
5. Si prova: il 49–51 Hz di `homeassistant-pro` che si muove a 50,3; `show_value: false` su LVGL; i gemelli uguali
   nell'IDE e nell'istantanea LVGL; un gauge senza tag che mostra «?».
- **Fatto il 13-12-2026** (ramo `feat/gauge-layout`, host `ufficio`). Come è stato fatto:
  - la disposizione dà le forme in ordine di disegno (archi, linee, cerchi, il triangolo) e i testi; gli archi hanno
    `start <= end`, così ogni motore li disegna nello stesso verso. Il fixture ha 19 casi; i test delle regole stanno
    in `gaugeLayout.test.ts` e in `gauge_layout.rs`;
  - gli specchi stanno nella disposizione (`mirror`): le forme come in uno specchio, i testi al posto specchiato ma
    diritti. Il web toglie gli specchi da `applyTransform` e tiene solo la rotazione;
  - «?» quando il tag non c'è, è mai ricevuto (`maiRicevuto` / `mai_ricevuto`) o il valore non è un numero (un testo
    vuoto non vale 0): `gaugeNumberOf` e `numero_gauge`, gemelli;
  - LVGL: `gauge.rs` disegna gli archi con curve di Bézier di al più 45°; i testi con `scrivi_testi`, e `trend::Testo`
    ha ora il campo `grassetto` (il valore). Il canvas ha `LV_OBJ_FLAG_OVERFLOW_VISIBLE`: i numeri di min e max, nella
    geometria classica, escono dal riquadro anche sul web;
  - `bg_color` resta sul web in `bgLayer` (con `bg_image`); su LVGL è un rettangolo con gli angoli di 4 px nel canvas.
    `bg_image` sul gauge LVGL non c'era e non c'è;
  - `LV_USE_METER` resta acceso in `lv_conf.h`: nessun widget lo usa più, ma spegnerlo tocca la build C e il binding;
  - validatore: il gruppo «Gauges» (`v_gauges`) e `v_p24` «Gauge basics», sette controlli; istantanee web e LVGL in
    `tmp/gauge-shots/`, uguali. Voci di collaudo GA1-1…GA1-8.

**Fase 2 — I parametri di disegno e il pannello per parti** (`feat/gauge-drawing-params`; costo M)
1. Tutti i campi della tabella tranne `gauge_style`, con `gaugeStyle.ts`/`gauge_style.rs` che per ora conosce solo il
   classico. Il pannello nelle sezioni della decisione 9: un campo vuoto mostra in grigio il valore dello stile;
   scegliere il valore dello stile scrive «assente».
2. Le tacche: numeri tondi con `niceTicks` (`gauge_ticks` = il numero desiderato), le minori, l'adattamento alle misure
   piccole (decisione 8), i numeri che si toccano non si disegnano.
3. LVGL: con `transition_duration_ms > 0` la lancetta e l'arco scorrono con un ridisegno circa ogni 33 ms, solo nel
   rettangolo che cambia. Si misura con `tempi::misura` sul TC620.
4. Si prova: lo spessore dell'arco da 4 a 20 px; la lancetta triangolo e senza perno; 0–250 W con `gauge_ticks: 6` dà
   0, 50, 100…; i 100×100 di CasaDomotica senza numeri sovrapposti; l'animazione sul pannello.
- **Fatto il 13-12-2026** (ramo `feat/gauge-drawing-params`, host `ufficio`). Come è stato fatto:
  - i 18 campi della tabella, senza `gauge_style`; `gaugeStyle.ts` / `gauge_style.rs` danno i default del classico, e
    il fixture ha la sezione `styles`. Lo spessore dell'arco sposta tacche, soglie, setpoint e segno di fuori scala:
    con 10 px sono i numeri della fase 1. Il fixture ha 34 casi;
  - le tacche con `niceAxis`; le minori ai multipli di passo/(m+1); sotto 120 px niente minori né numeri delle tacche
    (min e max, senza tacche, restano); un numero che tocca un altro non si scrive. **In più del piano**: il centro di un
    numero delle tacche sta fuori dalla scala di mezzo il suo riquadro in quella direzione (in cima R + 13, come
    prima): «8000» ai lati toccava l'arco. Min e max restano dov'erano, perché CasaDomotica li usa;
  - la disposizione riceve la funzione della larghezza dei testi: il web `measureSynopticText`, LVGL `misura_testo`, il
    fixture la stima di `bar_layout::estimate_width`;
  - l'animazione con `needleValue` / `needle_value`: la lancetta e l'arco si muovono, il testo e il colore seguono il
    valore vero. Web: `useGaugeNeedle` (`requestAnimationFrame`, un layout effect perché il primo fotogramma non salti;
    spenta con `prefers-reduced-motion`). LVGL: `NeedleMove` in `GaugeVivo`, un ridisegno ogni 33 ms al più, i testi
    riscritti solo quando cambiano. La misura sul TC620 è nel collaudo (GA2-3);
  - **in più del piano**: su LVGL il canvas è più grande del riquadro di quanto escono le forme (`gauge::margin`, dalle
    disposizioni di undici valori). Senza, il quadrante di un gauge 220×190 era tagliato di 23 px in basso;
  - pannello: nella sezione «Stile» le parti «Arco», «Lancetta», «Tacche e numeri», «Quadrante» (`SottoTitolo`), e il
    colore del testo e le posizioni nella sezione «Testo». La sezione «Colori» del gauge non c'è più. `numInput` ha il
    terzo argomento `dalloStile` (il valore dello stile scrive «assente»); `styleColorInput` e lo stato «stile» di
    `CampoColore` per i colori. Le sezioni per parte come voci di `SEZIONI_TIPO` non ci sono: sono sottotitoli della
    sezione «Stile», perché la tabella delle sezioni è comune a tutti i tipi;
  - validatore: `v_p25` «Gauge drawing», sei controlli; istantanee web e LVGL in `tmp/gauge-shots/`, uguali. Voci di
    collaudo GA2-1…GA2-7.

**Fase 3 — Gli stili arco e anello** (`feat/gauge-styles-arc-ring`; costo M)
- `gauge_style` con `classic`, `arc`, `ring` nel pannello (strumento e ISA si aggiungono nelle loro fasi). I default
  della tabella; il valore grande al centro; il triangolo di avviso; i testi che si adattano a 70 px.
- Si prova: i cinque stati della tavola su sfondo scuro e chiaro, alle misure piccole di casa.
- **Fatto il 13-12-2026** (ramo `feat/gauge-styles-arc-ring`, host `ufficio`). Come è stato fatto (la sessione non era
  interattiva: le scelte qui sotto sono di default e si possono rivedere al collaudo):
  - `gauge_style` con `classic`, `arc`, `ring`; i default della tabella. **In più della tabella**: l'anello ha
    `gauge_tick_labels` falso (minimo e massimo starebbero nello stesso punto, come nella tavola); negli stili nuovi
    unità, etichetta e numeri prendono il tono della pagina (`#94a3b8` / `#475569`), perché su una pagina chiara il
    grigio del classico si leggeva poco;
  - la geometria per stile in `gaugeGeometry` / `gauge_style::geometry`, con le formule della tavola. L'anello lascia
    il posto all'etichetta (il raggio si riduce), l'arco la tiene nell'apertura in basso;
  - il tono della pagina: sul web un contesto React (`canvas/pageTone.ts`, `DarkPage`) dato dalla pagina SVG, non una
    variabile CSS, perché la disposizione sceglie colori veri che vanno anche nel fixture; su LVGL
    `colori_predefiniti::dark_page`. Uno sfondo che non si sa leggere vale «scuro», come per il testo;
  - **il valore grande al centro usa `font_size`** (20, scritto in ogni gauge dalla regola di `predefiniti-campi.json`),
    non un corpo proporzionale al raggio come nella tavola: il corpo resta un campo. Si riduce finché il valore più
    largo della scala (il testo, il minimo e il massimo coi decimali) sta nel cerchio, mai sotto i 6 px. Vale anche
    per `gauge_value_position: center` del classico, e il caso della fase 2 è cambiato;
  - il triangolo di avviso è un poligono con una linea e un punto, non un testo «!»: a 70 px sarebbe sotto i 6 px del
    font più piccolo di LVGL. Si disegna dopo gli specchi, così resta diritto. Il suo posto nel blocco del valore c'è
    sempre, anche senza avviso: il valore non salta quando arriva l'avviso;
  - **le regole `valore` degli angoli (−135, 135) sono uscite da `predefiniti-campi.json`**: scritte in ogni gauge
    all'apertura, avrebbero nascosto gli angoli dello stile. Al cambio di stile il pannello toglie i campi uguali al
    default dello stile di prima (`gaugeStyleChangePatch`), così un gauge vecchio diventa un arco vero;
  - pannello: le parti che lo stile non usa stanno dietro un pulsante «+» (`OptionalPart`), visibili sempre quando un
    loro campo è scritto. Il colore del setpoint sta con la lancetta, o con l'arco quando la lancetta è nascosta;
  - validatore: `v_p26` «Gauge styles» e `v_p27` «Gauge styles, light page», sei controlli; istantanee web e LVGL in
    `tmp/gauge-shots/`, uguali. Voci di collaudo GA3-1…GA3-7.

**Fase 4 — Lo stile strumento** (`feat/gauge-style-instrument`; costo M)
- Quadrante e cornice; le fasce delle soglie dentro la scala; tacche maggiori e minori; numeri dentro; unità sopra il
  perno; la finestra del valore sotto il perno; la lancetta affusolata con la coda; sotto i 120 px niente minori né
  numeri.
- Si prova: 0–120 con soglie 70 e 90, a 200 px e a 100 px.
- **Fatto il 13-12-2026** (ramo `feat/gauge-style-instrument`, host `ufficio`). Come è stato fatto (la sessione non era
  interattiva: le scelte qui sotto sono di default e si possono rivedere al collaudo):
  - **R della tabella è il raggio del quadrante, nel codice è il raggio della scala** (il mezzo delle bande), circa
    1/1,19 del quadrante. Per questo i numeri nel codice sono diversi da quelli della tabella, con lo stesso disegno:
    lancetta 102 % (86 % del quadrante), larga 0,06·R; perno 0,095·R (0,08); bande 0,083·R (0,07); tacche 0,19·R. Il
    quadrante è 0,44 del lato più corto, al centro a 0,52 dell'altezza;
  - lo stile ha sei proprietà che non sono campi: `valueArc` (lo strumento non ha l'arco del valore), `inside` (tacche,
    numeri ed etichetta dentro la scala), `minorAuto` (le minori secondo il passo), `windowColor` (la finestrella),
    `hubColor` (il perno del colore della ghiera, senza foro), e `marks: "bands"`. Il fondo scala dello strumento è
    «nessuno» (`trackColor` nullo); un `gauge_track_color` scritto lo disegna sotto le bande;
  - le bande: gialla dall'avviso all'allarme (o alla fine della scala), rossa dall'allarme alla fine; in basso lo
    stesso. Le soglie non hanno le tacche. Il setpoint resta un segmento attraverso la scala;
  - la finestrella è una forma nuova della disposizione (`kind: "rect"`, ruolo `window`), messa sotto la lancetta. Il
    bordo è grigio sottile, o del colore della soglia e più spesso. LVGL la disegna con `tiny-skia` e la conta nel
    margine del canvas;
  - **diverso dalla tavola, dopo le istantanee**: il triangolo «!» sta dentro la finestrella, a sinistra del valore, e
    il suo posto c'è sempre (a destra della finestrella copriva il «120» di fondo scala). La finestrella sta sotto il
    perno, stretta quanto chiedono i numeri di fondo scala accanto, oppure sotto quei numeri, larga 0,8 del quadrante:
    vince il posto col valore più grande. **L'etichetta dello strumento sta in alto** (`gauge_label_position: top`,
    sopra l'unità), non in basso come nella tabella: in basso, con la finestrella e i numeri di fondo scala, a 160 px
    il valore con un decimale scendeva a 6 px. L'etichetta si riduce finché non tocca i numeri, poi si accorcia con
    «…» (`fitText` / `fit_text`);
  - **in più del piano**: la scala finisce su un numero, per tutti gli stili con `gauge_ticks` (`gaugeAxis` /
    `gauge_axis`: il conteggio chiesto, poi uno in più, poi uno in meno). 0–120 con 6 tacche dava 0, 25 … 100, senza il
    fondo scala. Nessun caso del fixture è cambiato;
  - pannello: «Colore dell'arco» si vede solo se lo stile ha l'arco del valore (l'editor scrive `fill` in ogni
    gauge); il grigio delle tacche minori mostra 1 o 4 secondo il passo (`gaugeMinorDefault`);
  - validatore: `v_p28` «Gauge instrument» e la riga «Instrument» di `v_p27`, sette controlli; tag nuovo `p28.over`.
    Istantanee web e LVGL in `tmp/gauge-shots/`. Voci di collaudo GA4-1…GA4-7.

**Fase 5 — Lo stile ISA** (`feat/gauge-style-isa`; costo S-M)
- Fondo scala grigio di 2 px; la fascia normale (dal minimo all'avviso) in grigio più scuro; le tacche delle soglie
  grigie; il puntatore a triangolo fuori dall'arco al posto della lancetta; nessun colore saturo nello stato normale;
  il riquadro del valore contornato in avviso e pieno in allarme, col triangolo di avviso.
- Si prova: i cinque stati della tavola; il confronto con lo slider `isa` sulla stessa pagina.
- **Fatto il 13-12-2026** (ramo `feat/gauge-style-isa`, host `ufficio`). Come è stato fatto (la sessione non era
  interattiva: le scelte qui sotto sono di default e si possono rivedere al collaudo):
  - le misure della tavola: fondo scala di 2 px (`#64748b` / `#9ca3af`), la banda del campo normale a 4 px dentro il
    fondo scala, larga 7 (`#334155` / `#d1d5db`), le tacche delle soglie da 8 px dentro a 2 px fuori, larghe 1,5, del
    colore del fondo scala; il puntatore di 10 px (`gauge_needle_width` 2,5); il raggio `min(0,38·w, 0,42·h)` al centro
    a 0,56 dell'altezza;
  - **la banda va fra le soglie più vicine**, non «dal minimo all'avviso»: da `warn_low` (o `alarm_low`, o il minimo) a
    `warn_high` (o `alarm_high`, o il massimo). Con le sole soglie alte è il testo del piano; con quattro soglie la
    banda è il vero campo normale. Senza soglie non c'è;
  - lo stile ha tre proprietà che non sono campi: `bandColor`, `needleState` (il puntatore e il segno di fuori scala
    del colore della soglia) e `valueBox` (il riquadro del valore). Il colore della banda e quello del riquadro non
    hanno un campo: si aggiungono se il collaudo li chiede;
  - il riquadro è il rettangolo `window` della fase 4: in avviso col riempimento `none` (LVGL non lo riempie), in
    allarme pieno col valore bianco (`GAUGE_COLORS.boxText` / `colors::BOX_TEXT`). Il suo posto c'è sempre, anche
    nello stato normale, così il valore non si sposta; il triangolo «!» sta sopra il riquadro;
  - **il setpoint resta ambra**: il suo colore viene da `colori-predefiniti.json` (`gauge_sp_color`), che l'editor
    scrive in ogni gauge. Un setpoint grigio chiederebbe un default per stile, che oggi la tabella non ha;
  - **in più del piano, per tutti gli stili**: con il puntatore a triangolo i numeri della scala stanno fuori dal
    puntatore (`scaleOut ≥ fuori + 1 + puntatore`). Prima lo toccavano. Nel fixture cambiano i due casi vecchi col
    triangolo (numeri 9 px più in fuori); nei template lo usa solo `o_p25_triangle` del validatore;
  - pannello: le regole della fase 3 bastano (la lancetta si vede perché lo stile ha il triangolo, il quadrante va
    dietro il «+» perché non ha colore, `fill` sparisce perché non c'è l'arco del valore);
  - validatore: `v_p29` «Gauge ISA» e `v_p30` «Gauge ISA, light page», otto controlli; nessun tag nuovo (quelli di
    «Gauge styles»). Istantanee web e LVGL in `tmp/gauge-shots/` (`confronto-v_p29.png`, `confronto-v_p30.png`),
    uguali. Voci di collaudo GA5-1…GA5-8.

## Compatibilità

- **Nessun file cambia da solo.** I campi nuovi assenti danno il classico, cioè il web di oggi.
- **Comportamenti che cambiano senza toccare i file**:
  - LVGL prende la geometria, i decimali, i colori e le tacche del web: i gauge sui pannelli LVGL cambiano aspetto e
    diventano uguali all'IDE;
  - un tag mai ricevuto mostra «?» invece del minimo (nel cloud, che non raggiunge il broker di casa, i gauge di
    CasaDomotica mostrano «?»: è il dato vero, come per le barre in B6);
  - «NaN» diventa «?»; il segno di fuori scala;
  - i numeri delle tacche diventano tondi (nessun progetto usa `gauge_ticks` oggi).
- **CasaDomotica**: nessun adeguamento obbligatorio. A fine fase 3 la sessione propone, solo col sì del maintainer e
  con la copia di sicurezza, lo stile arco per i gauge delle potenze di Energy e Garage.
- **Template**: 41 gauge in 19 template restano uguali sul web; su LVGL si allineano al web.
- **Nessuna regola nuova** in `predefiniti-campi.json`: si scriverebbe in ogni gauge all'apertura.

## Verifica

1. Per ogni fase: `cargo check`, `pnpm build`, `./scripts/check_static.sh`, `cargo test` (con `-p sws-core
   -p sws-lvgl-viewer`), `pnpm exec vitest run`: verdi.
2. Il fixture della disposizione passa in vitest e in Rust con gli stessi casi.
3. La prova locale con `./scripts/start_editor_develop.sh` e il validatore; l'istantanea LVGL (`docs/HOWTO.md` §6) per
   il confronto coi pixel del web, come in `tmp/revisione-gauge/` il 12-12-2026.
4. La dev con `scripts/build_dev.sh`, poi il collaudo con `/test-changes` sulla pagina del validatore, nell'IDE e su
   un pannello LVGL (TC620).

## Ordine

Il piano parte dopo G1, la fase del [piano trend e barre](../plans/2026-12-10-grafici-trend-e-barre.md) che resta prima di
lui. T5 (marker e misure su LVGL) viene dopo questo piano: il maintainer, 12-12-2026, «T5 possiamo rimandarla dopo i
gauge, lvgl non è urgente». Le fasi vanno in ordine: la 1 è la base di tutte; la 2 porta i
campi che gli stili usano.
