# Regole UI dell'editor

> Testo spostato da `CLAUDE.md`, che ne tiene il riassunto e vale come quello.

## Regole UI dell'editor (decise dal maintainer, 2026-08-23)

1. **WYSIWYG obbligatorio.** Il ramo edit-mode di ogni oggetto sinottico DEVE usare lo stesso
   rendering del runtime — pattern: contenuto reale + `pointerEvents:"none"` + hit-rect
   trasparente per selezione/drag (come gauge/symbol/faceplate/grid). I placeholder che
   divergono per contenuto o dimensioni sono bug, non scorciatoie. Dati live veri quando
   disponibili; widget con storico: una fetch al mount, niente polling in edit. Gli effetti
   runtime (blink, motion, flusso pipe, bordo allarme, stale) si previsualizzano col toggle
   "Anteprima effetti" della toolbar, spento di default.
2. **Una sezione per dato.** Mai due punti del pannello proprietà che scrivono lo stesso
   campo; se esistono variante semplice e avanzata, sopravvive solo quella completa. Il campo
   `tag` generico compare solo sui tipi che lo usano come dato primario; per gli altri vive
   nella sezione qualità come "Tag di stato (allarme/stale/qualità)".
3. **Ciò che si crea chiede prima il nome** (2026-11-23), quando quel nome si usa altrove: id, tag,
   collegamenti (ingressi, parti, gruppi, bocche, simboli; non i rettangoli e le ellissi, che si
   nominano raggruppandoli). Annulla non crea niente. Il resto dell'IDE si allinea man mano.
   Nato dal collaudo della rc.29 sul WP630: «+ nuovo ingresso…» creava un ingresso senza nome, e
   gli ingressi «si scambiavano» fra gli effetti.
4. **Il Save sta in alto a destra, nella testata fissa del form** (2026-11-25). La testata non scorre: titolo, testo
   d'aiuto, azioni della scheda e Save. Scorre solo il contenuto sotto. Il Save resta **uno solo** e salva tutte le
   schede con modifiche (decisione del 22-09-2026, confermata il 25-11). La conferma è una **barra verde** ben
   visibile. Il resto dell'IDE si allinea man mano. Nato dal collaudo della 2.27.0-dev.3: il «Salvato» della pagina
   Utenti, piccolo nella colonna «Aggiornato», il maintainer l'ha visto al terzo tentativo; nella scheda Tags le righe
   scorrevano sotto il pulsante. **Con un pannello collegato** (collaudo della dev.52, 18-12-2026) la barra dice «valgono
   sul pannello» solo dopo un deploy riuscito. Se il pannello rifiuta il deploy del Save, la barra è gialla, col motivo
   e il pulsante «Deploy…»: nessuna finestra a ogni Save.
