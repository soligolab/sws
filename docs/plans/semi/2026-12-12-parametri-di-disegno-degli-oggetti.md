# Seme — i parametri di disegno degli oggetti, con lo stile come default

**Seme, non piano d'esecuzione.** Nato il 12-12-2026 dalla revisione del gauge
([piano](../../archive/2026-12-12-revisione-gauge.md)). **Quando si comincia questo lavoro, il primo passo è una sessione di plan
approfondita per sviscerarne tutti i dettagli.**

## L'idea

Il maintainer, 12-12-2026: «Vorrei anche più controllo da ide dei parametri disegno come per esempio lo spessore
dell'arco del gauge». Per il gauge la risposta è nel suo piano. Questo seme tiene lo stesso tema per **gli altri
oggetti**: le misure e i colori fissi nel codice diventano campi del pannello, e lo stile dell'oggetto ne dà il default.

## Il modello (dallo slider e dal gauge)

- **Lo stile dà il default.** Un campo assente prende il valore dello stile; il pannello lo mostra in grigio; scegliere
  il valore dello stile scrive «assente». Cambiare stile non riscrive niente nel file. Il precedente è lo slider
  (`aspettoStile`, `sws-editor/src/editor/EditorShell.tsx:4386`); il gauge lo porta in un modulo comune TS + Rust
  con un fixture (`gaugeStyle.ts`, `gauge_style.rs`).
- **Una sezione per parte** nel pannello: ogni parte tiene i suoi colori e le sue misure; le sezioni che lo stile non
  usa si nascondono.
- **Senza campi, l'aspetto di oggi.** I colori nuovi stanno in `colori-predefiniti.json` senza valore, così la
  creazione non li scrive.

## Cosa c'è oggi (12-12-2026)

- Lo slider ha già spessore, colore e opacità della traccia, posizione del valore e tacche come campi
  (`slider_track_thickness`, `slider_track_color`, `slider_track_opacity`, `slider_value_position`,
  `slider_tick_major/minor`).
- Il grafico a barre ha la griglia (`grid_style`, `grid_line_width`, `grid_major_every`) dalla fase B3.
- Gli altri tipi con misure fisse nel disegno vanno contati nel codice quando si comincia. Candidati da guardare
  per primi: `progress_bar` (stesso uso del gauge), `kpi_tile`, `button`, `led`, `toggle`.

## Dal collaudo della dev.49 (13-12-2026): tre dettagli del gauge

Visti da Claude nelle istantanee del validatore sul TC620, uguali sui due motori (quindi non sono difetti di parità).
I file del gauge sono della sessione B dal 13-12-2026
([lavoro in due sessioni](../2026-12-13-lavoro-in-due-sessioni.md)); questi punti si guardano quando si torna sul
gauge, con i suoi parametri di disegno:

- **Il perno copre il valore** in un gauge piccolo: «Oven», 100×100, con un valore di 4 cifre (pagina `v_p26`,
  «Gauge styles»).
- **L'ago copre l'etichetta** nello stile strumento: a metà scala l'ago passa sopra «Pressure bar» (pagina `v_p28`,
  «Gauge instrument»).
- **Il valore ISA è minuscolo** in una casella piccola: nello stile ISA a 70×85 il valore è alto circa 6 px (pagina
  `v_p29`, «Gauge ISA»).

## Le domande da sciogliere

- Quali oggetti, e in che ordine: uno per revisione (`/revisione-oggetto`), o un giro su tutti per le sole misure?
- I nomi comuni: un campo che c'è su più tipi (spessore della traccia, colore del fondo scala, lunghezza delle tacche)
  ha un nome solo con il prefisso del tipo, come oggi (`slider_`, `gauge_`), o un nome generico?
- Il rapporto con lo **stile grafico di progetto**, fase 4 del piano
  [aspetto grafico unificato](../../archive/2026-12-06-aspetto-grafico-unificato.md): lo stile di progetto sceglie lo stile di
  ogni tipo; i parametri di disegno restano per oggetto.
