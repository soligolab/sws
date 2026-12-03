# Seme — la dissolvenza fra le foto del simbolo

> Stato: **seme — decisione**. Nato dalla decisione del maintainer del 23-11-2026 nel piano
> [assistente dei simboli](../../archive/2026-11-23-assistente-dei-simboli.md): «la dissolvenza fra le foto diventa un
> seme». Scritto il 02-12-2026, alla chiusura di quel piano (fase A3 del
> [piano unico](../../archive/2026-12-01-assistente-pipe-e-foglie.md)).

**Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita per definire ogni dettaglio.**

## L'idea

Una foto che cambia in modo proporzionale a un ingresso (il caso dell'alba e del tramonto: la luce del giorno da 0 a
100 %). Oggi il simbolo lo fa **a gradini**: N foto, ognuna su un intervallo dell'ingresso (`value_min`…`value_max`
nelle voci di una parte `signal`, con `image`). Il passaggio da una foto all'altra è un salto.

La dissolvenza: fra due gradini vicini le due foto si sovrappongono, con l'opacità della seconda proporzionale alla
posizione dell'ingresso nell'intervallo. Il salto diventa un passaggio continuo.

## Quello che c'è oggi (misurato il 02-12-2026)

- Il formato: le voci del segnale (`SignalEntry`, `sws-editor/src/symbols/lib/manifest.ts`) portano `image`. La scelta
  della voce è `signalEntry` (web) e il gemello Rust in `sws-core/src/symbol_behaviour.rs`, con i casi in
  `tests/fixtures/symbol-pieces.json`.
- Il disegno web: `SimboloLib.tsx` mostra la foto della voce che corrisponde.
- LVGL: le foto del simbolo passano dalle immagini del progetto; una sovrapposizione con l'opacità costa memoria e
  tempo di disegno sul pannello. Da misurare sul WP630.

## Le opzioni visibili oggi

1. **Un campo della parte**, per esempio `blend: true`: fra la voce che corrisponde e la successiva, la seconda foto
   sopra con l'opacità proporzionale. Il formato cambia poco; i due motori lo devono fare uguale.
2. **Solo web**: LVGL resta a gradini, con l'avviso nel pannello proprietà. Rompe la parità dei motori.
3. **Niente**: più gradini (il limite è 8 voci) bastano.

Da decidere anche: cosa vale per un ingresso senza valore (oggi: come disegnato) e come lo prova la scheda «Prova».
