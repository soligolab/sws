# Il pipe: diramazioni, spessore, valori sul tubo, percorso — seme

> **CONFLUITO il 01-12-2026** nel [piano unico](../plans/2026-12-01-assistente-pipe-e-foglie.md), fasi B1…B4.

> Nato il 01-12-2026 dalla pagina «Energy» di CasaDomotica. Il maintainer ha aggiunto il cavo verso il simbolo della
> TV accanto al cavo che esiste già nel faceplate della casa (casa → condizionatore). Le quattro richieste sono sue.
>
> **Stato: seme — decisione.** Quando questo lavoro comincerà, il primo passo è una sessione di plan approfondita e
> dedicata, per sviscerarne tutti i dettagli. Qui ci sono le richieste e le misure del 01-12-2026, non un progetto.

## Le quattro richieste

1. **Le diramazioni.** Un cavo che parte da un punto di un altro cavo, come il cavo della TV che si stacca dal cavo
   casa → condizionatore.
2. **Lo spessore.** Il cavo dentro il faceplate è più sottile del cavo aggiunto dopo, e il maintainer non riesce a
   renderli uguali.
3. **I valori sul tubo.** Uno o più tag del pipe (per esempio potenza e tensione), ognuno in un punto scelto lungo il
   tubo, senza label aggiunte a mano.
4. **Il percorso.** Aggiungere un tratto e trascinare un tratto esistente è difficile.

## Le misure nel codice (01-12-2026)

### 1. Diramazioni

- Un pipe si aggancia con `from_obj_id`/`from_port` e `to_obj_id`/`to_port` (`types/index.ts`). Il posto è una bocca
  di un simbolo o uno dei cinque punti del riquadro.
- `bersagli()` in `canvas/tubazioni.ts` salta i pipe (`o.type === "pipe"`): un pipe **non** si aggancia a un altro
  pipe. Il cavo della TV oggi tocca il primo cavo solo a vista. Se il faceplate si sposta, i due cavi si separano.
- Il gemello Rust è `sws-core/src/tubazioni.rs`, con i casi condivisi in `tests/fixtures/tubazioni.json`. Il pannello
  LVGL disegna il pipe in `sws-lvgl-viewer/src/tubo.rs`.
- Un caso in più: il primo cavo sta **dentro** un faceplate, il secondo sulla pagina. Un aggancio fra i due deve
  attraversare il confine dell'istanza.

### 2. Spessore

- Il campo c'è: `stroke_width`, «Spessore px» nella scheda **colori** del pannello proprietà (`EditorShell.tsx`,
  default 8). Non sta vicino a «Stile» e «Percorso».
- Con gli stili 2.5D lo spessore è `stroke_width`, poi il diametro della bocca, poi 8, moltiplicato per `larghezza`
  dello stile (`stiliTubo.ts`: per esempio `cavo` 0,55, `canale` 1,6).
- Nel faceplate il contenuto segue il riquadro dell'istanza (`canvas/faceplateLayout.ts`):
  - «fit» e il fattore `faceplate_zoom` sono una trasformazione SVG con un fattore solo. Lo spessore si scala con il
    contenuto: lo stesso numero dà un tubo più sottile se il faceplate è rimpicciolito;
  - «stretch» scala le posizioni e i punti per asse, i font per il fattore minore, **non** lo spessore.
- Per cambiare lo spessore di un'istanza sola c'è `faceplate_overrides`. Il pannello non lo offre per i pipe.
- Probabile causa nella foto: il faceplate della casa è in «fit» o ha uno zoom minore di 1. Da verificare sul
  progetto.

### 3. Valori sul tubo

- Oggi c'è **una** etichetta: `pipe_label` (testo fisso) o `pipe_label_tag` con `pipe_label_format`, al punto di mezzo
  del percorso, sopra di `pipe_label_offset` px (default 10). Il colore è `color`, la dimensione `font_size`.
- Il punto di mezzo è fisso. Non c'è un secondo valore, né la scelta del posto lungo il tubo.
- I due motori la disegnano: web in `SvgCanvas.tsx`, LVGL in `lvgl_render.rs` (`etichetta_tag`, `etichetta_offset`).
- Il tag dell'etichetta sta nell'elenco dei collegamenti (`proprieta/slotTag.ts`, effetto «etichetta»).

### 4. Percorso

- Sul canvas si trascinano i punti gialli (i waypoint, `points`).
- Nel pannello c'è la tabella dei punti con x e y, un «−» per punto e «Aggiungi punto». Il punto nuovo va **in coda**,
  40 px a destra dell'ultimo.
- Non c'è un modo per inserire un punto **nel mezzo** di un tratto, né per trascinare un **tratto** intero.
- Con `routing: "orthogonal"` gli angoli li calcola il codice. Il punto che l'utente trascina non è sempre l'angolo che
  vede.

## Le strade già visibili

1. **Diramazioni.**
   - Un aggancio nuovo «su un pipe, alla posizione t (0…1) del percorso», che segue il tubo quando si sposta.
   - Un oggetto «giunto» (un punto a T), a cui si agganciano tre pipe come a una bocca.
2. **Spessore.**
   - Lo spessore in px veri della pagina, che non segue la scala del faceplate (`vector-effect: non-scaling-stroke`
     sul web, il fattore tolto su LVGL).
   - Lo spessore fra i campi esposti dell'istanza del faceplate.
   - Il campo spostato accanto a «Stile».
3. **Valori sul tubo.**
   - Un elenco di etichette `pipe_labels: [{tag, format, t, offset}]`, con `pipe_label` attuale come prima voce.
   - Il punto `t` trascinato sul canvas lungo il tubo.
4. **Percorso.**
   - Un «+» al centro di ogni tratto (o doppio clic sul tratto) per inserire un punto.
   - Il trascinamento di un tratto, che sposta i suoi due punti insieme. In ortogonale il tratto resta orizzontale o
     verticale.
   - Clic destro su un punto: «Togli il punto».

## Da tenere presenti

- WYSIWYG (regola UI 1 di `CLAUDE.md`): ogni campo nuovo va nei due motori, web e LVGL, e nell'anteprima dell'editor.
- Una sezione per dato (regola UI 2): l'elenco delle etichette sostituisce l'etichetta attuale, non si aggiunge accanto.
- I progetti che usano già `pipe_label*` si leggono come prima. Si verifica se CasaDomotica li usa (regola
  «Compatibilità» di `CLAUDE.md`).
- I gemelli `demo-items-web` e `demo-items-lvgl` (guardia `check_demo_templates.sh`) prendono l'esempio delle
  funzioni nuove.
