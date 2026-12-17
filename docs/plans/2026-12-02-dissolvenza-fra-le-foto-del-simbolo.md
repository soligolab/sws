# La dissolvenza fra le foto del simbolo — piano

> **Stato: verifica** — D1, D2 e D3 fatte il 16-12-2026 (ramo `feat/symbol-blend`, annidato su `feat/area-anchor`).
> Resta D4, che aspetta un pannello. Sessione di plan del 16-12-2026. Parte della fase 5 del piano
> [aspetto grafico unificato](../archive/2026-12-06-aspetto-grafico-unificato.md).

## La decisione del maintainer (16-12-2026)

**La dissolvenza si fa subito, solo sul web.** Il pannello LVGL resta a gradini finché non c'è la misura sul
pannello. Per quel periodo i due motori non sono pari su questo punto, e l'IDE lo dice.

## Le misure nel codice (16-12-2026)

- Il quadro del seme è ancora vero: `SignalEntry` (`sws-editor/src/symbols/lib/manifest.ts:87-97`, gemello
  `sws-core/src/simboli_lib.rs:326-344`), la scelta `signalEntry` (`symbols/lib/behaviour.ts:12-24`) e `signal_entry`
  (`sws-core/src/symbol_behaviour.rs:131-142`), 13 casi in `tests/fixtures/symbol-pieces.json`.
- **La frazione dentro l'intervallo oggi non si calcola**: `valori_parti` dà solo l'indice della voce (`:219-221`).
- **Web**: `SimboloLib.tsx` precarica le foto (`:153-166`) e cambia l'`href` dell'`<image>` (`:103-119`,
  `:168-186`). È uno scambio secco.
- **LVGL**: una bitmap per voce, preparata alla costruzione della pagina (`simbolo_lib.rs:954-1010`), nel tetto di
  6 MB per pagina (`:699`). L'opacità di una canvas esiste già (pulse e blink, `lvgl_render.rs:17292-17344`). Una
  seconda canvas sovrapposta è possibile; costa una bitmap in più e una fusione a ogni ridisegno.
- **I limiti**: 8 voci per segnale (`simboli_prj.rs:1886`), 8 foto per simbolo (`:269`).
- **La scheda «Prova»** sceglie una voce da un elenco e prova il punto di mezzo (`tryValues.ts:44-50`). Non ha un
  cursore.

## Le scelte di default della sessione

1. **Un campo della parte `signal`: `blend: true`.** Assente = a gradini, come oggi.
2. **Fra quali foto**: le voci con `value_min` e `value_max`, in ordine di `value_min`. Dentro l'intervallo di una
   voce, la foto della voce successiva sta sopra, con l'opacità uguale alla posizione dell'ingresso nell'intervallo
   (da 0 a 1). L'ultima voce non sfuma. Un ingresso senza valore: come disegnato, come oggi.
3. **Il calcolo sta nei due linguaggi da subito**: la funzione che dà voce, voce successiva e frazione, in
   TypeScript e in Rust, con i casi nuovi nella fixture. Il pannello LVGL non la disegna ancora, ma la parità del
   calcolo c'è già.
4. **L'IDE lo dice**: accanto a `blend`, la nota «Sul pannello LVGL il passaggio è a gradini».
5. **La scheda «Prova»** prende un cursore del valore per le parti con `blend`.

## Le fasi

- **D1 — il calcolo.** `blend` nei due modelli, la funzione gemella, i casi nella fixture, il validatore del simbolo.
- **D2 — il web.** Le due `<image>` sovrapposte in `SimboloLib.tsx`, il campo e la nota in `AnimationProps.tsx`, il
  cursore nella scheda «Prova», lo schema per l'assistente delle foto.
- **D3 — le prove e i documenti.** Un simbolo con `blend` in una pagina del validatore, con la sezione nel README e
  la nota sui due motori; il manuale; `NOVITA.yaml`; le voci di collaudo.
- **D4 — il pannello LVGL, dopo la misura.** Sul WP630 e sul TY570, con `SWS_TEMPI_LOG`: il tempo di un fotogramma
  con due canvas a tutta misura, la memoria contro i 6 MB e contro `MemoryHigh=40M`. Poi la decisione: la seconda
  canvas con l'opacità, o i gradini con la nota che resta. **D4 non parte senza un pannello.**

## Com'è stato fatto (16-12-2026)

- **La regola del «successivo»**: la voce con il `value_min` più piccolo fra quelli maggiori del `value_min` della
  voce che vale. Contano solo le voci con minimo **e** massimo. Una voce con un solo estremo non sfuma e non è mai
  la successiva. Fra due intervalli staccati (0–10 e 20–30) la dissolvenza c'è lo stesso, e a 10 torna il disegno.
- **Sfuma tutto l'aspetto della voce**, non solo la foto: anche il colore. Una voce successiva nascosta non si
  disegna sopra. Il lampeggio resta della voce che vale.
- **Nessuna transizione CSS sull'opacità.** Al cambio di voce lo strato sopra cambia contenuto e l'opacità torna a 0:
  una transizione farebbe vedere per un attimo la foto sbagliata.
- **La foto base ha bisogno del suo intervallo.** Una voce senza `image` vale «come disegnato»: così la seconda foto
  sfuma sopra la base. L'assistente la aggiunge da solo quando la scheda ha `varies_with.blend`.
- **Il validatore del simbolo** rifiuta `blend` con meno di due voci con minimo e massimo.
- **Il pannello LVGL** legge `blend` (il campo è in `ParteLib::Signal`) e non lo usa.
- **Non fatto**: la scheda dell'assistente (`SymbolSheetCard.tsx`) non mostra `blend`; lo scrive solo il modello.

## Ultracode

Spento: lavoro in sequenza su pochi file.

## CasaDomotica

Niente da adeguare. Proposta possibile dopo D3: `blend` sulle foto alba/tramonto. Sul TC620 col viewer LVGL resta a
gradini fino a D4.

## Verifica

1. I casi della fixture: i bordi dell'intervallo, l'ultima voce, le voci senza intervallo, nessun valore.
2. Nel viewer web: l'ingresso da 0 a 100 fa passare le foto senza salti.
3. Sul pannello LVGL: il simbolo con `blend` si disegna a gradini, come prima.
4. La definition of done intera.

---

## Il seme, com'era

> Stato: **seme — decisione**. Nato dalla decisione del maintainer del 23-11-2026 nel piano
> [assistente dei simboli](../archive/2026-11-23-assistente-dei-simboli.md): «la dissolvenza fra le foto diventa un
> seme». Scritto il 02-12-2026, alla chiusura di quel piano (fase A3 del
> [piano unico](../archive/2026-12-01-assistente-pipe-e-foglie.md)).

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
