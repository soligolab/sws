# Assistente dei simboli, pipe, foglie delle variabili strutturate — piano unico a fasi

> **CHIUSO il 02-12-2026**: tutte le fasi sono nel codice. A1, A2, A2b e A3 in `main`; B1-B4 e C1-C3 su otto
> rami annidati, pushati, con il collaudo in sospeso (template `pipes-and-leaves`, dal 02-12-2026 `sws-validator`, sezione «rami B1-C3» di
> `docs/COLLAUDI_IN_SOSPESO.md`). La misura del costo dei tubi è passata al seme
> [prestazioni del viewer](../plans/semi/2026-11-10-viewer-prestazioni-e-protocollo.md).

> Nato il 01-12-2026. Il maintainer: «partiamo dai semi [pipe, storico per foglia, chat IA in JSON], verifica se ci
> sono altri semi o piani su questi argomenti e organizzali tutti in un piano unico a fasi ben ordinato».
>
> **Stato: pronto.** Dieci fasi in tre blocchi. Ogni fase ha un ramo suo da `main`, la definition of done, una dev e
> il collaudo con `/test-changes`. Una fase comincia quando la fase prima è in `main` e il suo ramo è eliminato.
>
> **Prima di ogni fase**: un ripasso breve con il maintainer dei punti segnati «da confermare». Le domande si fanno a
> risposta multipla.

## Cosa raccoglie

| Da dove | Cosa entra | Cosa resta fuori |
|---|---|---|
| seme [chat IA in JSON](2026-11-30-esportare-una-chat-ia-in-json.md) | tutto → fase A1 | — |
| piano [assistente dei simboli](2026-11-23-assistente-dei-simboli.md), «Il residuo» | i 5 punti → fasi A2 e A3 | — |
| seme [quale modello IA risponde](../plans/semi/2026-11-22-ia-scelta-visibile-e-scopi-account.md) | la parte 1, la riga «chi risponde» → fase A1 | le parti 2, 3 e 4 restano nel seme |
| seme [«_» nei nomi dei simboli](2026-11-30-trattino-basso-nei-nomi-dei-simboli.md) | chiuso senza codice: resta la regola di oggi | — |
| seme [pipe](2026-12-01-pipe-diramazioni-spessore-valori-percorso.md) | tutto → fasi B1…B4 | — |
| seme [storico per foglia](2026-11-30-storico-per-foglia-di-una-variabile-strutturata.md) | tutto → fase C2 | — |
| seme [permessi per istanza](../plans/semi/2026-11-10-permessi-per-istanza-e-soglie-di-progetto.md) | la parte A, il ruolo per foglia → fase C3 | la parte B (soglie di progetto) resta nel seme |
| seme [valore grezzo o formattato](2026-11-27-valore-live-grezzo-o-formattato.md) | tutto → fase C1 | — |

Guardati e lasciati fuori:

- [movimento su percorso con trigger](../plans/semi/2026-11-18-movimento-su-percorso-con-trigger.md): condivide con il pipe solo
  le maniglie dei punti. La fase B2 scrive le maniglie in modo che il movimento le possa riusare.
- [prestazioni del viewer](../plans/semi/2026-11-10-viewer-prestazioni-e-protocollo.md), punti A1 e B1: il costo del flusso e
  del corpo del tubo. Le fasi B non lo peggiorano; la misura si rifà alla fine di B4.

## Le decisioni del maintainer (01-12-2026)

1. **Ordine**: assistente, poi pipe, poi foglie.
2. **Diramazioni**: il capo di un pipe si aggancia a un punto di un altro pipe. Nessun oggetto «giunto».
3. **Spessore**: «Spessore px» vale in px veri della pagina, anche dentro un faceplate scalato.
4. **Storico per foglia**: un'eccezione per istanza, scritta nella variabile, che vince sul tipo.
5. **Ruolo per foglia**: entra nel piano, con lo stesso meccanismo dello storico.
6. **Live value**: un interruttore «grezzo / formattato» nell'intestazione della colonna.
7. **«_» nei nomi dei simboli**: resta la regola di oggi (`[a-z0-9-]`). La riga sotto il campo la dice dalla dev.14.
8. **Modello IA**: solo la riga «chi risponde».

---

## Blocco A — L'assistente

### A1. La chat in JSON e la riga «chi risponde» — `feat/chat-export`

Viene per prima: serve a collaudare A2 senza schermate.

**Misure (01-12-2026).**
- La testata della chat è in `sws-editor/src/components/ChatPanel.tsx` (riga 441 circa): i pulsanti risorse, «nuova
  chat» e chiudi. Nessun pulsante salva la conversazione.
- Il server tiene la conversazione in `sws-web/src/ai/conversazioni.rs`: `messaggi: Vec<Value>` (con le chiamate agli
  strumenti e i risultati), `misure` (token) e `banco`. L'IDE tiene solo le righe disegnate.
- Il modello di uno scopo si sceglie in `sws-web/src/ai/scopi.rs` (`carica_per_con`): progetto, poi assistente del
  progetto, poi account.

**Cosa si fa.**
1. Una rotta che dà la conversazione corrente come JSON, solo a chi l'ha aperta.
2. Il file: `format_version`, versione di SWS, ora, ambito, modello e fornitore, chi ha scelto il modello (progetto o
   account), token e costo, i messaggi interi con le chiamate agli strumenti (argomenti e risultati). Le foto per
   riferimento (id e nome), non i byte.
3. Fuori dal file: chiavi, token, password. Un filtro sui risultati degli strumenti, con un test.
4. Un pulsante «Esporta la chat (JSON)» nella testata, accanto a «nuova chat». Scarica il file.
5. La riga «modello: X (id), scelto dal progetto / dal tuo account» nella chat e nella chat dell'editor dei simboli.

**Deciso il 01-12-2026:** il file contiene il prompt di sistema intero; la riga «chi risponde» sta accanto al modello,
in testata, con il dettaglio nel suggerimento. Il file si chiama `sws-chat-<ambito>-<data>-<ora>.json`. La
conversazione si chiede sul socket della chat (messaggio `export`), non con una rotta: il socket è già di chi l'ha
aperta.

**Verifica:** una chat con una chiamata a uno strumento, esportata e riletta; nessuna chiave nel file (test Rust);
la riga del modello giusta con CasaDomotica (Kimi dal progetto).

### A2. Il residuo dell'assistente dei simboli — `fix/symbol-assistant-closure`

Il dettaglio è nel piano [assistente dei simboli](2026-11-23-assistente-dei-simboli.md), sezione «Il residuo».

1. **La chiusura con una domanda.** Una guardia nel codice: un turno che finisce una bozza senza `fai_domande` non
   chiude con testo libero. Stesso schema di `sfondi_in_questo_turno`.
2. **Il valore nell'anteprima dell'editor.** La parte `value` con `show_when` non si vede nell'anteprima animata; sul
   pannello sì. Si cerca fra anteprima, ingressi e ordine degli strati.
3. **Le parti sugli ingressi della scheda.** Il disegno usa gli ingressi che la scheda ha deciso; non ne crea di
   propri per le parti che la scheda lega a un ingresso esistente.
4. **T5.** Gli stati (spento, acceso, 50 %) mostrati in chat con `fotografa` prima di «Applica».

**Analisi del 01-12-2026 sera** (solo lettura del codice e del simbolo «Televisore» di CasaDomotica; nessun codice
scritto):

- **Punto 1, la guardia.** Il ciclo del turno (`vero_giro`, `ai/mod.rs`) ha già due solleciti: `SILENT_NUDGE` (turno
  chiuso senza testo) e `ANNOUNCED_NUDGE` (annuncio senza la chiamata). Proposta: un terzo sollecito, solo con
  `symbol_scope`. Un turno che ha disegnato o generato foto (`bozze_in_questo_turno`, `sfondi_in_questo_turno`) e
  chiude con testo libero, senza `fai_domande` in quel turno, riceve **una** richiesta di chiudere con `fai_domande`.
  Costa un giro in più. Il test si scrive come `tests_silent_turn` (fornitore finto in sequenza).
- **Punto 2, la causa trovata.** Nella «Televisore» `accesa` è una parte `signal` (le foto) e `potenza` è una parte
  `value` con `show_when: accesa eq 1`. Nella scheda «Prova» (`SymbolEditor.tsx`, riga 1153 circa) il menu di una
  parte `signal` salva l'**indice della voce** (0 per la foto «acceso»), e lo stesso numero passa a `valoriParti`
  come valore dell'ingresso (riga 1159). `0 eq 1` è falso: il valore resta nascosto. Sul pannello arriva il valore del
  tag (1) e funziona. Correzione proposta: per le condizioni dei valori e degli effetti, la voce scelta diventa un
  valore di prova della voce (`value`; il centro di `value_min…value_max`; con il solo `value_min` 0,5 → 1); «come
  disegnato» resta senza valore. Solo editor, con un test vitest.
- **Punto 3, è un limite del formato.** Una parte mobile ha come ingresso il proprio `id`
  (`symbol_sheet::drawing_request`: «a `parte` layer with id = l'ingresso»), e un ingresso porta una parte sola. Nella
  «Televisore» `accesa` è già la parte delle foto: le due lampade non lo potevano usare, e il modello ha fatto
  `lamp-schermo` e `lamp-spia` con ingressi propri. Il web è già pronto a metà: `valoriParti` legge
  `p.input ?? p.id` per ogni tipo di parte. Mancano: il campo `input` sulle parti `lamp`, `lever`, `rotor`… nel
  formato (`simboli_prj.rs`, `simboli_lib.rs`), il gemello Rust `valori_parti`, LVGL, gli slot dei collegamenti nel
  pannello proprietà (uno per ingresso, non uno per parte), la scheda «Prova», poi `drawing_request` e `complete`.
  **È lavoro vero sui due motori: può valere una fase sua (A2b).** Da decidere col maintainer.
- **Punto 4 (T5):** il messaggio `symbol_proposal` porta già il simbolo intero all'IDE. Gli stati si disegnano nella
  scheda della proposta, con i valori di prova della scheda «Prova».

**Le scelte del maintainer (02-12-2026 mattina)**: il punto 3 diventa la fase **A2b**, dopo la A2; gli stati del punto 4
si mostrano **nella scheda della proposta**, disegnati dall'IDE, senza modello.

**Fatto il 02-12-2026** sul ramo `fix/symbol-assistant-closure`:
1. La guardia `CLOSING_NUDGE` in `vero_giro`: solo con `symbol_scope`, dopo `bozza_simbolo`, `disegna_simbolo` o
   `vary_symbol_photo`, se il turno non ha mostrato `fai_domande` né `symbol_sheet`; una volta per turno. Le foto base
   restano fuori: la loro scheda ha già «Usa come base». In più: il sollecito dei modelli locali («hai annunciato, ora
   agisci») non parte più dopo una domanda. Test: `tests_closing_question`.
2. Il nuovo modulo `symbols/editor/tryValues.ts`: la voce scelta di un segnale diventa un valore che la soddisfa
   (`signalTestValue`); la scheda «Prova» lo usa. Test: `tests/tryValues.test.ts`, con la «Televisore».
3. Vedi A2b.
4. `SymbolStates.tsx` nella scheda della proposta: spento, acceso e, con una parte che si muove per frazione, a metà.
   Test in `tests/symbolAssistant.test.tsx`.

### A2b. Le parti sugli ingressi della scheda — `feat/part-input`

Il punto 3 di A2. Una parte mobile (`lamp`, `lever`, `rotor`, `needle`, `slide`, `vibrate`, `pulse`, `signal`) può
seguire un ingresso diverso dal suo `id`, come gli effetti. Lavoro sui due motori:
1. Il campo `input` sulle parti nel formato: `simboli_prj.rs`, `simboli_lib.rs`, con il controllo che l'ingresso
   esista.
2. Il gemello Rust `valori_parti` (`sws-core/src/symbol_behaviour.rs`) e LVGL leggono `input ?? id`, come il web
   `valoriParti`. I casi in `tests/fixtures/parti-simbolo.json`.
3. I collegamenti nel pannello proprietà: uno per ingresso, non uno per parte.
4. L'editor dei simboli: la scelta dell'ingresso di una parte; la scheda «Prova» per ingresso.
5. Il disegno: `symbol_sheet::drawing_request` e `complete` usano `parts[].input` della scheda.

**Verifica:** la «Televisore» rifatta su una copia: le due lampade seguono `accesa`, senza ingressi propri.

**Le scelte del maintainer (02-12-2026)**: tutte le parti mobili possono seguire un altro ingresso; nel pannello
proprietà la parte che segue non ha riga sua, e la riga dell'ingresso dice «Muove anche: …».

**Fatto il 02-12-2026** sul ramo `feat/part-input`: il campo sta in `geo.input` (il compilatore copia già `geo` nel
manifesto, quindi la forma della descrizione non cambia). Punti 1-5 come sopra; in più l'esempio nel «Display del
valore» dei template gemelli. Il punto 2 per LVGL non ha codice proprio: LVGL passa da `valori_parti`.

**Verifica:** il simbolo «Televisore» rifatto su una **copia** o su un template, mai in CasaDomotica. La chat di
prova si consegna con il JSON di A1.

### A3. La chiusura del piano dell'assistente — sul ramo di A2, o commit di documenti

1. Il capitolo del manuale, `CHANGELOG.md`, `NOVITA.yaml`.
2. Il seme «dissolvenza fra le foto del simbolo».
3. Il piano dell'assistente passa in `docs/archive/`, con i rimandi riscritti. I rimandi nei commenti del codice
   (`symbol_sheet.rs`, `symbol_photos.rs`, `prompt.rs`, `tools.rs`) si correggono nel ramo di A2.

---

## Blocco B — Il pipe

Le misure del 01-12-2026 sono nel [seme archiviato](2026-12-01-pipe-diramazioni-spessore-valori-percorso.md).
Ogni fase tocca i due motori (web e LVGL), l'anteprima dell'editor e i gemelli `demo-items-web`/`-lvgl`.
L'ordine va dal più semplice al più difficile.

### B1. Lo spessore in px veri — `fix/pipe-thickness`

1. Dentro un faceplate in «fit» o con `faceplate_zoom`, il pipe si disegna con lo spessore dichiarato, non scalato.
   Web: il fattore si toglie dal tratto del pipe (corpo, velo, contorno, flusso, estremità). LVGL: lo stesso conto in
   `scala_figlio` e in `tubo.rs`.
2. Il campo «Spessore px» passa accanto a «Stile» nel pannello proprietà. Resta uno solo (regola UI 2).
3. **Compatibilità.** I pipe dentro i faceplate scalati cambiano aspetto. La fase porta l'elenco dei pipe di
   CasaDomotica che cambiano, con lo spessore da mettere per tenere l'aspetto di oggi. Si applica dopo il sì.

**Deciso nella sessione del 02-12-2026** (il maintainer ha chiesto di finire tutto il codice senza collaudo; le scelte
sono della sessione, da confermare al collaudo):
- le estremità e il flusso seguono lo spessore: derivano da `stroke_width`;
- la regola vale anche per `line` e `polyline`: LVGL le disegnava già così;
- un pipe senza `stroke_width` prende il diametro dalle bocche: è geometria, e segue la scala.

**Fatto** (02-12-2026, `fix/pipe-thickness`): solo il web cambia (`trueStrokeChild` in `faceplateLayout.ts`), perché
`scala_figlio` di LVGL non toccava già lo spessore. «Spessore px» accanto a «Stile», col tratteggio. Compatibilità: la
copia di CasaDomotica del 30-11 non ha faceplate in «fit» o con zoom, quindi nessun pipe cambia; il faceplate della
casa sulla pagina Energy è più recente e va controllato sul VPS al collaudo.

**Verifica:** la pagina Energy su una copia: il cavo del faceplate e il cavo della TV uguali con lo stesso numero.

### B2. Il percorso: punti e tratti — `feat/pipe-path-editing`

1. Un «+» al centro di ogni tratto quando il pipe è selezionato: un clic inserisce un punto lì.
2. Il trascinamento di un tratto sposta i suoi due punti insieme. In `orthogonal` il tratto resta orizzontale o
   verticale.
3. Clic destro su un punto: «Togli il punto». Il «−» della tabella resta.
4. In `orthogonal` le maniglie stanno sugli angoli che si vedono, non solo sui punti dichiarati.
5. Le maniglie si scrivono come componente unico, usabile anche da `motion_path` e `polyline`.

Solo editor: il formato del progetto non cambia.

**Verifica:** vitest sulle tre operazioni; a mano, il cavo della TV ridisegnato con un tratto in più.

**Fatto** (02-12-2026, `feat/pipe-path-editing`, annidato su B1). Le operazioni stanno in `canvas/pathEditing.ts`
(13 test): `insertMidpoint`, `moveSegment`, `removePoint`, `visiblePoints`, `editablePipePoints`. L'overlay del canvas
che già serviva polilinea, pipe e percorso di movimento le usa tutte e tre (punto 5). Le maniglie gialle dei capi del
pipe restano a parte, perché portano la calamita. In `orthogonal` e `diagonal` gli angoli visibili diventano punti
scritti al primo tocco; un tratto `dritto` obliquo resta `dritto`. Un capo agganciato non si muove col tratto.

### B3. I valori sul tubo — `feat/pipe-labels`

1. Un elenco `pipe_labels: [{ text, tag, format, position, offset }]`. `position` va da 0 a 1 lungo il percorso.
2. Il valore usa il formato del tag (decimali e unità) quando `format` è vuoto: stessa funzione della fase C1.
3. Sul canvas ogni etichetta si trascina lungo il tubo (cambia `position`) e di lato (cambia `offset`).
4. Nel pannello: la sezione «Etichette», un elenco con «+». Sostituisce la sezione dell'etichetta sola (regola UI 2).
5. **Compatibilità.** `pipe_label`, `pipe_label_tag`, `pipe_label_format`, `pipe_label_offset` diventano la prima
   voce dell'elenco. Niente alias in lettura (regola di `CLAUDE.md`): i template del repo si aggiornano nel ramo;
   per CasaDomotica la fase porta l'elenco dei pipe da aggiornare, dopo il sì.
6. I tag delle etichette entrano in `collectTagIds.ts` e in `slotTag.ts`. Lo schema per l'IA si rigenera
   (`check_synoptic_schema`).

**Da confermare:** colore e dimensione per etichetta o per pipe; uno sfondo dietro il testo.

**Verifica:** su un template, un cavo con potenza e tensione in due punti, uguale su web e LVGL.

**Fatto** (02-12-2026, `feat/pipe-labels`, annidato su B2). Scelte della sessione, da confermare al collaudo:
- colore e dimensione **per etichetta**, facoltativi: senza, quelli del tubo;
- **nessuno sfondo** dietro il testo, per ora;
- senza elenco, la `label` del tubo resta a metà, come prima, sui due motori.

Il posto sta in `canvas/pipeLabels.ts` e nel gemello `posto_etichetta` di `sws-core/src/tubazioni.rs`, con i casi
comuni in `tests/fixtures/pipe-labels.json`. Il server scrive `unit` e `decimals` nelle etichette senza formato
(`applica_predefiniti_tag`), così il pannello non legge i tag. `formatValue` è passato in `canvas/formatValue.ts`.
Esempio nei gemelli `demo-items-*`, pagina «Indicatori», tubo `o_pipe`. Compatibilità: nessun template e nessuna copia
locale di CasaDomotica usa le chiavi vecchie; il progetto sul VPS va controllato al collaudo.

### B4. Le diramazioni — `feat/pipe-branches`

La fase più difficile. Si fa per ultima perché usa `position` di B3 e le maniglie di B2.

1. Un capo si aggancia a un altro pipe: `from_obj_id`/`to_obj_id` è il pipe, `from_port`/`to_port` è la posizione
   lungo il percorso (per esempio `at:0.42`). `bersagli()` in `tubazioni.ts` e il gemello `sws-core/src/tubazioni.rs`
   offrono i pipe come posti d'aggancio; i casi vanno in `tests/fixtures/tubazioni.json`.
2. Il ramo segue il tubo quando il tubo si sposta o cambia percorso. La direzione d'uscita è perpendicolare al tratto.
3. Nel punto d'innesto un raccordo disegnato secondo lo stile del tubo (una T per `metallo`, niente per `cavo`).
4. **Attraverso il faceplate.** Il caso di CasaDomotica: il primo cavo sta dentro un faceplate, il ramo sulla pagina.
   Serve un aggancio a un figlio di un'istanza (istanza + id del figlio), con le trasformazioni dell'istanza.
5. Un ciclo (A agganciato a B e B ad A) si rifiuta nell'editor e nel validatore.

**Da confermare:** la forma dell'id del figlio di un'istanza; se il flusso animato passa dal tubo al ramo; se il
punto 4 esce nella stessa dev o in una seconda.

**Verifica:** su un template, un ramo che segue il tubo spostato; la pagina Energy su una copia, col faceplate
spostato e il ramo che resta attaccato. Alla fine, la misura del costo dei tubi (seme delle prestazioni, A1 e B1).

**Fatto in parte** (02-12-2026, `feat/pipe-branches`, annidato su B3): i punti 1, 2, 3 e 5. Scelte della sessione, da
confermare al collaudo:
- il raccordo è l'estremità propria dello stile, risolta da «auto» quando il capo sta su un tubo (`estremitaInnesto` e
  il gemello `estremita_innesto`): una flangia per `metallo`, niente per `cavo` e `segnale`. Non è una T disegnata:
  usa il disegno condiviso dei due motori, senza toccarlo;
- il ramo prende il diametro del tubo a cui si aggancia, se non ha `stroke_width`;
- il flusso animato non passa dal tubo al ramo: ognuno ha il suo.

Il punto si calcola in `aggancioLungo` (`canvas/tubazioni.ts`) e nel gemello `aggancio_lungo` di `sws-core`, con i
casi in `tests/fixtures/pipe-branches.json`. Una catena di rami si ferma a `PROFONDITA_MASSIMA` (8). Il validatore
rifiuta un ciclo e avvisa di un `at:` che non sta su un tubo. Esempio nei gemelli `demo-items-*`, `o_pipe_branch`.

**Resta il punto 4** (l'aggancio a un figlio di un faceplate), scelto per una seconda dev: sul pannello LVGL il calcolo
del percorso dovrebbe scaricare le definizioni dei faceplate, che oggi arrivano solo quando si disegna l'istanza. La
forma dell'id del figlio (proposta: `istanza/figlio`) è ancora da decidere.

**Punto 4 fatto** (02-12-2026, `feat/pipe-branch-faceplate`, annidato su C3). L'id è `istanza/figlio`. Il figlio si
porta sulla pagina con gli stessi passi che lo disegnano: `childrenOnPage` in `canvas/faceplateChildren.ts` (usa
`faceplateLayout` e il nuovo `place`), e `figlio_sulla_pagina` in `lvgl_render.rs`, estratta da `render_faceplate`.
Così il codice dei capi trova il figlio come un oggetto qualunque. Sul pannello la definizione si scarica solo se un
tubo della pagina cita un figlio (`con_figli_dei_faceplate`). Casi comuni in `tests/fixtures/pipe-faceplate-child.json`.
Il validatore accetta l'id in `semantic` e controlla figlio e porta in `rilievi_figli_agganciati`. Scelte della
sessione, da confermare al collaudo:
- la calamita offre i tubi e le bocche dei figli, non i cinque lati del loro riquadro;
- il capo segue la posizione scritta dell'istanza: un legame che sposta l'istanza non sposta il capo.

Esempio nei gemelli `demo-items`: il faceplate `linea_tubo`, l'istanza `o_fp_linea` e il ramo `o_fp_ramo`.

---

## Blocco C — Le foglie delle variabili strutturate

### C1. «Live value» grezzo o formattato — `feat/tags-live-formatted`

1. Un interruttore «grezzo / formattato» nell'intestazione della colonna, in `TagsTab.tsx`. Vale per tutta la
   tabella e si ricorda per persona (preferenza dell'IDE).
2. Il formattato usa `decimals` e `unit` del tag; per una foglia, quelli del membro del tipo. Senza `decimals`, il
   numero com'è. `string` e `bool` non cambiano.
3. La funzione del formato è una sola, la stessa di `formatValue` dei widget e delle etichette di B3.

Fuori: il valore del protocollo prima della scalatura (opzione 3 del seme, non scelta).

**Fatto** (02-12-2026, `feat/tags-live-formatted`, annidato su B4). La funzione è `liveText` in `tag/liveValue.ts`, che
usa `formatFromTag` delle etichette di B3. La preferenza sta in `localStorage` (`sws.tags.liveValueMode`): vale per
browser, che per l'IDE è la persona. Una differenza voluta: in «grezzo» una foglia non mostra più l'unità accanto al
valore; in «formattato» la mostra.

### C2. Lo storico di una foglia per istanza — `feat/leaf-history`

**Misure.** Lo storico di una foglia è `history` della variabile **e** `history` del membro
(`sws-historian/src/registry.rs`, righe 153-195). L'interruttore della variabile accende circa 40 foglie di un MCM280X.

1. Nel tag, una mappa per istanza: percorso della foglia → acceso o spento (nome proposto `member_history`). Vince
   sul membro del tipo, in tutti e due i versi.
2. La variabile con `history` spento e una foglia accesa nella mappa registra solo quella foglia.
3. Nella scheda Tags, un interruttore History accanto a ogni foglia della variabile aperta. Scrive la mappa
   dell'istanza, non il membro: il testo d'aiuto lo dice (regola UI 2: è un dato diverso).
4. Il validatore avvisa di una voce che punta a un membro che non c'è più (tipo cambiato). L'import e l'export CSV
   portano la mappa.

**Da confermare:** il nome della chiave; banda morta e intervallo minimo per foglia nella stessa mappa, o solo
acceso/spento; cosa fa la rinomina di un membro.

**Compatibilità.** Nessun progetto cambia comportamento: senza la mappa vale la regola di oggi. Proposta per
CasaDomotica, dopo il sì: spegnere le foglie che non servono nello storico (540 MB).

**Verifica:** `Slider_WP630`: lo storico solo su `mcm280x_1.ingressi.ai1`, non su `mcm280x_1_2`; il trend la mostra.

**Fatto** (02-12-2026, `feat/leaf-history`, annidato su C1). Le tre domande, decise dalla sessione e da confermare al
collaudo:
- la chiave si chiama `member_history`, percorso dal tag (`fase1.tensione`) → `true`/`false`;
- solo acceso/spento: banda morta e intervallo minimo restano quelli del membro;
- un membro rinominato lascia una voce orfana: il validatore la segnala con un avviso, non la sposta.

La regola sta in `registra_foglia` (`sws-historian/src/registry.rs`) e nel gemello `leafHistory`
(`tag/memberHistory.ts`). Una casella rimessa al valore del tipo toglie la voce: la mappa tiene solo le eccezioni. Nel
CSV la mappa è una cella sola, `a.b=true;c=false`.

### C3. Il ruolo di scrittura di una foglia per istanza — `feat/leaf-write-role`

Le misure sono nel seme [permessi per istanza](../plans/semi/2026-11-10-permessi-per-istanza-e-soglie-di-progetto.md), parte A.

1. Nel tag, una mappa per istanza: percorso della foglia → ruolo (nome proposto `member_write_roles`). Stessa forma
   e stesso posto nell'IDE della mappa di C2.
2. L'ordine proposto: foglia dell'istanza, poi membro, poi radice, poi `Operator`.
3. Quattro lettori, una regola: `soglie_di_scrittura` in `sws-core` (server e LVGL), `sogliaScritturaTag` nel viewer
   web, il validatore (`validate.rs`). I test esistenti (`la_soglia_del_membro_…`, `permessoScrittura.test.ts`)
   prendono i casi nuovi.
4. Il lucchetto dei due viewer segue da sé: legge la stessa mappa.

**Da confermare:** se l'istanza può anche **chiudere** una foglia (alzare la soglia) o solo aprirla.

**Verifica:** `pompa1.comando` aperto a Viewer, `pompa2.comando` no, su web e LVGL, con il lucchetto giusto.

**Fatto** (02-12-2026, `feat/leaf-write-role`, annidato su C2). La chiave è `member_write_roles`. La domanda aperta,
decisa dalla sessione e da confermare al collaudo: l'istanza può **aprire e chiudere** una foglia, come la mappa di C2.
La regola sta in `soglie_di_scrittura` (server e LVGL) e in `sogliaScritturaTag` (viewer web). Il validatore avvisa di
una voce orfana e di una parola che non è un ruolo. Nella scheda Tags il menu «ruolo» sta accanto al pulsante del
membro; nel CSV la colonna `member_write_roles` (`a.b=Viewer;c=Admin`).

---

## Regole che valgono per tutte le fasi

- Un ramo alla volta. Il 01-12-2026 su origin c'è `feat/logiclab-write` di un'altra sessione: la fase A1 comincia
  quando quel ramo è chiuso, o il maintainer dice di procedere.
- Il codice nuovo è in inglese; i testi dell'IDE stanno nei file di lingua, `it` e `en`.
- CasaDomotica non si tocca senza il sì; gli esempi vanno nei template (`demo-items-*`, guardia
  `check_demo_templates.sh`). Le prove si fanno su una copia.
- A ogni dev: `CHANGELOG.md`, `NOVITA.yaml`, le voci in `docs/COLLAUDI_IN_SOSPESO.md`, e l'elenco delle novità utili
  alla casa.
- Quando resta una fase sola o due punti brevi, il piano si chiude secondo la regola «un piano quasi finito si
  chiude» di `CLAUDE.md`.

## Le decisioni della sessione, confermate (02-12-2026)

Il maintainer ha letto le decisioni prese dalla sessione nelle note «Fatto» di B1-C3 (chiavi `pipe_labels` senza alias,
flusso che non passa al ramo, foglia «grezza» senza unità, `member_history` e `member_write_roles` che vincono nei due
versi): «le decisioni prese mi sembrano corrette». Il collaudo resta da fare.

## Stato delle fasi

| Fase | Ramo | Stato |
|---|---|---|
| A1 chat in JSON, «chi risponde» | `feat/chat-export` | in `main` il 01-12-2026 (`84812b05`), uscita nella `2.28.0-dev.20`, gateway aggiornato; collaudo in sospeso (5 voci) |
| A2 residuo dell'assistente | `fix/symbol-assistant-closure` | in `main` il 02-12-2026 (`75efbaac`), nella `2.28.0-dev.21`; collaudo in sospeso |
| A2b parti sugli ingressi della scheda | `feat/part-input` | in `main` il 02-12-2026 (`4f25f058`), nella `2.28.0-dev.21`, gateway aggiornato; collaudo in sospeso |
| A3 chiusura del piano dell'assistente | `fix/symbol-assistant-closure` | in `main` il 02-12-2026 (`75efbaac`): manuale, seme, piano in archivio |
| B1 spessore in px veri | `fix/pipe-thickness` | codice fatto il 02-12-2026; rami di B annidati, collaudo in sospeso |
| B2 percorso: punti e tratti | `feat/pipe-path-editing` | codice fatto il 02-12-2026, annidato su B1; collaudo in sospeso |
| B3 valori sul tubo | `feat/pipe-labels` | codice fatto il 02-12-2026, annidato su B2; collaudo in sospeso |
| B4 diramazioni | `feat/pipe-branches`, `feat/pipe-branch-faceplate` | punti 1, 2, 3, 5 fatti il 02-12-2026, annidato su B3; punto 4 fatto lo stesso giorno, annidato su C3; collaudo in sospeso |
| C1 Live value formattato | `feat/tags-live-formatted` | codice fatto il 02-12-2026, annidato su B4; collaudo in sospeso |
| C2 storico per foglia | `feat/leaf-history` | codice fatto il 02-12-2026, annidato su C1; collaudo in sospeso |
| C3 ruolo per foglia | `feat/leaf-write-role` | codice fatto il 02-12-2026, annidato su C2; collaudo in sospeso |
