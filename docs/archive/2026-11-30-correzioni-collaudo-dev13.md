# Le correzioni del collaudo della dev.13: l'assistente dei simboli che non sa disegnare

> **In archivio dal 30-11-2026.** **FATTO**, in `main` il 30-11-2026 (`56f6841a`), uscito nella `2.28.0-dev.14`; collaudo in sospeso. L'editor dei simboli disegna sempre con `disegna_simbolo`, la foto base al modello che disegna, le fermate con una domanda. Le 4 voci sono in `COLLAUDI_IN_SOSPESO.md`, sezione dev.14.

> Stato: **in corso** (30-11-2026, ramo `fix/collaudo-dev13`). Uscita prevista: 2.28.0-dev.14.

## Il difetto

Il 30-11-2026 il maintainer prova la dev.13 su CasaDomotica, nell'editor dei simboli del cloud. Rifà la «Televisore»
in stile misto con l'assistente. La scheda, le due foto base e la variante «accesa» vanno bene. La bozza fallisce:

> ✗ bozza_simbolo — operazione 2: an operation this version of SWS doesn't know … manca lo strato body

Il modello lo dice: «Qui non ho né disegna_simbolo né lo schema dei simboli». E si ferma.

**La causa.** Nell'editor dei simboli la chat riceve `disegna_simbolo` solo con un modello dei simboli **diverso** da
quello dell'assistente (`scopi::ha_scelta_propria_con`). Altrimenti riceve `bozza_simbolo`, ma non `schema_simbolo`
(`tools::symbol_tool_definitions`). Il modello scrive la descrizione senza conoscerne il formato. Il test
`the_symbol_scope_has_its_own_tools` fissa proprio quell'elenco. Il collaudo della dev.12 aveva un modello dei simboli
separato, e non l'ha visto.

**Due difetti vicini.**
1. Per lo stile misto le parti vive stanno sopra la foto, ma il modello che disegna non vede la foto base. Vede solo
   una foto allegata a mano (`with_photo`). Lo schermo e la spia cadono dove il modello li indovina.
2. Dopo la variante «accesa» la chat si ferma con «Done: your turn.». La scheda della variante non ha un pulsante, e
   non si capisce che l'assistente aspetta una risposta.

## Le decisioni del maintainer (30-11-2026)

- **Nell'editor dei simboli disegna sempre `disegna_simbolo`.** Senza un modello dei simboli scelto, usa quello
  dell'assistente. Una strada sola: la scheda diventa la richiesta di disegno (`symbol_sheet::drawing_request`).
- **Il disegno vede da solo la foto base approvata**, per lo stile `photo` e `mixed`, se il modello vede le immagini.

## Il lavoro

1. `strumenti_scopi::Contesto`: un metodo per l'editor dei simboli. Se manca un modello dei simboli suo, prende
   `scopi::carica_per_con(…, Scopo::Simboli, …)`, che ripiega sull'assistente, e accende `disegna_simboli`. Il client
   HTTP del modello locale si sceglie come in `da_con` (una funzione comune). Fuori dall'editor non cambia niente: la
   chat del progetto disegna ancora da sé con `bozza_simbolo` quando il modello è lo stesso.
2. `strumenti_scopi::disegna`: la foto per il modello che disegna.
   - `with_photo: true`: la foto allegata, come oggi.
   - Altrimenti, con la scheda in stile `photo` o `mixed`, una base approvata e un modello che vede le immagini: la
     base, ridotta a JPEG di al più 1024 px, con una nota in inglese. La nota dice che la foto riempie il riquadro
     w×h, che le parti vanno dove stanno nella foto, e che il corpo è un contorno leggero che non la copre.
   - Una funzione pura che sceglie la foto, così il test non chiama un modello.
3. `prompt::SYMBOL_EDITOR`: ogni fermata per una validazione si chiude con `fai_domande` e scelte esplicite (per
   esempio «Avanti con la bozza» / «Rifai la variante»). Tolta la frase su `bozza_simbolo` senza modello dei simboli,
   che nell'editor non vale più.
4. Test: l'elenco degli strumenti dell'editor con `disegna_simbolo` anche senza scelta propria; la foto base nella
   richiesta per lo stile misto, e non per il vettoriale; nessuna foto con un modello che non vede le immagini.

## Verifica

1. `cargo check`, `cargo test`, `pnpm build`, `pnpm exec vitest run`, `./scripts/check_static.sh` verdi.
2. dev.14, gateway del cloud sulla dev.14.
3. Il maintainer rifà la «Televisore» su CasaDomotica dalla bozza (le foto restano in `images/`): la bozza esce,
   schermo e spia stanno sulla foto, dopo la variante c'è la domanda coi pulsanti. Poi Applica e la pagina Energy.
