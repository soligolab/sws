# «_» nei nomi degli ingressi, delle parti e delle bocche dei simboli (seme, 30-11-2026)

> **CHIUSO SENZA CODICE il 01-12-2026**: il maintainer ha scelto di tenere la regola di oggi. Decisione 7 del [piano unico](../plans/2026-12-01-assistente-pipe-e-foglie.md).

> **Seme — decisione.** Quando questo lavoro comincia, il primo passo è una sessione di plan dedicata e approfondita,
> che definisce ogni dettaglio. Il testo qui sotto è l'idea e le misure del giorno, non il progetto.

## L'idea

Collaudo della 2.28.0-dev.13 sul WP630 (30-11-2026), voce D della rc.30: il maintainer ha scritto `ingresso_a` come
nome di un ingresso e il campo l'ha cambiato in `ingresso-a`. Il maintainer: «"_" non è accettato, devo usare il "-"».
I tag accettano «_» e «.»: nello stesso IDE ci sono due regole per i nomi.

## Le misure di oggi

- Il formato dei simboli accetta solo `[a-z0-9-]`, senza «-» all'inizio o alla fine: `nome_ammesso` in
  `sws-runtime/crates/sws-core/src/simboli_prj.rs` (riga 1953), usato dal validatore del runtime.
- L'IDE cambia ogni altro carattere in «-» mentre si scrive: `SymbolEditor.tsx`, righe 2058, 2192 e 2215; lo slug del
  file del simbolo segue la stessa regola (`symbolFile.ts`, `SLUG`).
- La correzione piccola (una riga sotto il campo che dice la regola) entra nel ramo `fix/collaudo-dev13`.

## Le opzioni visibili oggi

1. Accettare «_» nei nomi degli ingressi, delle parti e delle bocche: cambia `nome_ammesso`, il validatore, i campi
   dell'IDE, e va verificato che web e LVGL non usino il nome dove «_» dà fastidio (classi CSS, chiavi, espressioni).
2. Lasciare la regola e dirla bene (la riga sotto il campo).

Da decidere nella sessione di plan: quale opzione, e se lo slug del file del simbolo segue la stessa scelta.
