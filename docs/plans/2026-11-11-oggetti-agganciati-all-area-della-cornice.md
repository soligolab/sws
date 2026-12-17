# Oggetti agganciati all'area della cornice — piano

> **Stato: verifica** (codice fatto il 16-12-2026, ramo `feat/area-anchor`; collaudo AA-1…AA-8 aperto). Sessione di
> plan del 16-12-2026. Parte della fase 5 del piano
> [aspetto grafico unificato](../archive/2026-12-06-aspetto-grafico-unificato.md). Non vuole misure sul pannello.

## La decisione del maintainer (16-12-2026)

**Gli oggetti li riscrive l'editor.** Un oggetto ha un campo di aggancio. Quando la cornice cambia, l'IDE sposta o
allunga gli oggetti nelle pagine che la usano, con Annulla. `x` e `y` restano assoluti. Il runtime web e il pannello
LVGL non cambiano. In più, la calamita sugli angoli interni dell'area.

## Le misure nel codice (16-12-2026)

- **Niente è stato rinominato**: `sws-web/src/cornici.rs` con `Cornice`, `Fascia`, `area_libera` (`:241-263`). L'area
  ha sempre `x = 0` e la larghezza della cornice: non ci sono fasce laterali.
- **La cornice cambia in più punti, ma tutti passano da `updatePageProps` / `updatePagesProps`**
  (`sws-editor/src/store/index.ts:2011-2040`): le altezze delle fasce (`cornici/ProprietaCornice.tsx:88-99`), la
  misura (`formatoProgettoAzioni.ts:33`, `:74`, `:85`), «Cambia risoluzione» (`store/index.ts:2021`).
- **La cornice è una pagina dello store** con `kind: "cornice"`; le pagine che la usano sono altre pagine. Riscrivere
  gli oggetti vuol dire toccare e salvare anche quelle.
- **Un precedente c'è**: `scalaCornice` (`scala/scalaPagina.ts:170-198`) fa seguire il bordo basso agli oggetti del
  piede, ma solo per gli oggetti della cornice.
- **La calamita esiste** (`canvas/SvgCanvas.tsx:1527-1675`: altri oggetti, pagina, guide, griglia). I bordi delle
  fasce non sono fra i candidati, anche se le righe tratteggiate si disegnano (`:2174`, `:2181`).
- **Gli oggetti non hanno un campo di aggancio** (`synoptic.rs`: solo `motion_anchor` e `text_anchor`).
- **Nei template**: 18 su 18 hanno una cornice; 90 pagine su 98 la usano, con 1 704 oggetti.
- Dall'11-11 altro codice dipende dall'area: gli sfondi generati (`ai/background_size.rs`), la planimetria
  (`ai/floor_plan_tool.rs`), gli sfondi a misura per il pannello (`sized_image.rs:152-200`).

## Le scelte di default della sessione

1. **Il campo è `area_anchor`**: un elenco di bordi dell'area fra `top`, `bottom`, `left`, `right`. L'oggetto tiene
   la distanza dai bordi elencati. Due bordi opposti: l'oggetto si allunga. Tutti e quattro: riempie l'area.
   Assente: nessun aggancio dichiarato.
2. **Quando la cornice cambia, l'IDE chiede**: «Adattare le N pagine che usano questa cornice?». Con il sì, un
   oggetto con `area_anchor` segue i suoi bordi; un oggetto senza segue il bordo alto dell'area (si sposta di quanto
   cambia la testata). Con il no, niente si sposta, come oggi. Un solo passo di Annulla.
3. **Il calcolo è una funzione pura** in TypeScript, `reanchor(objects, areaBefore, areaAfter)`, con i casi in
   `tests/fixtures/cornici.json`. Il runtime porta solo il campo nel modello, senza usarlo.
4. **La calamita**: i due bordi delle fasce e i quattro angoli interni entrano fra i candidati. Un oggetto lasciato
   su un angolo riceve l'aggancio a quei due bordi; il pannello proprietà lo mostra e lo fa cambiare.
5. **Chi non ha la cornice non cambia**: finestre, faceplate, pagine di boot.

## Le fasi

- **C1 — il campo e il calcolo.** `area_anchor` nei modelli (TS, `synoptic.rs`, `model.rs` del pannello, schema),
  `reanchor` con la fixture e i test.
- **C2 — il cambio della cornice.** L'aggancio in `updatePageProps` / `updatePagesProps`, la domanda, la riscrittura
  e il salvataggio delle pagine che usano la cornice, Annulla.
- **C3 — la calamita e il pannello proprietà.** I candidati nuovi in `SvgCanvas.tsx`, la sezione «Aggancio all'area»
  (una sola, regola «una sezione per dato»), il segno sull'oggetto in modifica.
- **C4 — l'assistente, le prove, i documenti.** Lo schema e la regola del prompt (sfondi e oggetti di bordo); una
  pagina del validatore con la sezione nel README; il manuale; `NOVITA.yaml`; le voci di collaudo.

## Com'è stato fatto (16-12-2026)

- **La domanda è un riquadro, non una finestra.** I campi delle fasce scrivono a ogni tasto: una finestra a ogni
  tasto non si può usare. Lo store ricorda l'area prima del primo cambio (`frameAreaBaseline`). Le proprietà della
  cornice mostrano il riquadro con «Adatta N pagine» e «Lascia le pagine come sono».
- **Dopo un Annulla dell'adattamento il riquadro non torna.** Per riaverlo si cambia di nuovo la cornice.
- **«Cambia risoluzione» non passa da qui**: scala già le pagine da sé, e non registra nessuna area.
- **Un oggetto fatto di punti** (linea, polilinea, tubo) con due bordi opposti si sposta e non si allunga.
- **L'aggancio dall'angolo** si scrive solo a chi non ne ha uno, e mai per l'angolo in alto a sinistra.
- **Non fatto**: il segno dell'aggancio sull'oggetto in modifica (fase C3). L'aggancio si legge nel pannello proprietà.
- **Non provato a mano nell'IDE**: i test coprono il calcolo e lo store; il riquadro, la sezione e la calamita
  aspettano il collaudo AA-1…AA-6.

## Ultracode

Spento: quattro fasi in sequenza sugli stessi file.

## CasaDomotica

Niente da adeguare: il campo è nuovo e facoltativo, e niente si sposta senza il sì alla domanda. Proposta possibile
dopo C4: agganciare gli sfondi giorno/notte delle pagine all'area.

## Verifica

1. I casi della fixture: un bordo, due bordi vicini, due opposti, quattro, nessuno; testata, piede, misura.
2. Nell'IDE: cambiare la testata di un template da 56 a 80 px; le pagine si adattano; Annulla le riporta.
3. La guardia `oggetti_nelle_fasce` resta verde dopo l'adattamento.
4. La definition of done intera. Una prova sul pannello: lo sfondo a misura si rigenera senza rallentare l'apertura.

---

## Il seme, com'era

> **Seme — decisione.** Nato l'11-11-2026 durante il collaudo della 2.26.0-rc.12 sul WP630 (test dell'assistente su
> Montagna). **Quando questo lavoro comincerà, il primo passo è una sessione di plan approfondita e dedicata** per
> sviscerarne tutti i dettagli: qui ci sono solo l'idea e le misure di oggi.

## L'idea

Richiesta del maintainer: «sarebbe da introdurre uno snap agli angoli interni in modo che se ridimensiono il frame
vengano riposizionati lo sfondo e gli oggetti».

Oggi una pagina con cornice ha uno spazio utile, l'**area interna**: quello che resta fra testata e piede. Se si cambia
l'altezza della testata o del piede, o la misura della cornice, quello che sta nella pagina non si sposta. Un oggetto
che prima stava sotto la testata ci finisce dentro, oppure resta un vuoto.

L'idea è che un oggetto (o uno sfondo) possa dichiararsi **agganciato** a uno o più angoli dell'area interna. Allora,
cambiando la cornice, l'oggetto si sposta (o si allunga) con l'area.

## Cosa c'è oggi nel codice (misura dell'11-11-2026)

- La cornice ha `larghezza`, `altezza`, `testata.altezza`, `piede.altezza` (`sws-web/src/cornici.rs`, `Cornice` e
  `Fascia`). L'area interna si calcola già: `area_libera(c)` → `Area { x, y, w, h }`.
- **Lo sfondo di pagina segue già l'area.** `sfondo_immagine` della pagina diventa un rettangolo `ID_SFONDO_AREA` largo
  quanto la cornice e alto quanto l'area, ricalcolato a ogni composizione (`sfondo_area`). Cambiando la cornice, lo
  sfondo si adatta da solo.
- **Gli oggetti no.** Hanno `x`, `y`, `width`, `height` assoluti in pixel di pagina. Un `rect` con `bg_image` usato come
  sfondo (come fa l'assistente quando cicla più foto giorno/notte) è un oggetto qualunque, e non segue l'area.
- La guardia c'è: `oggetti_nelle_fasce` segnala chi invade una fascia, e l'editor mostra le fasce in modifica
  (`sws-editor/src/cornici/fasce.ts`). Ma segnala soltanto: non sposta niente.
- L'assistente riceve `area_libera` in `leggi_progetto` e nelle cornici (`ai/tools.rs`, `ai/prompt.rs`) e ha la regola
  di stare dentro. Coordinate assolute anche per lui.

## Le domande per la sessione di plan

1. **Dove si scrive l'aggancio.** Un campo dell'oggetto (per esempio `ancora: [alto, sinistra]` o «riempi l'area»),
   oppure una regola implicita per tutti gli oggetti di una pagina con cornice (coordinate relative all'area invece
   che alla pagina)? La seconda cambia il significato di `x`/`y` per tutti i progetti esistenti.
2. **Spostare o allungare.** Agganciato a un angolo: l'oggetto si sposta. Agganciato a due angoli opposti: si allunga.
   Serve anche «centrato nell'area»?
3. **Quando si applica.** Solo nell'editor, quando si ridimensiona la cornice (gli oggetti si riscrivono nel file), o a
   ogni composizione nel runtime (il file non cambia, il runtime calcola)? La prima tiene il formato com'è e funziona
   uguale sui due motori; la seconda va fatta due volte, web e LVGL.
4. **Lo snap nell'editor.** Trascinando un oggetto vicino a un angolo dell'area interna, l'editor lo aggancia (calamita)
   e registra l'aggancio?
5. **L'assistente.** Se l'aggancio esiste, l'assistente dovrebbe usarlo per gli sfondi e per gli oggetti di bordo.
6. **Faceplate e pagine-finestra.** Le pagine-finestra non hanno cornice: l'aggancio vale anche per i bordi della
   finestra?
