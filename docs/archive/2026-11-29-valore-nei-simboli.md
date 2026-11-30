# Il valore nei simboli — una parte che scrive il valore di un tag (29-11-2026)

> **In archivio dal 30-11-2026.** **FATTO**, in `main` il 29-11-2026 (`54cc8b36`), uscito nella `2.28.0-dev.13`; collaudo in sospeso. La parte `value` che scrive il valore di un tag nel simbolo, web e LVGL, editor e assistente. Le voci sono in `COLLAUDI_IN_SOSPESO.md`, sezione dev.13 (IDE nel cloud).

**Stato: fatto, da collaudare** (29-11-2026 notte, squash in `main`; la dev la decide il maintainer). Cosa è andato diverso dal piano è in «Com'è andata», in fondo. Prima: Richiesta del maintainer, 29-11-2026, durante il collaudo della dev.12: «alla prossima attività di
coding implementa anche la scrittura di valori nei simboli per il caso di questo simbolo», poi «prepariamo ora il
plan». Si fa dopo la chiusura del collaudo della dev.12 (e del suo eventuale ramo `fix/collaudo-dev12`), in un ramo
`feat/symbol-value-part` da `main`, e esce in una dev sua.

## Il caso

Il simbolo «Televisione» di CasaDomotica (TC620_Verticale): una TV al plasma fotografica, spenta (schermo nero, spia
spenta) o accesa (schermo azzurro, spia accesa). Quando è accesa, sullo schermo si vede il consumo in W con un font a
7 segmenti rosso. Le due foto le fa già l'assistente (sessione 3 del
[piano dell'assistente dei simboli](../plans/2026-11-23-assistente-dei-simboli.md)); il consumo, oggi, no.

## Cosa c'è oggi (misurato il 29-11-2026)

- **Un simbolo non sa scrivere un valore.** Le parti vive sono `level`, `rotor`, `needle`, `lever`, `lamp`, `slide`,
  `vibrate`, `pulse`, `signal` (`TIPI_PARTE` in `sws-core/src/simboli_prj.rs`), più gli effetti. Nessuna mostra il
  valore di un tag come testo. Il consumo oggi va messo nella pagina, come oggetto testo sopra il simbolo.
- **Le parti** si dichiarano con `Op::Parte { id, kind, geo }` e si compilano in `ParteLib`
  (`sws-core/src/simboli_lib.rs`). Il valore di ogni parte si calcola da `valori_parti` (Rust,
  `sws-core/src/symbol_behaviour.rs`) e dal suo gemello `valoriParti` (web, `sws-editor/src/symbols/lib/libreria.ts`),
  con i casi condivisi nella fixture che legge il test di `symbol_behaviour.rs`.
- **La condizione** esiste già per gli effetti: `FxWhen { op, value }` con `holds()` (Rust) e `fxHolds()` (web), su un
  `input` che è una parte o un `Op::Ingresso`.
- **I font a 7 e 14 segmenti** ci sono già, su tutti e due i motori: `segmenti7` e `segmenti14` in
  `sws-editor/src/font/famiglie.ts` (DSEG, `public/fonts/`), e `lvgl_font::per(famiglia, grassetto, px)` su LVGL. Un
  carattere che il font non ha (la «W») ripiega su Sans, sul web come su LVGL.
- **Il disegno**: il web mette ogni strato in un `<g>` (`SimboloLib.tsx`); LVGL fa un'immagine per strato
  (`simbolo_lib.rs`, `PezzoStrato`, e la parte viva in `lvgl_render.rs`, `SignalLib`).
- **Il legame nella pagina** di una parte è `ParteLegata { tag, value, min, max }` (`types/index.ts`), nella sezione
  «Collegamenti» del pannello proprietà.
- **Unità e decimali di un tag** li prendono già testi, tabelle e indicatori (`descrizioniDeiTag` e `dalTag` in
  `sws-editor/src/tag/forma.ts`; su LVGL il test `il_valore_della_riga_ha_decimali_unita_e_soglie_come_il_web`).

## Le decisioni del maintainer (29-11-2026)

1. **La visibilità è una condizione su un ingresso**, come gli effetti: «visibile quando `<ingresso>` `<op>`
   `<valore>`». L'ingresso può essere quello del valore (W > 5) o un altro (accesa = 1). Senza condizione il valore si
   vede sempre.
2. **L'unità sta piccola, accanto al numero**: il numero nel font scelto, l'unità dopo, più piccola, in Sans, dello
   stesso colore. Una casella «Mostra l'unità».
3. **Unità e decimali vengono dal tag** legato nella pagina, come per testi e indicatori. Il simbolo può fissare i
   decimali (per esempio 0 per i W).

## Il lavoro

1. **Il formato** (`sws-core`):
   1. `value` in `TIPI_PARTE`; `ParteLib::Value { id, x, y, w, h, font?, color?, align?, decimals?, show_unit,
      show_when? }`, con `show_when: { input, op, value }` (riusa `FxWhen`).
   2. Il compilatore: la parte `value` non disegna niente nello strato. I suoi testi stanno **sopra tutto il
      disegno**, nell'ordine delle parti. Il validatore controlla il riquadro, il colore e l'ingresso di `show_when`
      (che deve esistere, come per gli effetti).
   3. `valori_parti`/`valoriParti`: per `value`, il testo da mostrare (numero formattato, oppure il testo di un tag
      stringa) e `visible`. Valore assente o non leggibile: «--». Casi nuovi nella fixture condivisa.
2. **Il web** (`SimboloLib.tsx`): un `<text>` SVG nel riquadro, corpo = altezza del riquadro, allineato con `align`;
   l'unità in un `<tspan>` al 50 %, in Sans. Nascosto quando `show_when` non vale.
3. **LVGL** (`simbolo_lib.rs`, `lvgl_render.rs`): un `lv_label` per parte sopra le immagini degli strati, alla scala
   del simbolo, con `lvgl_font::per(font, false, px)`, colore e allineamento, testo tagliato al riquadro. L'unità più
   piccola: un secondo label accanto. Nascosto quando `show_when` non vale. Stesso testo del web (gemelli con i casi
   condivisi).
4. **L'editor dei simboli**:
   1. «+ Valore» crea la parte e **chiede prima il nome** (regola 3 dell'editor in `CLAUDE.md`).
   2. Nel pannello: font (le famiglie dell'IDE), colore, allineamento, decimali (vuoto = dal tag), «Mostra l'unità»,
      «Visibile quando» (ingresso, operatore, valore: come la condizione degli effetti).
   3. WYSIWYG (regola 1): in modifica si vede il testo vero, col valore di prova dell'ingresso nella scheda «Prova»; il
      riquadro si sposta e si ridimensiona come le altre parti.
5. **Il legame nella pagina** (`Collegamenti.tsx`): la parte `value` si lega a un tag come le altre; unità e decimali
   dal tag (`dalTag`).
6. **L'assistente dei simboli**:
   1. lo schema di `disegna_simbolo` (`symbol_draw.rs`) dichiara la geometria di `value`;
   2. il prompt (`SYMBOL_EDITOR` in `prompt.rs`): un numero da mostrare è una parte `value`, **mai** cifre disegnate
      come forme. Il font lo mette solo se la persona lo chiede; altrimenti resta vuoto (Sans), e si cambia a mano nel
      pannello. Il maintainer: «il font a 7 segmenti è un esempio, può essere che non lo specifico e poi edito a mano
      il font»;
   3. l'intervista e la scheda (`scheda_simbolo`): un ingresso numerico da mostrare diventa una parte `value`;
   4. con le foto, `place` (`symbol_photos.rs`) lascia le parti `value` sopra la foto.
7. **L'esempio** sta in un template (regola 4 di CasaDomotica in `CLAUDE.md`), per esempio un simbolo con un valore
   nei gemelli `demo-items-web`/`-lvgl`. Non in CasaDomotica.
8. `CHANGELOG.md`, `NOVITA.yaml` (it/en), il capitolo dei simboli nel manuale se ne parla.

## CasaDomotica

Nessuna compatibilità da adeguare: è un tipo di parte nuovo e facoltativo. **Da proporre** al maintainer dopo il
rilascio: la parte `value` nel simbolo «Televisione», legata al tag dei W della sua presa, con «visibile quando» sullo
stato acceso. Si fa solo col suo sì, con la copia di sicurezza.

## Verifica

- I test di formato, compilatore e validatore; i casi condivisi di `valori_parti` (testo, unità, decimali, «--»,
  `show_when` vero e falso) verdi su Rust e web.
- La definition of done di `CLAUDE.md`, con `./scripts/check_static.sh` (guardia dei template compresa).
- Collaudo:
  1. nell'editor dei simboli del cloud: «+ Valore» chiede il nome; il testo si vede in modifica col valore di prova;
  2. l'assistente, col prompt della TV, mette una parte `value` sullo schermo e non disegna cifre;
  3. sul pannello (web e LVGL): il valore cambia col tag, ha i decimali scelti e la «W» piccola, e sparisce a TV
     spenta.

## Com'è andata (29-11-2026, notte)

Fatto tutto il lavoro dei punti 1–8, in un ramo `feat/symbol-value-part` squashato in `main`. Le differenze dal
piano:

1. **La scheda ha `values`** (punto 6.3): un ingresso `number` e il suo riquadro in unità del simbolo, con font,
   colore, decimali e `show_when`. SWS mette la parte da sé in `symbol_sheet::complete`, come ingressi ed effetti:
   il modello non scrive la parte. Nella scheda della chat la persona sceglie ingresso e font; il resto
   nell'editor.
2. **Il riquadro si sposta solo coi numeri** (x, y, w, h nel pannello), non trascinandolo sulla tela: nessuna
   forma lo porta. Se al collaudo serve il trascinamento, è un punto del ramo delle anomalie.
3. **Un ingresso sì/no scritto** dà «1» o «0»; un tag stringa, il suo testo.
4. **I decimali** si arrotondano con `format!("{:.N}")` in Rust e `toFixed(N)` sul web: possono dare due cifre diverse
   solo su un valore esattamente a metà fra due (per esempio 0,125 con 2 decimali). I casi comuni li evitano.
5. **Un tag mai ricevuto** è «--» su tutti e due i motori, per i soli valori: le altre parti restano come prima.
6. **In LVGL** il numero e l'unità stanno in una riga flex, allineati in basso: sul web condividono la linea di base.
   La differenza è di uno o due pixel.
