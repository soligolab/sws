# Seme — il gauge: anteprime nei menù di stile e lancetta, e preset pronti

**Seme, non piano d'esecuzione.** Nato il 13-12-2026, durante la prova dei gauge della dev.49. **Quando si comincia
questo lavoro, il primo passo è una sessione di plan approfondita per sviscerarne tutti i dettagli.**

## L'idea

Il maintainer, 13-12-2026: «sto provando i gauge, nei menù a tendina delle opzioni di stile e dell'indice dello
strumento vorrei vedere l'anteprima. Servirebbero poi dei preset, sempre con anteprima, e come prima scelta, che
combinano lo stile, l'indice e lo schema dei colori/font così da avere già dei setup pronti e di aspetto gradevole.
Poi l'utente può modificare a piacimento i parametri sotto, il preset è appunto solo un modo per applicare ai campi
degli stili già definiti».

Tre cose:
1. **Anteprime nei menù** «Stile del gauge» e «Forma della lancetta»: ogni voce mostra il gauge disegnato come sarà.
2. **Preset con anteprima**, primo campo della sezione «Stile»: un preset combina stile, lancetta, colori e font.
3. **Un preset scrive campi, e basta.** Dopo, ogni campo si cambia nel pannello come oggi.

## Cosa c'è oggi (misurato il 13-12-2026)

- **I due menù sono `<select>` nativi**, che non possono mostrare un disegno:
  - lo stile: `EditorShell.tsx`, sezione «stile» del gauge (`gauge_style`, cinque voci: classico, arco, anello,
    strumento, ISA-101);
  - la lancetta: `sceltaStile("gauge_needle_shape", …)` nello stesso blocco (linea, affusolata, triangolo, nessuna).
- **Un menù con anteprime esiste già**: `editor/ScegliEstremita.tsx` (le estremità dei tubi, 03-12-2026, dal collaudo
  della dev.22: «nel menù a tendina vedere l'anteprima»). Usa `components/TendinaFluttuante.tsx` (un portal, non lo
  taglia il pannello) e disegna la miniatura con lo stesso codice del canvas (`svgTubo`).
- **Il disegno del gauge è già puro**: `canvas/gauge/gaugeLayout.ts` dà forme e testi da un input, e
  `canvas/gauge/Gauge.tsx` li disegna. Una miniatura è lo stesso disegno a circa 56 px, con un valore di esempio (per
  esempio 62 su 0–100, soglie 70 e 90). Sotto i 120 px il gauge toglie da sé tacche minori e numeri
  (`GAUGE_SMALL_SIDE`): una miniatura grande non li avrebbe, e va scelto come mostrarli.
- **Cambiare stile oggi** toglie dal file i parametri uguali al valore dello stile di prima
  (`gaugeStyleChangePatch`). Un preset avrà bisogno di una regola simile: cosa toglie prima di scrivere.
- **Lo stile dà il default di ogni parametro** (`gaugeStyle.ts` / `gauge_style.rs`), e i colori «auto» seguono il
  tono della pagina. Un preset deve stare bene su pagina chiara e su pagina scura.
- **Il gauge non legge `font_family`**: i suoi testi prendono il font della pagina (`Gauge.tsx` non passa
  `fontFamily`; LVGL `gauge.rs` neanche). Le 6 famiglie ci sono (`tests/fixtures/font.json`). Un preset col font chiede
  prima il campo sui due motori.
- **LVGL non c'entra con anteprime e preset**: disegna i campi che il preset scrive. Cambia solo se entra il font.

## Le opzioni che si vedono

- **Dove vivono i preset**: una tabella nell'editor (`canvas/gauge/gaugePresets.ts`), uguale per tutti; oppure anche
  preset del progetto, che l'integratore salva dal gauge selezionato (più avanti).
- **Il preset nel file**:
  - (a) non si salva: il pannello riconosce il preset confrontando i campi, e mostra «Personalizzato» quando
    qualcosa è cambiato. Segue le parole del maintainer («solo un modo per applicare»);
  - (b) si salva un `gauge_preset` come promemoria, senza effetto sul disegno. Rischia due punti che dicono la stessa
    cosa (regola UI 2).
- **Cosa scrive un preset**: solo i campi diversi dal default del suo stile, così il pannello li mostra in grigio
  (regola dello stile come default); oppure tutti i campi, espliciti.
- **Cosa toglie prima**: tutti i parametri di disegno (un preset è un punto di partenza pulito), oppure solo quelli
  che il preset tocca.
- **Quali preset**: per esempio uno o due per stile (arco domotica, anello sobrio, manometro, ISA-101), con nomi
  da scegliere col maintainer, e l'aspetto provato su pagina chiara e scura.
- **Gli altri oggetti**: lo stesso meccanismo serve allo slider (`slider_style`) e agli oggetti del seme
  [parametri di disegno degli oggetti](2026-12-12-parametri-di-disegno-degli-oggetti.md). Si può nascere generico (un
  componente «menù con anteprima» e una tabella di preset per tipo) o partire dal gauge.

## Compatibilità

Nessun file cambia da solo: un preset scrive i campi solo quando l'utente lo sceglie. CasaDomotica non ha niente da
adeguare.
