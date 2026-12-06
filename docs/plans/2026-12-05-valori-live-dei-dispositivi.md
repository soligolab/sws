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

## Fasi successive (dev separate, ognuna col suo piano breve)

> **Fatte le fasi 0-3 (06-12-2026).** Resta la fase 4. Gli altri protocolli sono passati al seme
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
