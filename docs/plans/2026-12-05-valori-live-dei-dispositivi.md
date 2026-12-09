# Valori live nella scheda di un dispositivo, prima di creare i tag — prima Modbus

## Contesto

Richiesta del maintainer del 05-12-2026, su CasaDomotica (MCM260X-5AD su Modbus RTU, pannello tc620-garage): «in queste
schermate vorrei vedere subito live i dati delle variabili lette […] così posso identificare subito chi sono le
variabili e posso salvarle e crearle solo una volta selezionate quelle giuste». Poi: «la colonna "Variable (tag ID)"
tronca il nome dei tag contenuti, sarebbe bene fosse a larghezza dinamica».

Le scelte del maintainer:
1. **Una lettura di prova**, senza tag: il runtime legge le righe della scheda dal dispositivo.
2. **Sempre, ogni 2 s** finché la scheda è aperta; un pulsante la ferma.
3. **Il catalogo va in bozza fino al Save**: l'importazione mette dispositivo e righe nella bozza; la ✕ toglie le
   righe sbagliate; Save crea tipo e tag **solo con le righe rimaste**.
4. **Prima Modbus** (TCP, RTU, Solarman), una dev; poi gli altri protocolli, una dev per gruppo.

Fuori da questo piano: il gateway resta sulla dev.27 finché il maintainer non dice di aggiornarlo (la dev.28 amd64 è
già su ghcr, `4222848f-amd64`; arm64 non costruita).

Quello che c'è oggi (esplorazione del 05-12-2026):
- nessuna lettura di prova per nessun protocollo;
- il driver Modbus (`sws-plugin-modbus/src/lib.rs`): `sessione` ha un `select!` con un solo canale in ingresso, quello
  delle scritture (`WriteRequest`, senza risposta); `leggi_giro` decodifica e scrive in `TagDb`; `prepara` chiede a
  `TagDb` la forma delle righe senza `formato`. Le funzioni di `codec.rs` (`decodifica`, `decodifica_formato`,
  `estrai_bit`, `testo_di`) sono pure;
- `SourceSupervisor` (`sws-web/src/source_supervisor.rs`) tiene per sorgente solo il token di cancellazione;
- nel cloud le sorgenti non partono (`nel_cloud`): la richiesta va al pannello con lo schema `suImpianto`
  (`sws-editor/src/api/client.ts`) → `/api/remote/...` → `remote.rs` `inoltra_al_pannello` → tunnel. La guardia
  `ogni_chiamata_dell_ide_ha_la_sua_rotta_sul_dispositivo` vuole la rotta anche sul pannello;
- la tabella: `TabellaRegistriModbus.tsx`, condivisa da TCP e RTU; colonna «Variable» al 28 %, l'input stretto;
- il catalogo: `ElencoDispositiviModbus.daCatalogoConfermato` (`DispositiviModbus.tsx`) salva subito tipi, tag e bus;
  la logica pura è in `daCatalogo.ts`; i tag in attesa si creano al Save con `riconciliaTag` (`tag/riconciliaTag.ts`).

## Rami e ordine (indicazione del maintainer: «le fasi 0-2 […] tutte di fila annidandole»)

Le fasi 0, 1 e 2 si fanno di fila adesso, ognuna su un ramo annidato sul precedente:
`feat/tag-column-width` (da `feat/header-assistant`) → `feat/modbus-test-read` → `feat/device-live-values`.
Ognuna con i suoi commit e i controlli verdi prima di aprire la successiva. Nessuna dev e nessun push senza il sì.
Le fasi 3 e 4 vengono dopo, con un passaggio di piano breve sui dettagli. Il piano va in
`docs/plans/2026-12-05-valori-live-dei-dispositivi.md` e si committa col lavoro della fase 0. Ultracode: spento.

## Fase 0 — La colonna «Variable (tag ID)» a larghezza dinamica

`TabellaRegistriModbus.tsx`: la colonna prende la larghezza del nome più lungo (in `ch`, con un minimo e un massimo
ragionevoli); l'input del tag riempie la colonna; le colonne numeriche (Register addr., Bit, Scale) si stringono a
misura fissa. Il nome intero anche nel `title` dell'input. Stessa regola nelle tabelle degli altri protocolli, quando
arriva la loro fase.

## Fase 1 — Runtime: la lettura di prova Modbus

1. **Una funzione pura per riga** in `sws-plugin-modbus`: `decodifica_riga(riga, regs|bit, ordine)` → `TagValue`, con la
   stessa logica di `leggi_giro` (bit, formato, tipo, scala, `testo_di`). `leggi_giro` la usa: un posto solo.
2. **La richiesta**: `LetturaProva { unit_id, ordine, timeout_ms, righe: Vec<RigaProva{ area, address, formato,
   bit, scale, testi }> }` → `Vec<EsitoRiga{ value: Option<TagValue>, errore: Option<String> }>`. Il `formato` lo
   manda l'IDE già risolto (anche le righe «from type»: l'IDE conosce i tipi della bozza, `registriMappatura`).
3. **Due strade sul pannello**:
   - il bus gira (stesso id di sorgente e stessa porta/host): la richiesta entra nel ciclo di `sessione` con un secondo
     canale (`mpsc<(LetturaProva, oneshot::Sender<…>)>`), fra un giro e l'altro. La seriale RTU e la chiavetta
     Solarman non si aprono due volte. Il supervisor tiene il mittente accanto al token;
   - il bus non gira (bus nuovo, non ancora inviato): una sessione temporanea con la configurazione del bus mandata
     dall'IDE, chiusa dopo la lettura. Rifiutata se la porta seriale è di un'altra sorgente in corso.
4. **Le letture a blocchi**: le righe vicine si leggono in una richiesta sola (come `leggi_giro`), al più 125 registri.
5. **Rotte**: `POST /api/sources/modbus/read` sul pannello (ruolo Operator, come i browse); `POST
   /api/remote/sources/modbus/read` nel container (`inoltra_al_pannello`), così la guardia resta verde. Tempo massimo
   della richiesta: il `timeout_ms` del dispositivo × 2.
6. **Test** (`cargo test`): `decodifica_riga` sui formati, bit, scala, ordine; la lettura di prova su un server Modbus
   TCP finto (il crate ha già i test con server); la richiesta nel ciclo di `sessione` non disturba il giro.

## Fase 2 — IDE: la colonna «Valore» ogni 2 s

1. `api.modbusLetturaProva(...)` con `suImpianto` (locale o pannello collegato); nel cloud senza pannello: un avviso
   «nessun pannello collegato», come i browse.
2. `TabellaRegistriModbus`: colonna «Valore» dopo «Variable», col colore della qualità (verde letto, rosso errore con
   il motivo nel `title`) e `testoValoreTag` (`editor/RigaTagLive.tsx`). Le righe con `testi` mostrano il testo.
3. Un hook `useLetturaProva(sorgente, dispositivo)`: una lettura ogni 2 s mentre la scheda è aperta e la pagina è
   visibile; una sola richiesta alla volta (la prossima parte dopo la risposta); si ferma con «⏸ Ferma lettura» nella
   testata della tabella; riparte alla modifica di una riga.
4. Test vitest: la colonna mostra valori ed errori dalla risposta finta; una richiesta alla volta; il pulsante ferma.

## Fase 3 — Il catalogo in bozza fino al Save

1. `daCatalogoConfermato`: il dispositivo e le righe vanno nella bozza del bus (non più `salvaBus` subito); tipi e tag
   vanno nei tag in attesa con la loro forma (un tipo per modello, i sottotipi per gruppo), non creati.
2. Al Save: il tipo si crea **solo con i membri delle righe rimaste**; un gruppo senza righe non diventa sottotipo; il
   tag istanza nasce col tipo sfoltito. Una ✕ dopo il Save resta come oggi (toglie la riga, il tag resta).
3. Annulla prima del Save: niente tipi, niente tag, niente dispositivo.
4. La riassociazione a una variabile esistente (`riassocia()`) resta com'è.
5. Test: `catalogoModal.test.tsx` (l'ordine dei salvataggi cambia: niente `updateTypes`/`updateTags` alla conferma), un
   test nuovo «tolgo 3 righe, Save crea il tipo senza quei 3 membri».
6. **Compatibilità CasaDomotica**: nessuna. Cambia solo il momento in cui nascono i tag di un'importazione nuova.

### Fase 3, il piano breve (05-12-2026)

Il vincolo: il salvataggio immediato del catalogo è nato da un difetto (collaudo del 04-10-2026). Con il dispositivo in
bozza e il tipo e la variabile già salvati, una rinomina nel frattempo ha creato 127 variabili orfane. Per questo la
bozza tiene **insieme** tipo, variabile e dispositivo, e il Save li scrive nell'ordine, nella stessa catena seriale.

1. **Un'importazione in attesa nello store** (`catalogImports`): bus, unit id, i tipi nuovi, la variabile, e i flag di
   oggi (`riusaTipo`, `riusaVariabile`, `sostituisciVariabile`). `daCatalogoConfermato` mette il dispositivo nella
   bozza del bus (`onChange`, non più `salvaBus`) e l'importazione nello store. Nessuna chiamata API.
2. **Al Save della scheda Protocolli** (la sua funzione in `pendingSections`, prima di `updateSources`): per ogni
   importazione il cui dispositivo è ancora nella bozza, i tipi si sfoltiscono ai membri che le righe rimaste citano
   (`<nome>.<gruppo>.<membro>`, o `<nome>.<membro>` per i tipi piatti); un gruppo senza righe esce dal tipo. Poi
   `updateTypes`, `updateTags`, `updateSources`, in quest'ordine. Un tipo che c'era già (`riusaTipo`) non si tocca: lo
   usano altre istanze.
3. **Un dispositivo tolto dalla bozza** prima del Save: la sua importazione cade. Chiudere la bozza (Annulla): cadono
   tutte.
4. **L'elenco «variabili in attesa»** della scheda non mostra le righe di un'importazione in attesa: le crea il Save
   col tipo, non `riconciliaTag` come tag piatti.
5. **Sulla scheda del dispositivo** un segno «non salvato: tipo e variabile nasceranno al Save, con le righe rimaste».
6. Test: l'importazione non chiama l'API; il Save sfoltisce (tre righe tolte, tre membri in meno; un gruppo vuoto
   sparisce); l'ordine delle chiamate; un dispositivo tolto non crea niente.

## Fase 4 — Le proprietà del tag nella scheda del dispositivo, in anteprima fino al Save

Richiesta del maintainer del 05-12-2026: «poter definire già in questa schermata le proprietà del tag che verrà creato
(decimali, unità di misura, funzioni etc...) possono essere gli stessi pulsanti della vista tag, con le stesse funzioni,
solo in modalità "preview" fino al salvataggio».

1. Ogni riga delle mappature ha gli stessi pulsanti della riga della vista Tags (`config/schede/TagsTab.tsx`):
   descrizione, storico, ⚙ metadati (unità, decimali, limiti…), ƒ espressione, generatore, dove hanno senso per un
   tag letto da un dispositivo.
2. Si estraggono dalla vista Tags i pannelli di dettaglio (oggi interni a `TagsTab.tsx`) in componenti condivisi, così
   le due viste hanno **le stesse funzioni con lo stesso codice** (regola UI «una sezione per dato»).
3. Nella scheda del dispositivo i pannelli scrivono nella **bozza**: il tag in attesa (fase 3) o il membro del tipo del
   modello (unità e decimali dei membri di un'istanza stanno nel tipo). Un segno «anteprima» sulla riga finché non si
   salva; Save crea tag e tipo con quelle proprietà.
4. Prima del codice: un passaggio di piano breve su dove vive ogni proprietà (tag, membro del tipo, foglia
   dell'istanza) e su quali pulsanti valgono per una riga di dispositivo.

### Fase 4, il piano breve (09-12-2026, approvato dal maintainer)

#### Context

Piano `docs/plans/2026-12-05-valori-live-dei-dispositivi.md`, fasi 0-3 fatte. Resta la fase 4: le proprietà del tag
nella scheda del dispositivo. Il 09-12-2026 il maintainer ha chiarito l'idea:

> «Dove vengono mostrati i valori modbus c'è una colonna col valore live, quello per me è il dato del tag, può essere
> il tag stesso. I pulsanti che voglio servono ad editare il tag direttamente nella vista dei dati modbus […]. Nel caso
> di variabili nuove, fino a quando il tag non viene generato, i pulsanti definiranno come viene visualizzato e il dato
> live non sarà il tag ma una anteprima del valore.»

Le sue scelte dello stesso giorno:
- i pulsanti: ⚙ proprietà, descrizione e storico, λ espressione. Sono gli stessi della vista Tags e lavorano sulle
  stesse variabili;
- un tag o un tipo **già salvati** si modificano anche dalla scheda del dispositivo, non solo dalla vista Tags.

Il risultato: la colonna «Valore» della tabella delle mappature diventa il tag. I pulsanti della riga cambiano il tag.
Finché il tag non esiste, la colonna mostra un'anteprima con le proprietà scelte.

#### Misure (09-12-2026)

- **La colonna «Valore» oggi** (`config/sorgenti/TabellaRegistriModbus.tsx`, `LiveCell`): il valore della lettura di
  prova (`useTestRead.ts`), formattato con `testoValoreTag` senza decimali né unità.
- **La lettura di prova** (`sws-plugin-modbus/src/test_read.rs`, `decode_row`) applica solo il formato sul filo, la
  `scale` del registro e i `testi`. Non applica la scala raw→eng del tag né la conversione al tipo: quelle stanno in
  `TagDb::ingest` (`sws-core/src/tag.rs:367`). La scala è lineare, **senza limiti**, anche sugli interi
  (`LinearScale::to_eng`, `tag.rs:101`); vale solo con i quattro campi e `raw_max != raw_min`. Poi un tipo intero si
  arrotonda e si limita al suo intervallo (`TipoScalare::converti_lettura`, `sws-core/src/tipo.rs:285`).
- **Decimali, unità, etichette dei valori** sono solo di visualizzazione: il runtime non li applica al valore.
- **I valori live dei tag** stanno già nello store: `tagValues[id]` (`store/index.ts:411`), dal socket di `useTagStream`
  (`ws/tagStream.ts`), che nell'IDE sottoscrive tutti i tag, foglie comprese (per percorso). Con un pannello collegato il
  socket passa dal relay al pannello. «Mai ricevuto» = `maiRicevuto(tv)` (`canvas/maiRicevuto.ts`): nel cloud senza
  pannello ogni tag letto da una sorgente è così.
- **Formattazione**: `testoValoreTag(v, decimals, unit)` (`editor/RigaTagLive.tsx:116`), `etichettaDelValore`
  (`tag/forma.ts:211`), `descrizioniDeiTag` (`tag/forma.ts:192`, per le foglie dà il membro del tipo). Nessuna funzione
  TS applica la scala raw→eng.
- **La bozza della vista Tags** è locale (`TagsTab.tsx:102`, `useState` + `touched`); quella della vista Tipi anche
  (`TipiTab.tsx:75`). Si registrano fra le `pendingSections` solo da montate (`SaveBar`/`SezionePendente`). La
  Configurazione resta montata (`Tenuta`, `App.tsx`), ma la vista Tags si monta solo se aperta.
- **Le bozze che lo store tiene già**: `tagInAttesa` (tag nuovi, li crea `riconciliaTag` al Save), `catalogImports`
  (tipi nuovi e variabile di un'importazione, li scrive la scheda Protocolli al Save).
- **L'ordine del Save** (`saveAll`, `store/index.ts:3488`): prima «alarms», poi le sezioni nell'ordine di registrazione.
  La scheda Protocolli scrive tipi e tag dell'importazione leggendo `project.tags`: una bozza delle variabili salvata
  **dopo** cancellerebbe la variabile appena creata.
- **Nessun controllo** oggi su una variabile che un dispositivo scrive e che ha anche un'espressione: le scrivono tutti
  e due, e il valore a schermo salta.

#### La colonna «Valore»: il tag, o la sua anteprima

Per ogni riga, in quest'ordine:
1. **Il tag**: il tag della riga è salvato, `tagValues[percorso]` c'è e non è «mai ricevuto», e la bozza non cambia la
   scala raw→eng né il tipo. Si mostra il valore del tag, col colore della qualità. Decimali, unità ed etichette
   vengono **dalla bozza**: sono di sola visualizzazione, quindi si vedono subito.
2. **L'anteprima**: in tutti gli altri casi con una lettura di prova riuscita (tag nuovo, tag non ancora sul pannello,
   scala o tipo cambiati nella bozza). Valore letto → scala raw→eng della bozza → conversione al tipo → etichetta →
   decimali e unità. In corsivo, con il `title` «Anteprima: il valore letto con le proprietà della bozza. Il tag nasce
   (o cambia) al Save».
3. «—» senza valore; «✕» rosso con il motivo se la lettura fallisce (come oggi).

Una funzione pura nuova, `config/sorgenti/previewValue.ts`: `scaleToEng` (la stessa formula di `LinearScale::to_eng`),
`convertToType` (arrotonda e limita gli interi, come `converti_lettura`), `previewText` (etichetta, poi
`testoValoreTag`). Test vitest con gli stessi casi dei test Rust.

#### I pulsanti della riga, e dove scrivono

Sulla riga: **descrizione** e **storico** come colonne (dopo «Valore»); **λ** e **⚙** come pulsanti in fondo alla riga,
nella cella fissa a destra con la ✕, come nella vista Tags (`bottoneDettaglio`, già esportato da `TagsTab.tsx:46`).
⚙ e λ aprono il pannello sotto la riga (`<tr><td colSpan>`), come nella vista Tags. I pannelli sono **gli stessi
componenti** della vista Tags (estratti, vedi sotto). Il generatore ∿, ✎ rinomina e ⚠ non entrano (scelta del
maintainer: ⚙, descrizione e storico, λ).

λ c'è solo per una variabile piatta: un membro di un tipo non ha espressione. Il pannello λ mostra una riga d'avviso
quando una sorgente scrive la variabile: «Questa variabile la scrive anche un dispositivo: il driver e l'espressione
scrivono lo stesso valore». L'avviso vale nelle due viste; il validatore non cambia.

Dove scrive ogni riga. La regola per le foglie: **le proprietà del membro vanno nel tipo che lo possiede; lo storico
per foglia va nella variabile istanza** (`member_history`, `setLeafHistory` di `tag/memberHistory.ts`), come nella
vista Tags.

| La riga punta a | Proprietà (⚙, descrizione, λ) | Storico |
|---|---|---|
| un tag salvato piatto | la bozza delle variabili, **nello store** (la stessa della vista Tags) | il tag, stessa bozza |
| un tag in attesa (`tagInAttesa`) | il tag in attesa (`aggiungiTagInAttesa`, che sostituisce per id) | il tag in attesa |
| un nome non dichiarato | un tag in attesa nuovo: `{id, data_type: tipoSuggeritoModbus(area, riga)}` (lo stesso del ＋) più la modifica | idem |
| una foglia di un tag salvato | il membro, nella bozza dei tipi dello store. Il pannello dice «Vale per tutte le N variabili di tipo X» | `member_history` del tag, bozza delle variabili |
| una foglia di un'importazione in bozza | il membro: in `imp.tipiNuovi` se il tipo è nuovo (`addCatalogImport` con l'importazione cambiata), altrimenti nella bozza dei tipi | `member_history` di `imp.tag`; se l'importazione riusa una variabile salvata (`riusaVariabile`), nella bozza delle variabili |

Al Save non c'è niente di nuovo da scrivere: tutto passa da bozze che il Save scrive già.

**Un difetto che questo lavoro tocca, e si corregge**: `deduciTipo` (`tag/riconciliaTag.ts:101`) non ha il caso
Modbus. Un nome non dichiarato in una riga Modbus nasce al Save come `f64` (quattro registri), mentre il ＋ propone
`i16` o `bool`. Il caso Modbus usa `tipoSuggeritoModbus` (`config/sorgenti/modbusRegistri.ts:67`): così il tag che
nasce è quello dell'anteprima.

#### Il lavoro, in ordine (un ramo `feat/device-tag-properties` da `main`)

Il ramo del banco PLX800 è su origin come `wip/…-bench-ssh-exec`, da chiudere domani in ufficio: tocca altri file
(in comune solo `CHANGELOG.md`). Questo ramo si chiude con la sua dev, o a fine giornata va su origin come wip. Il primo
passo del ramo: la sezione «Fase 4, il piano breve» di `docs/plans/2026-12-05-valori-live-dei-dispositivi.md`
riscritta con questo piano (oggi ha una versione superata, non committata).

1. **Le bozze di variabili e tipi nello store** (`store/index.ts`):
   - `tagsDraft: { rows: TagDef[]; base: TagDef[] } | null` e `typesDraft` uguale. `null` = nessuna modifica: chi
     legge usa `project.tags`/`project.types`. Non `null` = la sezione ha modifiche (prende il posto di `touched`).
     `base` è l'array del progetto da cui la bozza è partita;
   - `putTagsDraft(rows)`, `clearTagsDraft()`, `saveTagsDraft()` (e lo stesso per i tipi). `saveTagsDraft` fa quello che
     fa oggi `handleSave` di TagsTab: scarta le righe con id vuoto, `api.updateTags`, `updateProjectTags`, svuota la
     bozza, `markSaveOk`;
   - **la registrazione fra le `pendingSections` la fa lo store** (in `put`/`clear`), così la bozza si salva anche con
     la vista Tags mai aperta. TagsTab e TipiTab non registrano più «tags» e «types» (`SaveBar` resta solo per
     l'avviso della rinomina, o lo sostituisce `AzioniTestata`);
   - **il conflitto** si legge dallo store, senza dipendere da chi è montato: c'è conflitto quando
     `project.tags !== base` e i contenuti sono diversi. «Tieni le mie» = `base` diventa `project.tags`; «Ricarica» =
     `clearTagsDraft`. Il motivo: `useSezioneSincronizzata` chiama `applica` al primo montaggio, e con la bozza nello
     store cancellerebbe una modifica fatta dalla scheda del dispositivo prima di aprire la vista Tags;
   - in `saveAll`, l'ordine diventa: alarms, types, tags, poi le altre. La scheda Protocolli scrive dopo, sopra i dati
     già salvati;
   - `setProject` con un progetto diverso svuota le due bozze.
2. **TagsTab e TipiTab leggono e scrivono la bozza dello store.** Lo stato locale `tags`/`touched` diventa
   `tagsDraft?.rows ?? conRigaVuota(project.tags)`; `setTags(fn)` legge lo stato corrente dallo store e scrive con
   `putTagsDraft`. La `BarraConflittoSezione` legge il conflitto dello store. Il segno delle righe «dal disco» (l'id
   non si cambia, `copieDelDisco` a `TagsTab.tsx:182`) passa a un modulo condiviso `tag/tagsDraft.ts` (`patchRow`,
   `isFromDisk`), così vale anche per una modifica fatta dalla scheda del dispositivo. L'importazione CSV, la rinomina e
   «Crea istanza» di TipiTab svuotano o salvano la bozza dello store invece dello stato locale. **Nessun cambio visibile
   nelle due viste.**
3. **I pannelli condivisi**, estratti da `TagsTab.tsx`:
   - `tag/TagMetaPanel.tsx` (il ⚙, righe 880-999): `value: DescrizioneTag`-like + `onChange(patch)` + `target:
     "tag" | "member"`. Con `"member"` mancano i campi che il membro non ha (persistente, tipo di scrittura, array);
     il ramo `type_ref` («Apri tipo») resta per la vista Tags;
   - `tag/TagExpressionPanel.tsx` (il λ, righe 1000-1037): `tag`, `onChange`, `tagIds`, `liveValue`, con
     `AiFieldButton` come oggi;
   - la vista Tags li usa con `onChange = (p) => updateTag(i, p)`. TipiTab resta com'è.
4. **La risoluzione della riga**: `config/sorgenti/rowTag.ts`, funzioni pure:
   `resolveRowTag(path, {project, tagsDraft, typesDraft, tagInAttesa, catalogImports})` → il tipo di riga, le proprietà
   attuali, le proprietà salvate (per la regola della colonna), e `rowPatch(...)` che restituisce le bozze cambiate
   secondo la tabella sopra. Riusa `radiceDi` (`tagCatalog.ts:34`), `foglieDiTolleranti` (`tag/forma.ts:130`, con un
   array di tipi stabile: la sua cache va per identità), `setLeafHistory`.
5. **`deduciTipo`**: il caso Modbus con `tipoSuggeritoModbus` (vedi sopra).
6. **La tabella delle mappature** (`TabellaRegistriModbus.tsx`): le colonne descrizione e storico, i pulsanti λ ⚙
   nella cella fissa con la ✕, il pannello sotto la riga, la colonna «Valore» con la regola sopra. `COLUMNS`,
   `mappingTableMinWidth` e i `colSpan` crescono. Le funzioni di `previewValue.ts`.
7. **Test vitest** (nella cartella `tests/`, con lo store come `tagDettagli.test.tsx` e le API finte come
   `catalogoModal.test.tsx`):
   - `rowTag.test.ts`: i cinque casi della tabella, foglie comprese, scrivono nella bozza giusta;
   - `previewValue.test.ts`: scala (anche fuori intervallo, anche sugli interi), tipo intero arrotondato e limitato,
     etichetta, decimali e unità;
   - la vista Tags vede la modifica fatta dal dispositivo, senza perderla al montaggio;
   - il Save con la vista Tags mai aperta scrive la bozza; l'ordine delle PUT è tipi → tag → sorgenti;
   - la colonna mostra il tag (valore del socket) o l'anteprima (lettura di prova, in corsivo);
   - i test esistenti della vista Tags, di TipiTab e del catalogo restano verdi senza cambiare quello che controllano.
8. **Documenti**: il piano (la sezione «Fase 4, il piano breve» riscritta con questo), manuale (capitolo dei
   protocolli), `CHANGELOG.md`, `NOVITA.yaml` (it/en), il validatore (`examples/templates/sws-validator`: una
   sottopagina o una sezione del README con «where — objects, action, Correct if»), `docs/COLLAUDI_IN_SOSPESO.md`.
   I testi nuovi nei file di lingua, in STE; il codice nuovo in inglese.

**Compatibilità CasaDomotica**: nessuna. Nessuna chiave nuova in `project.yaml`, nessun controllo nuovo del validatore.
`deduciTipo` cambia solo il tipo di un tag che nasce al Save da un nome non dichiarato in una riga Modbus; i tag
esistenti non cambiano.

**Fuori da questo piano**: gli altri protocolli (seme «valori live, altri protocolli»); il pannello ⚙ dentro TipiTab
(resta il suo); un avviso del validatore per driver + espressione.

#### Verifica

1. `cargo check`, `pnpm build`, `./scripts/check_static.sh`, `cargo test`, `pnpm exec vitest run`: verdi.
2. Prova locale con `./scripts/start_editor_develop.sh` e un simulatore Modbus TCP (quello dei test del crate, o il
   template del validatore): una riga con tag salvato mostra il valore del tag; cambio decimali e unità dalla riga, la
   colonna cambia subito; apro la vista Tags e vedo la stessa modifica; Save; il valore resta il tag.
3. Una riga nuova (＋, poi ⚙ con la scala 0-27648 → 0-100): la colonna in corsivo mostra l'anteprima scalata; Save; la
   riga mostra il tag, con lo stesso valore.
4. Una foglia di un'importazione da catalogo: ⚙ sull'unità, Save, il tipo nuovo ha quell'unità.
5. Collaudo con `/test-changes` sulla dev, sul TC620 o sul WP630 con un dispositivo Modbus vero.

## Fasi successive (dev separate, ognuna col suo piano breve)

> **Fatte le fasi 0-3 (06-12-2026) e la fase 4 (09-12-2026, ramo `feat/device-tag-properties`).** Resta il collaudo
> della fase 4 (prove 6-9 del README del validatore); dopo, il piano va in archivio. Gli altri protocolli sono passati al seme
> [valori live, altri protocolli](semi/2026-12-06-valori-live-altri-protocolli.md).

OPC-UA (lettura dei `node_id` della tabella), MQTT (l'ultimo payload per topic, dal browse), S7 ed EtherNet/IP, poi
host / LogicLab / PLX800 / Home Assistant. Sono in un seme in `docs/plans/semi/` (06-12-2026).

## Documenti

Manuale (il capitolo dei protocolli: la colonna «Valore», il catalogo in bozza), `CHANGELOG.md`, `NOVITA.yaml` (it/en),
il validatore (una sezione nel README: una sorgente Modbus TCP verso un simulatore, «Correct if»), `docs/COLLAUDI_IN_SOSPESO.md`.

## Verifica

- `cargo check`, `cargo clippy -- -D warnings`, `cargo test`, `pnpm build`, `pnpm exec vitest run`,
  `./scripts/check_static.sh` verdi.
- Locale: `start_editor_develop.sh` con un simulatore Modbus TCP (`pymodbus`): la colonna «Valore» si aggiorna ogni 2 s
  prima del Save; ⏸ ferma le richieste (log del simulatore).
- Nel cloud, sulla dev: CasaDomotica con tc620-garage, la scheda di `mcm260x_5ad_1` mostra i valori letti dalla seriale
  del pannello; il bus del pannello continua il suo giro (nessun errore di porta occupata).
- Catalogo: importare un modello, togliere tre righe, Save: il tipo ha solo i membri rimasti.
