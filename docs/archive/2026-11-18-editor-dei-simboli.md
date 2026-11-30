# L'editor dei simboli — piano

> **In archivio dal 30-11-2026.** **FATTO** nelle fasi 1, 2, 3, 6, 7 e 8 (19-22-11-2026, fino alla `2.26.0-rc.23`), poi continuato dal piano dell'assistente dei simboli. Il formato `sym:` non si fa (decisione del 21-11). Il residuo (i pezzi generici e le regole della fase 4, le animazioni della fase 5 non ancora fatte, la sfocatura) è nel seme `semi/2026-11-03-libreria-simboli-piu-ricca.md`, aggiunta del 30-11-2026.

> **Piano, in corso.** Nato il 18-11-2026 dalla sessione di plan sull'«Aggiunta del 18-11-2026» del seme
> [libreria dei simboli più ricca](../plans/semi/2026-11-03-libreria-simboli-piu-ricca.md), con le decisioni del maintainer qui
> sotto. Le fasi dopo la prima si riverificano col maintainer prima di aprire il ramo.

## Contesto
Appunti di una riunione del maintainer (18-11-2026), registrati nel seme della libreria.
Oggi **non esiste un editor**: i simboli del progetto (`prj:`) nascono solo dall'assistente come *descrizione* a
vocabolario chiuso (4 forme, 42 materiali, niente raster), i `custom:` sono SVG fissi, e il comportamento sta
sull'oggetto in pagina (`symbol_states`, `symbol_spin`, `symbol_parts`) con cinque parti vive fisse.

**Decisioni del maintainer (18-11-2026):**
1. **Editor completo**: prima la **struttura** (ingressi: quanti, di che tipo, parametri), poi la grafica.
2. La grafica si **disegna** con strumenti di modifica grafica, si **importa da SVG** o la **genera l'IA**.
3. **Ingressi e parametri sono la stessa cosa**: ogni ingresso, in pagina, si collega a un tag **o** si fissa a un valore.
4. Il comportamento sta **nel simbolo**; in pagina si collega solo un valore per ingresso.
5. **Foto sotto, pezzi sopra**: un'immagine fotorealistica (PNG/JPG/WebP) fa da sfondo; sopra, pezzi vettoriali o
   ritagli PNG che cambiano colore, ruotano, si riempiono.
6. **SVG importato esploso, coi colori suoi** (filtri, testo, script tolti); un simbolo duplicato dalla libreria
   tiene i materiali e quindi segue lo stile di progetto.
7. **Su PC**: export/import del simbolo come file **e** una libreria personale/aziendale condivisa fra i progetti.
8. Effetti difficili (neon, sfocatura, bollicine, fumo, fuoco) **in una fase loro, dopo**.

**Seconda tornata di decisioni (18-11-2026).** L'idea, nelle parole del maintainer: «il cliente quasi mai si accontenta
dell'aspetto dei simboli esistenti, quindi dalla libreria deve poterne creare uno da zero o editare quello esistente».
9. **Modificare un simbolo della libreria crea una variante che lo sostituisce in tutto il progetto**: le pompe già in
   pagina prendono il nuovo aspetto, anche quelle messe dopo. «Torna all'originale» cancella la variante. La libreria
   di SWS non si tocca.
10. **La variante conserva il comportamento**: le parti vive del simbolo di libreria (corpo colorato per stato, girante,
    livello, lancetta, leva, spie) diventano pezzi e ingressi già configurati, e **i tag già collegati in pagina restano
    collegati**.
11. **La fase 1 è «libreria modificabile»**: aprire un simbolo della libreria o uno vuoto, struttura, strumenti di
    base, comportamento conservato, salvare, vederlo su web e LVGL. La libreria personale resta in fondo (fase 7);
    nel frattempo c'è l'export `.swsym`.

12. **«Salva come…» per derivare simboli diversi** (maintainer, 18-11-2026: «pensa al caso di un impianto con pompe
    diverse»). Da qualunque simbolo — di libreria, variante o `sym:` — si salva un simbolo nuovo col suo nome, senza
    toccare l'originale. Se l'editor è stato aperto da un oggetto in pagina, quell'oggetto passa al simbolo nuovo; gli
    altri restano come sono, e l'editor propone di passare anche gli oggetti selezionati o quelli che usano lo stesso
    simbolo nella pagina.

## La variante di un simbolo di libreria
- Un `sym:` può dichiarare `overrides: "lib:<famiglia>/<slug>"`. La risoluzione dei simboli (`symbols/lib/libreria.ts`
  sul web, il caricamento dei simboli nel viewer LVGL) guarda prima le varianti del progetto: un oggetto con
  `symbol: "lib:…/pompa"` (o un suo alias storico `replaces`) disegna la variante. Una sola variante per simbolo.
- **Le parti vive restano quelle di oggi nella fase 1**: la conversione porta `level`, `rotor`, `needle`, `lever`,
  `lamp` e il corpo come **pezzi di tipo storico**, con la stessa geometria e lo stesso id, disegnati dal codice che
  i due motori hanno già (`SimboloLib.tsx`, `RotoreLib`/`PernoLib`/`LivelloLib`/`SpiaLib` in LVGL). L'editor ne
  modifica disegno, posizione e perno. I pezzi generici con regole e animazioni (fasi 4–5) si aggiungono accanto; un
  pezzo storico si potrà convertire in generico quando le fasi 4–5 ci sono.
- **«Salva» e «Salva come…»**: su un simbolo di libreria «Salva» crea (o aggiorna) la variante che lo sostituisce;
  su un `sym:` aggiorna quel simbolo. «Salva come…» crea sempre un `sym:` nuovo, senza `overrides`, che è una copia:
  non segue più il simbolo da cui è nato. Le pompe diverse di un impianto sono così simboli fratelli, ognuno nella
  galleria del progetto.
- **I collegamenti in pagina restano validi**: gli ingressi della variante (e di ogni simbolo derivato) dichiarano da quale campo dell'oggetto
  leggono quando l'oggetto non ha `symbol_inputs` (`from: state_tag | alarm_tag | symbol_states | symbol_spin |
  symbol_parts.<id> | fill_level_tag`). Così un oggetto già configurato funziona senza essere toccato; il pannello
  proprietà mostra comunque una sezione sola («Ingressi»), che scrive nei campi storici finché il simbolo è una
  variante di libreria.
- **Misura e attacchi**: se la variante cambia proporzioni, gli oggetti già in pagina tengono il loro riquadro e il
  simbolo si adatta (come «adatta proporzioni» oggi); se sposta gli attacchi dei tubi, l'editor avvisa con il numero
  di tubi collegati.
- **Aggiornamenti della libreria di SWS**: una variante non segue più l'originale. L'editor lo dice; «Torna
  all'originale» è la strada per riprenderlo.
- **Pannelli vecchi**: un pannello che non conosce i `sym:` non disegnerebbe le varianti. Il deploy controlla la
  versione del runtime e avvisa prima di mandare un progetto con simboli `sym:`.

## Il formato nuovo: `SymbolDef` (famiglia `sym:`)
La *descrizione* dei `prj:` non basta (colori chiusi, niente raster): si affianca un formato nuovo; `lib:`, `prj:` e
`custom:` restano come sono e funzionano come oggi. Codice e chiavi in inglese.
- **Dove sta**: nel progetto, `symbols/<slug>/symbol.yaml` + i file grafici accanto (`*.png|jpg|webp`). Viaggia col
  deploy come le altre risorse del progetto.
- **Struttura**: `view_box`, `label {it,en}`, `category`, `ports[]` (attacchi dei tubi, come i `custom:`),
  `inputs[]` con `name`, `kind` (`bool` | `number` | `enum` | `text` | `color`), `default`, `min/max/unit`,
  `options[]` per gli enum, `label {it,en}`.
- **Grafica**: lista ordinata di **elementi** — `image` (file raster, rettangolo, opacità), `shape` (`rect`, `circle`,
  `ellipse`, `line`, `polyline`, `polygon`, `path`, gradienti lineari/radiali) con colori propri **oppure** `mat`/`shade`
  (per seguire lo stile di progetto), `group` con trasformazione.
- **Pezzi**: un `group` (o un'`image` ritagliata) può essere un **pezzo**: `id`, `anchor`, `rules[]`, `anim?`.
  - **regola**: `when {input, is: true|false|eq|gte|lte|between|in, value?}` → `color`, `visible`, `opacity`, `blink`,
    `image` (foto alternativa); vince la prima che vale;
  - **animazione** (una per pezzo): `rotate` (spin o per valore), `oscillate`, `vibrate`, `pulse`, `fill`
    (finestra + verso), `move` (spostamento per valore); `scroll` e gli effetti difficili più avanti.
- **Compilazione** (Rust, `sws-core/src/symbol_def.rs`, nuovo): `SymbolDef` → SVG a strati nel formato rigido che
  web e LVGL già sanno dividere (`<g id data-layer>` uno per riga), più una voce di manifesto con `inputs`, `pieces`
  e `images` (`#[serde(default)]`, così i pannelli vecchi ignorano). Le immagini **non** finiscono dentro l'SVG: sono
  strati a parte, disegnati dai motori in modo nativo.
- **Sicurezza**: liste bianche come `free_symbol.rs` (elementi, attributi, niente `href` esterni, niente script/stile),
  limiti di misura (elementi, byte, lato) e per le immagini (formato, pixel, MB).
- **Valutatore condiviso**: `sws-core/src/symbol_behaviour.rs` + gemello `sws-editor/src/symbols/def/behaviour.ts`,
  fixture `tests/fixtures/symbol-pieces.json` (valori degli ingressi, t_ms → colore, visibile, opacità, angolo,
  spostamento, riempimento, immagine). Solo curve lineari/triangolo/gradino.
- **In pagina**: oggetto `symbol` con `symbol: "sym:<slug>"` e nuovo campo `symbol_inputs:
  Record<input, {tag?: string, value?: any, min?, max?}>` (tag **o** valore fisso). Specchi: `types/index.ts`,
  `synoptic.rs`, `model.rs`, `synoptic_schema.rs`, `validate.rs`, `collectTagIds.ts`, `slotTag.ts`, rinomina dei tag.
  **Una sezione per dato**: per un `sym:` il pannello mostra solo «Ingressi» (uno per riga: tag oppure valore), e
  nasconde Stato, Rotazione, Parti, livello.

## Rendering
- **Web** (nuovo `symbols/def/SymbolDefSvg.tsx`, riusato da canvas, viewer ed editor — WYSIWYG): `<image>` per le foto,
  `<g>` per i pezzi con `transformOrigin` = ancoraggio, keyframe nuovi `sws-osc`, `sws-vib`, `sws-pulse` accanto a quelli
  di `SvgCanvas.tsx` (~2049). Animazioni a tempo solo con `!isEditMode || previewEffects`; `data-anim` per
  `prefers-reduced-motion`.
- **LVGL** (`sws-lvgl-viewer`): strati vettoriali come oggi (resvg → `lv_canvas`, `simbolo_lib.rs`); **le foto con il
  decodificatore degli sfondi di pagina** (il runtime prepara la variante alla misura dell'oggetto, come
  `sfondi-alla-misura`); spin e oscillazione a fotogrammi con perno (come `RotoreLib`, budget), rotazione per valore con
  `transform_angle` (come `PernoLib`), vibrazione con `set_pos`, opacità/visibile/lampeggio con `img_opa`, riempimento
  generalizzato da `LivelloLib`, colore con la cache generalizzata da `CacheCorpo`. Budget di memoria **per pagina**,
  fissato misurando sul TY570. Misure M2 già note (WP630): fotogrammi 0,88 ms, `transform_angle` 1,77 ms.
- **Testo** (ingressi `text`): resvg sul pannello non ha font → il testo si disegna come etichetta LVGL sopra il simbolo,
  non dentro l'SVG. Da confermare in fase 4.

## L'editor
Spazio di lavoro a tutto schermo, `sws-editor/src/symbols/editor/`, stato `symbolEditor` nello store, **annulla
locale**. Si apre da Strumenti ▸ Simboli (`LeftPanel.tsx`, `RamoSimboli`: «+ Nuovo», «Modifica» sui `sym:`,
«Duplica nell'editor» su `lib:`/`prj:`/`custom:`) e da «Modifica simbolo» nel pannello proprietà.
- **Scheda Struttura**: nome, categoria, misura, ingressi (aggiungi, tipo, default, intervallo, unità, opzioni),
  attacchi dei tubi.
- **Scheda Grafica**, con gli **strumenti**: seleziona/sposta/ridimensiona/ruota, rettangolo, ellisse, linea, polilinea,
  tracciato con modifica dei nodi, immagine; riempimento/contorno/gradiente col selettore colori o un materiale; ordine,
  raggruppa/separa, allinea e distribuisci, griglia e calamita, zoom; albero degli elementi a sinistra.
  - **Importa SVG** (file o incolla): ripulito ed esploso in elementi e gruppi, colori suoi.
  - **Importa foto** (PNG/JPG/WebP) come sfondo o come ritaglio-pezzo.
  - **Duplica dalla libreria**: la descrizione del `lib:` (`tests/fixtures/simboli-descrizioni.json`, servita con
    `include_str!` da `GET /api/simboli/library/{family}/{slug}/description`) compilata e importata con `mat`/`shade`
    intatti (segue lo stile di progetto). Le due violazioni note della libreria si correggono nella copia.
- **Scheda Comportamento**: «Fai un pezzo» da una selezione, croce dell'ancoraggio trascinabile, regole per ingresso,
  animazione dal menù con i suoi parametri.
- **Anteprima**: un controllo per ingresso (interruttore, cursore, menù, testo) che pilota il simbolo; «Anima» accende
  le animazioni a tempo.
- **Genera con l'IA** (pannello dedicato nell'editor): «disegna» → SVG (strada `free_symbol`/`custom:` dell'assistente,
  ora importato esploso), «foto» → immagine (lo scopo «Sfondi» con FLUX.2, già c'è), «modifica» → l'IA riceve il
  `SymbolDef` aperto e restituisce la versione nuova, mostrata nell'editor prima di accettare.
- **File**: «Esporta» scarica un pacchetto `<slug>.swsym` (zip: `symbol.yaml` + immagini); «Importa» lo legge.
- **Libreria personale/aziendale**: nel cloud per account o azienda, nell'IDE locale una cartella accanto ai progetti;
  i simboli salvati lì compaiono in tutti i progetti come famiglia a parte e si copiano nel progetto all'uso (il
  pannello non dipende dalla libreria). Le domande sul cloud (chi vede cosa, azienda) si chiariscono a inizio fase 7.
- Salvataggio con rotte nuove `GET/PUT /api/project/symbols/<slug>` (versionate come le altre), anteprima con
  `POST /api/symbols/compile`. «Usato da N oggetti» visibile. Testi in `i18n/{it,en}.json` sotto `symbolEditor.*`.

## Fasi (un ramo per fase, annidati se il collaudo arriva dopo)
| # | Ramo | Cosa provi alla fine |
|---|---|---|
| 1 | `feat/symbol-def` | formato `sym:` e rotte; editor con **Struttura** (ingressi e tipi); **apri un simbolo della libreria** (diventa variante, parti vive conservate) **o uno vuoto**; strumenti di base (seleziona, sposta, ridimensiona, rettangolo, ellisse, tracciato semplice, colore o materiale, ordine, annulla); salva e **«Salva come…»** (una seconda pompa diversa, l'oggetto da cui si è aperto l'editor passa a lei); le pompe già in pagina cambiano aspetto e restano collegate; in pagina «Ingressi» con tag o valore; uguale su web e LVGL; «Torna all'originale» |
| 2 | `feat/symbol-editor-tools` | gli strumenti grafici completi (nodi dei tracciati, gruppi, allinea, gradienti, griglia, calamita); **Importa SVG** esploso; export/import `.swsym` |
| 3 | `feat/symbol-photo` | foto di sfondo e ritagli PNG; web e LVGL (variante alla misura); prima misura di memoria sul TY570 |
| 4 | `feat/symbol-behaviour` | pezzi generici, ancoraggio, regole (colore, visibile, opacità, lampeggio, foto alternativa), anteprima con i controlli; uguale sul pannello; testo come etichetta LVGL; conversione dei pezzi storici in generici |
| 5 | `feat/symbol-anim` | rotazione (continua e per valore), oscillazione, vibrazione, pulsazione, riempimento, spostamento sui due motori; «Anteprima effetti»; pagina «Laboratorio simboli» in CasaDomotica misurata sul TY570 |
| 6 | `feat/symbol-ai` | pannello IA: disegna SVG, genera foto, modifica il simbolo aperto |
| 7 | `feat/symbol-library` | libreria personale/aziendale nel cloud e nell'IDE locale |
| 8+ | `feat/symbol-fx-*` | neon, sfocatura, bollicine, fumo, fuoco: un effetto per ramo |

Ogni fase mette un esempio nei gemelli `demo-items-*`; in CasaDomotica entra solo quello che il maintainer sceglie
(regola di `CLAUDE.md`, rivista il 25-11-2026). La fase 1 è quella da cui si parte; le altre si riverificano col
maintainer prima di aprirle.

**Riverifica del 19-11-2026** (piano [fase 2](2026-11-19-editor-dei-simboli-fase-2.md)): la fase 1 è su `main`
(`8b7bb6a30`) ma sulle descrizioni `prj:`, non sul formato `sym:`, e così si continua finché non servono le foto. La
fase 2 diventa tre sessioni: bocche dei tubi e strumenti (con la vista esplosa e l'anteprima degli ingressi), poi le
animazioni agganciate ai tag (che anticipano le fasi 4 e 5), poi l'import SVG e il file del simbolo.

**Fase 6 anticipata (19/20-11-2026)**, piano [assistente IA dei simboli](2026-11-19-assistente-ia-simboli.md): la
scheda «IA» (disegna nuovo, modifica quello aperto, da una foto) sulle descrizioni `prj:`, prima della sessione 3 della
fase 2. «Genera foto» resta alla fase 3, che le foto ancora non le ha.

**Riverifica del 21-11-2026** (gruppo 2): le fasi 3, 7 e 8 hanno ciascuna il suo piano, con le decisioni del
maintainer. Fase 3: [le foto](2026-11-21-simboli-fase-3-foto.md) — si estendono le descrizioni `prj:`, il formato
`sym:` non si fa; foto in `images/`. Fase 7: [la libreria aziendale](2026-11-21-simboli-fase-7-libreria-aziendale.md)
— dell'azienda, non per account. Fase 8: [gli effetti](2026-11-21-simboli-fase-8-effetti.md) — bagliore, bollicine,
fumo, fiamma. Restano di questo piano le fasi 4-5 (pezzi generici, regole e animazioni), anticipate in parte dalla
fase 2, e la sfocatura.

## Verifica (ogni fase)
- `cargo check`, `cargo test` (compilatore `symbol_def`, sicurezza dell'import, fixture `symbol-pieces.json`,
  `compila_come_genera_py` invariato), `pnpm build`, `pnpm exec vitest run` (riduttore dell'editor, valutatore, import
  SVG), `./scripts/check_static.sh` (dentro: `check_synoptic_schema`, `check_lvgl_parity`, `check_i18n_parita`,
  `check_libreria_simboli`).
- Pannello: `check_simboli_lvgl.sh` esteso ai `sym:` con fixture in `tests/fixtures/symbols/`; dalla fase 3 misura sul
  TY570 (`SWS_MISURA_SIMBOLI=1`, `SWS_TEMPI_LOG=1`, `VmRSS`). SSH sul TY solo chiedendo.
- Conferma del maintainer con `/test-changes`, poi squash merge e ramo eliminato.

## Rischi
- Le foto pesano sui pannelli piccoli: variante alla misura dell'oggetto, limiti di pixel, budget per pagina.
- Un SVG importato può essere enorme o ostile: liste bianche e limiti, come `free_symbol.rs`.
- Colori propri vs stile di progetto: un `sym:` con colori suoi non segue ISA-101/volume — va detto nell'editor.
- Una variante cambia l'aspetto di ogni oggetto che usa quel simbolo in tutto il progetto: l'editor mostra «usato da N oggetti in M pagine» prima di salvare.
- Tre formati di simbolo convivono (`lib:`, `prj:`, `custom:`) più `sym:`: la galleria li deve tenere distinti.
- Gli strumenti grafici sono tanti: la fase 2 è la più lunga e può spezzarsi in due rami.
- Modificare un simbolo cambia tutti gli oggetti che lo usano.
