# Un tag calcolato che legge tag inesistenti si presenta come buono (piano, 04-12-2026; seme del 29-11-2026)

> **Stato: fatto, da collaudare** (04-12-2026, ramo `fix/derived-missing-inputs`, in `main` senza dev). Prima:
> **pronto** (04-12-2026). Sessione di plan del 04-12-2026 (il maintainer: «altra sessione di plan», poi
> «Calcolati senza ingressi»). Le tre decisioni sono prese, tutte sulla proposta. Le misure e la proposta sono in
> fondo, dopo il testo del seme.

## Cosa si è visto

Collaudo dei residui della rc.30 sul TC620, 29-11-2026. In CasaDomotica (TC620_Verticale) i quattro tag
`openings.ground_open`, `openings.upper_open`, `openings.ground_shutters_up` e `openings.upper_shutters_up` hanno
espressioni che leggono **39 tag che non esistono più**: i nomi di prima del passaggio ai nomi in inglese
(`state.finestra_cucina_sx`, `window_attic_1`, `shutter_kitchen_left.position`…), mentre i tag del progetto si chiamano
`window.kids_room_1`, `shutter.kitchen_right.position` e così via. `tags.get(...)` dà `None`, le espressioni danno una
costante, e la qualità che il pannello mostra è **Good**: un conteggio di finestre aperte sempre uguale, che sembra
vero.

La regola della qualità dei derivati (`sws-pyscript/src/derived.rs`, `derived_quality`, dalla rc.30) prende la qualità
peggiore fra gli ingressi che esistono; un ingresso che non c'è non conta, e un derivato senza ingressi è trattato come
una costante (Good).

## Le domande

1. Un calcolato che legge un tag **inesistente** deve essere Uncertain (o Bad), invece di Good?
2. Il validatore del progetto lo segnala già (il cloud dice «21 findings» su CasaDomotica)? Se no, deve segnalarlo come
   errore e non come avviso?
3. «Rinomina ovunque» riscrive anche i `tags['x']` e `tags.get('x')` dentro le espressioni? Se i nomi sono cambiati con
   un altro strumento (a mano, un import), come si aiuta chi deve sistemarli: un elenco «ingressi che non esistono» nella
   scheda Tags?

## Per CasaDomotica

La correzione delle quattro espressioni (i nomi nuovi al posto dei vecchi) è una modifica del progetto della casa: si
propone al maintainer e si fa solo col suo sì, con la copia di sicurezza prima.

## Le misure della sessione di plan (04-12-2026)

1. **La qualità dei calcolati** (`derived_quality`, `sws-pyscript/src/derived.rs`): gli ingressi sono i nomi che
   `expression_reads` trova (`tags["x"]`, `tags['x']`, `tags.get("x")`). Un nome che non è un tag **non conta** per la
   qualità e finisce una volta nel log («derived tag reads «x», which is not a tag»). Con `tags['x']` l'espressione
   fallisce comunque (KeyError → Bad); con **`tags.get('x')`** dà `None`, l'espressione va avanti e il risultato è
   **Good**. È il caso di CasaDomotica.
2. **Il validatore non guarda le espressioni dei calcolati.** `validate.rs` segnala allarmi, mappature, oggetti e
   serie legati a un tag inesistente, ma non gli ingressi di un calcolato. `sws-web` dipende già da `sws-pyscript`,
   quindi `expression_reads` è a portata di mano.
3. **«Rinomina ovunque» non vede `tags.get`.** `sostituisciNelCodice` (`sws-editor/src/tag/rinominaTag.ts`) riscrive
   `tags["x"]`, `tags['x']`, `tags.read("x")`, `tags.write("x", …)`, ma **non** `tags.get("x")`; lo stesso buco c'è in
   `EXPR_RE` (`search/tagUsage.ts`), cioè nella ricerca degli usi di un tag. Il runtime invece legge anche `tags.get`.
   Una rinomina dall'IDE lascia indietro proprio la forma che poi dà Good: è il modo più probabile in cui CasaDomotica
   si è rotta.
4. **CasaDomotica oggi** (letto sul VPS, 04-12-2026): in tutte e due le copie del cloud 4 calcolati su 9 (8 nella
   copia verticale) leggono **39 nomi che non esistono**: `openings.ground_open` (9), `openings.upper_open` (11),
   `openings.ground_shutters_up` (8), `openings.upper_shutters_up` (11). I nomi mancanti sono di due generazioni
   (`state.finestra_cucina_sx`, `window_master_bedroom_1`, `shutter_kitchen_left.position`), mentre i tag si chiamano
   `window.kids_room_1`, `shutter.kitchen_right.position`.

## La proposta

1. **Rinomina e ricerca degli usi riconoscono `tags.get("x")`** (correzione, senza decisioni): `sostituisciNelCodice` e
   `EXPR_RE`, con i casi di prova.
2. **La qualità**: un calcolato che legge per nome un tag che non esiste prende la qualità della decisione 1 (sotto),
   e il log lo dice come oggi.
3. **Il validatore**: un calcolato che legge per nome un tag che non esiste è un rilievo, con il nome del tag
   mancante e il calcolato (decisione 2 per la gravità). Le espressioni con letture che `expression_reads` non sa
   seguire (`tags[k]` con un nome in una variabile) non si segnalano.
4. **La scheda Tags**: accanto al calcolato un segno «ingressi che non esistono», con l'elenco al passaggio del mouse
   (decisione 3).
5. **CasaDomotica**: dopo la dev, una tabella «nome vecchio → nome nuovo» per i 39 ingressi, da far approvare al
   maintainer riga per riga; poi la correzione delle quattro espressioni nel progetto del cloud, con la copia di
   sicurezza. Un nome senza un corrispondente chiaro si chiede, non si indovina.
6. CHANGELOG, NOVITA (un avviso: i calcolati con ingressi inesistenti cambiano qualità), manuale.

## Le decisioni del maintainer (04-12-2026)

Tutte e tre sulla proposta.

| | Domanda | Decisione |
|---|---|---|
| 1 | La qualità di un calcolato che legge un tag inesistente | **Bad**: il valore viene da un dato che non c'è, e col Bad di default si vede il «?». Uncertain mostrerebbe solo il pallino giallo, e il numero sembrerebbe ancora buono. |
| 2 | La gravità nel validatore | **Avviso**, non errore: un errore fermerebbe il deploy di un impianto vero (CasaDomotica compresa) per un calcolato sbagliato; il Bad sul pannello e l'avviso nell'IDE bastano a vederlo. |
| 3 | Il segno nella scheda Tags | **Sì**: un'icona d'avviso sulla riga del calcolato, con l'elenco dei nomi mancanti; un clic apre l'espressione. |

## Com'è andata (04-12-2026, sessione su `ufficio`)

- Fatti i punti 1–4 e 6. **Il punto 5 (CasaDomotica) resta da fare**, dopo la dev e col sì del maintainer: la tabella
  dei 39 nomi vecchi e nuovi, poi la correzione delle quattro espressioni nelle due copie del cloud.
- **Runtime**: `derived_quality` dà Bad quando un nome letto non è nello stato dei tag; il log dice «the derived tag is
  Bad». Il test di prima («un nome che non è un tag è neutro») è diventato quello del Bad.
- **Validatore**: l'avviso sta dopo le foglie sintetiche delle istanze, quindi `istanza.membro` conta come tag; un
  segnaposto di faceplate (`{…}`) e il proprio id non contano.
- **IDE**: `tag/ingressiMancanti.ts` porta `expression_reads` (commenti esclusi, `null` per le letture dinamiche) e
  usa le foglie del progetto; il ⚠ della scheda Tags apre l'espressione.
- **Da collaudare** (sulla prossima dev): un calcolato con `tags.get('x')` inesistente è Bad sul pannello col «?»;
  l'avviso nell'IDE; il ⚠ nella scheda Tags; «Rinomina ovunque» su un tag letto con `tags.get`.
