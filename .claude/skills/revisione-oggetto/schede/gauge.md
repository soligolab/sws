# Scheda: gauge

Scritta il 12-12-2026, prima revisione. I fatti qui sotto sono stati misurati quel giorno: **riverificali al passo 1**
e correggi la scheda, con la data, se qualcosa è cambiato.

**Aggiornamento del 13-12-2026 (fase 1 del piano fatta).** Il gauge non è più inline in `SvgCanvas.tsx` e su LVGL non è
più un `lv_meter`: i due motori disegnano dalla disposizione comune (`canvas/gauge/gaugeLayout.ts`,
`sws-core/src/gauge_layout.rs`, fixture `tests/fixtures/gauge-layout.json`); il web da `canvas/gauge/Gauge.tsx`, LVGL da
`sws-lvgl-viewer/src/gauge.rs` (canvas tiny-skia). I difetti LVGL elencati sotto (interi, quadrato, `show_value`,
soglie, zone piene, testi grigi, `bg_color`, setpoint lungo) sono corretti; «?» e il segno di fuori scala ci sono.

**Aggiornamento del 13-12-2026 (fase 2 fatta).** Il gauge ha i 18 parametri di disegno della tabella del piano, con i
default dello stile in `canvas/gauge/gaugeStyle.ts` / `sws-core/src/gauge_style.rs` (per ora solo il classico). Le
tacche sono tonde (`niceAxis`), con le minori; la lancetta scorre con `transition_duration_ms` sui due motori; il
canvas LVGL ha un margine per le forme che escono dal riquadro. Il pannello ha le parti Arco, Lancetta, Tacche e
numeri, Quadrante nella sezione «Stile».

**Aggiornamento del 13-12-2026 (fase 3 fatta).** `gauge_style` con `classic`, `arc`, `ring`; la geometria per stile
(`gaugeGeometry`); il valore al centro che si riduce fino a starci; il triangolo con «!» in avviso e in allarme; le
soglie e il setpoint fuori dall'arco; i colori «auto» dal tono della pagina (`DarkPage` sul web,
`colori_predefiniti::dark_page` su LVGL). Le regole degli angoli −135/135 sono uscite da `predefiniti-campi.json`.

**Aggiornamento del 13-12-2026 (fase 4 fatta).** `gauge_style: instrument`: quadrante con ghiera, bande delle soglie
nella scala (niente fondo scala né arco del valore), tacche e numeri dentro, lancetta affusolata, perno senza foro;
l'etichetta e l'unità sopra il perno, il valore in una finestrella (`kind: "rect"`) col bordo del colore della soglia
e il triangolo «!» dentro. Le tacche
minori seguono il passo (1 per 2·10ⁿ, 4 per gli altri); la scala con `gauge_ticks` finisce su un numero
(`gaugeAxis` / `gauge_axis`). Nel codice R è il raggio della scala, non del quadrante come nella tabella del piano.

**Aggiornamento del 13-12-2026 (fase 5 fatta, il piano è finito nel codice).** `gauge_style: isa`: fondo scala grigio
di 2 px, la banda grigia del campo normale fra le soglie più vicine, tacche delle soglie grigie, puntatore a triangolo
fuori dal fondo scala, valore al centro ed etichetta in basso. Il colore solo in avviso e in allarme: il puntatore e il
riquadro del valore (contornato in avviso, pieno in allarme col valore bianco). Il setpoint resta ambra. Per tutti gli
stili, i numeri della scala stanno fuori dal puntatore a triangolo. Manca il collaudo (GA1…GA5).

## Cosa vuole il maintainer

Richiesta del 12-12-2026, in chat, dopo la fase B4 del grafico a barre:

> apriamo un plan per migliorare l'oggetto gauge che ora è molto primitivo. Tra l'altro vorrei avere più stili grafici
> da selezionare

**Decisioni del 12-12-2026** (prima revisione):
- uso: **domotica e impianti alla pari**;
- stili, oltre a quello di oggi che resta il default: **arco** (domotica), **strumento** (quadrante), **ISA-101**
  (piatto), **anello** (360°);
- LVGL: **canvas con una geometria comune** TS + Rust e un fixture, come il grafico a barre; via `lv_meter`;
- i difetti misurati sono la **prima fase** del piano, non un ramo a parte.

**Decisioni del 12-12-2026, secondo giro** (dopo la richiesta «più controllo da ide dei parametri disegno come per
esempio lo spessore dell'arco del gauge»):
- parametri di disegno in quattro gruppi: arco, lancetta, tacche e numeri, quadrante e testi;
- **lo stile dà il default**: un campo assente prende il valore dello stile, il file non si riscrive (modello dello
  slider, `aspettoStile`);
- `gauge_ticks` resta un numero, con numeri tondi (`niceTicks`); le minori sono un numero fra due maggiori;
- alle misure piccole il disegno si adatta da solo (sotto i 120 px niente minori né numeri);
- pannello con una sezione per parte;
- LVGL anima la lancetta con `transition_duration_ms > 0`;
- gli altri oggetti: il [seme dei parametri di disegno](../../../../docs/plans/semi/2026-12-12-parametri-di-disegno-degli-oggetti.md).

Il piano: [`docs/archive/2026-12-12-revisione-gauge.md`](../../../../docs/archive/2026-12-12-revisione-gauge.md). Nessun
gauge, nei template o in CasaDomotica, usa `gauge_ticks`, `gauge_zones` o `gauge_sp_tag` (misurato il 12-12-2026).

Il seme [stile grafico di progetto](../../../../docs/plans/semi/2026-10-30-stile-grafico-di-progetto.md) chiede già
«cosa vuol dire ISA-101 per i tipi che non hanno stili (gauge, bottone, progress_bar)».

## File da leggere

| Dove | Cosa cercare |
|---|---|
| `sws-editor/src/canvas/SvgCanvas.tsx` | il ramo `obj.type === "gauge"` (inline, circa 140 righe) |
| `sws-editor/src/editor/EditorShell.tsx` | il blocco `if (obj.type === "gauge")`: sezioni testo, scala, stati, colori, stile |
| `sws-editor/src/editor/oggettiNuovi.ts` | `case "gauge"`: 180×180, min 0, max 100, label «Gauge» |
| `sws-runtime/crates/sws-lvgl-viewer/src/lvgl_render.rs` | `render_gauge`, `angoli_gauge`, il ramo `LiveKind::Gauge` di `update_bindings` |
| `tests/fixtures/colori-predefiniti.json`, `predefiniti-campi.json` | la riga `gauge` |
| `docs/manual/05_widget_reference.md` | «Gauge (`gauge`)» |
| `examples/templates/demo-items-{web,lvgl}/` | il gauge della pagina «Indicatori» |
| `sws-editor/src/canvas/niceTicks.ts`, `sws-core/src/nice_ticks.rs` | i numeri tondi del grafico a barre (fase B3): si possono riusare |
| `sws-editor/src/canvas/barChart/`, `sws-core/src/bar_layout.rs`, `sws-lvgl-viewer/src/barre.rs` | il modello «una disposizione per i due motori» con disegno LVGL su canvas |

## Campi di oggi

| Campo | Default | Chi lo legge |
|---|---|---|
| `tag`, `min`, `max` | 0, 100 | web, LVGL |
| `unit`, `decimals` | vuoto, 1 | web, LVGL |
| `label` | nessuna | web, LVGL |
| `show_value` | vero | web; **LVGL no** |
| `font_size`, `unit_font_size`, `label_font_size` | 20, 11, 11 | web, LVGL |
| `fill` (arco del valore) | `#22c55e` | web, LVGL; nel pannello solo come colore generico |
| `stroke` (lancetta e perno) | `#e2e8f0` | web, LVGL |
| `color` (testi) | auto, segue lo sfondo | web per valore, unità, tacche, etichetta; **LVGL solo per l'etichetta** |
| `warn_low/high`, `alarm_low/high` | nessuna | colore dell'arco sui due motori; **le tacche delle soglie solo sul web** |
| `gauge_zones` `[{from,to,color}]` | nessuna | web (opacità 0,55), LVGL (opacità piena) |
| `gauge_ticks` | 0 (solo min e max) | web (numeri con 1 decimale), LVGL (numeri interi) |
| `gauge_start_angle`, `gauge_end_angle` | −135, 135 | web, LVGL (`angoli_gauge`, anche con `flip_h`/`flip_v`) |
| `gauge_sp_tag`, `gauge_sp_color` | nessuno, `#f59e0b` | web, LVGL |
| `bg_color`, `bg_image` | nessuno | web (`bgLayer`); LVGL da verificare con l'istantanea |
| `transition_duration_ms` | 0 | web (arco e setpoint); LVGL no |

**Non c'è**: uno stile, le tacche minori, i numeri tondi automatici, lo spessore dell'arco (10 px fisso), la forma della
lancetta, il quadrante pieno, un gauge senza lancetta, il valore min/max raggiunto, la coda della lancetta, un colore
del fondo scala (`#334155` fisso).

## Fatti noti al 12-12-2026, da riverificare

**Pannello proprietà**
- «Testo»: etichetta e «Mostra valore». «Scala»: min, max, unità, decimali. «Stati»: le quattro soglie e le zone.
  «Colori»: lancetta e testi; il colore del setpoint solo se `gauge_sp_tag` c'è. «Stile»: i due angoli e le tacche.
- Il colore dell'arco (`fill`) non ha un campo con un nome suo.

**Web** (`SvgCanvas.tsx`)
- Centro a 0,62 dell'altezza, raggio `min(0,38·w, 0,52·h)`: il disegno segue il riquadro, non un quadrato.
- Arco di fondo `#334155` e arco del valore 10 px, estremi tondi. Zone a opacità 0,55 fra i due.
- Tacche delle soglie: linee di 2 px, gialle e rosse. Tacche numerate: `gauge_ticks` equidistanti, numeri con
  `toFixed(1)` se non interi, non tondi.
- Lancetta di 2 px da 0,12·R dietro il centro a 0,82·R; perno di 6 px con un foro di 3 px `#0f172a`.
- Un valore non numerico stampa «NaN».

**LVGL** (`render_gauge`, `lv_meter`)
- `lv_meter` lavora a **numeri interi**: scala, valore, zone e setpoint si arrotondano. Un gauge 49–51 Hz
  (`homeassistant-pro`, `pro3_rete_hz_g`) ha la lancetta solo su 49, 50 o 51; uno 0–5 kW (`homeassistant-demo`) va a
  scatti di 1 kW.
- Il quadrante è un quadrato di lato `min(w, h)` centrato nel riquadro: geometria diversa dal web.
- `show_value: false` non toglie il valore. Le tacche delle soglie non ci sono. Le zone sono a opacità piena.
- Valore e unità grigi `#94a3b8` fissi (eredità dello stile del meter): `color` non li tocca.
- Lancetta di 3 px; numeri delle tacche interi e grigi fissi.

**Altro**
- Manuale: «a semicerchio» (è 270°) e un campo `format` che il gauge non legge.
- Template: 41 gauge in 19 template, tutti con i campi di colore scritti alla creazione.
- CasaDomotica: circa 20 gauge (pagine Energy e Garage), piccoli (70–100 px), potenze in W.

## La domanda tecnica centrale

**LVGL: tenere `lv_meter` o disegnare su un canvas, come il grafico a barre?**
- `lv_meter`: niente lavoro di base, ma numeri interi, stili limitati (arco, tacche, lancetta a linea o immagine) e una
  geometria che non è quella del web.
- Canvas con tiny-skia e una geometria comune (`gaugeLayout.ts` + `sws-core/src/gauge_layout.rs`, un fixture): è il
  modello delle fasi B1-B4. Decimali veri, ogni stile possibile, stesso disegno sui due motori. Costo della base: M.

## Anatomia obiettivo

Riquadro (sfondo, `bg_color`) → quadrante (disco, nuovo) → fondo scala → zone → arco del valore → tacche maggiori e
minori → numeri → tacche delle soglie → setpoint → lancetta e perno → valore, unità → etichetta.

## Varianti da valutare

Classico (oggi), arco senza lancetta (domotica), strumento con quadrante e tacche minori, ISA-101 piatto, anello a 360°,
semicerchio (oggi si ottiene con gli angoli: forse solo un preset).

## Stati specifici

Valore fuori scala (sopra max, sotto min), valore non numerico, tag mai ricevuto, setpoint senza valore.

## Oggetti vicini

`progress_bar` (soglie, `show_value`, stesso uso), `kpi_tile` (valore, unità, corpi), `slider` (stili per oggetto,
`slider_style`), `bar_chart` (numeri tondi, disegno su canvas LVGL).
