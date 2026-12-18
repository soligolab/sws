# Inverter SunSpec — seme

> **Stato: abbandonato il 17-12-2026.** Nato il 02-11-2026 chiudendo il piano
> [inverter Solarman](../../archive/2026-11-01-inverter-solarman.md), che lo rimandava a un ramo successivo.
> Il 17-12-2026 è stata fatta la sessione di plan; poi il maintainer ha detto: «Ho fatto confusione, sunspec non mi
> interessa, pensavo parlassimo di ZCS, archivia le scelte fatte e riparcheggia il piano ma tra le idee abbandonate».
> Le scelte e le misure di quella sessione sono in fondo, in «La sessione di plan del 17-12-2026». Lo ZCS di casa
> (Solarman) resta nel piano dell'assenza prevista e delle code dell'inverter.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.** Qui ci sono l'idea e le misure del 02-11-2026, non un progetto.

## L'idea

Molti inverter (SMA, Fronius, SolarEdge, Huawei con l'adattatore, i Sofar recenti) espongono Modbus TCP secondo
**SunSpec**: a 40000 (o 50000, o 0) c'è la firma `SunS`, poi una catena di modelli `{id, lunghezza, registri}` fino a
`0xFFFF`. Con la catena, la mappa non si scrive: si **legge dal dispositivo** e si traduce nel vocabolario canonico
(`catalogo/canonico/inverter.json`) — per esempio il modello 103 (inverter trifase) dà potenza, tensioni, energia.

## Cosa c'è già (misurato il 02-11-2026)

- La sorgente Modbus TCP ha trasporti, `blocchi`, `min`/`max` e `testi`: una mappa SunSpec è una mappa come le altre.
- Il vocabolario canonico e `check_catalogo.sh` (sezione inverter) esistono.
- Manca: la lettura della catena, i fattori di scala SunSpec (`*_SF`, un registro che dà l'esponente: oggi `scale`
  è un numero fisso), un simulatore per i test.

## Domande per la sessione di plan

- La catena si legge **nell'IDE** (una «scoperta», come per OPC-UA, che genera la mappa) o **nel runtime** a ogni
  collegamento?
- I fattori di scala: un campo nuovo della mappatura (`scala_da: <registro>`) o la mappa generata li risolve una volta?
- Quale simulatore (pysunspec2 ha i modelli in JSON) e quali modelli per primi (101/103, 124 batteria, 160 MPPT)?

## E la scrittura (fase 2 del piano Solarman)

Scrivere su un inverter (modo di lavoro, limiti di carica) è lavoro a parte: lista bianca dei registri, conferma,
rilettura, audit. **Mai** i parametri di rete (CEI 0-21) né quelli della batteria. Va deciso nella stessa sessione o
in un seme suo.

## La sessione di plan del 17-12-2026

Se il lavoro riparte, si riparte da qui: le scelte valgono come proposta, ma il codice va rimisurato.

### Le scelte del maintainer (17-12-2026)

- **La catena dei modelli si legge con una scansione dall'IDE**: il pannello legge la catena su richiesta, come la lettura di prova, e l'IDE crea un dispositivo Modbus normale con indirizzi fissi (voce «SunSpec — leggi dal dispositivo» in «+ Dal catalogo…»).
- **Modelli della prima fase: inverter, MPPT, SOC e i contatori**: 1, 101-103, 111-113, 160, il 124 solo per lo stato di carica, e 201-204 (contatore di rete; il segno di W cambia fra le marche).
- **Niente scrittura**: tutto in sola lettura; la scrittura in un seme suo.
- **Vocabolario canonico: id nuovi** — `ac_power` (W, ≥ 0 in produzione), `ac_current`, `energy_ac_total` (kWh); DCW → `pv_power`, stringhe del 160 → `pv{n}_*` (non i moduli di accumulo degli ibridi), tensioni → `grid_voltage_l{n}`, stato → `inverter_status` e `inverter_status_code`.
- **Definizioni dei modelli scaricate una volta da sunspec/models** (Apache-2.0), a un commit fissato, con l'attribuzione in `third-party/`.
- **Una guardia del firmware**: a ogni collegamento il runtime rilegge la firma `SunS` e gli id dei modelli; se non tornano, i tag del dispositivo vanno Bad.
- Il dispositivo vero: il maintainer ha risposto «sì, in casa o in ufficio», poi ha chiarito che pensava allo ZCS, che non è SunSpec. **Nessun dispositivo SunSpec da provare.**

### Già fatto nel codice (misure del 17-12-2026)

- Sorgente Modbus con dispositivi e blocchi: DispositivoModbus.blocchi in sws-runtime/crates/sws-core/src/project.rs:868, BloccoModbus a :873. Un blocco è una richiesta sola per giro (sws-plugin-modbus/src/lib.rs:455 leggi_giro). Il validatore rifiuta i blocchi oltre 125 registri (sws-web/src/validate.rs:747).
- La mappatura ha formato sul filo, min/max e testi: RegisterMapping in project.rs:1082; scale è un f64 fisso (:1089), formato a :1097, sola_lettura a :1105, min/max a :1110-1112, testi a :1116. Il formato string(N) esiste (sws-core/src/tipo.rs:110), quindi le stringhe del modello 1 si leggono.
- La scala si applica nel codec in un posto solo: codec.rs:307 decodifica_formato, chiamata da decode_slot (lib.rs:620) sia nel giro sia nella lettura di prova. Una scala dinamica entra lì come scale × 10^sf.
- Il vocabolario canonico esiste con 31 id (catalogo/canonico/inverter.json). check_catalogo.sh:357-396 controlla che il gruppo «main» di un inverter usi solo quegli id, con la loro unità. Mancano gli id per la potenza AC dell'inverter, la corrente AC per fase e l'energia AC.
- La lettura di prova e i lavori dell'IDE passano dall'enum Job (sws-plugin-modbus/src/test_read.rs:299: Read, Setup, Ops, Lend). Il Job usa la sessione che gira o una connessione temporanea (temporary_tcp :698, read_tcp :796). Le rotte sono in router.rs:806 e :2238 (pannello), con il ponte cloud in remote.rs:1107. Una scansione SunSpec è un Job in più, con la stessa infrastruttura.
- L'IDE compila una VoceCatalogo in tipo, variabile e dispositivo: daCatalogo.ts:274. accesso «r» diventa sola_lettura (:159), i blocchi vanno sul dispositivo (:233), tipoMembro (:104) sceglie il tipo dalla scala. La finestra a due passi è in CatalogoDispositiviModal.tsx:64: prima il modello, poi unit, nome e gruppi. Una VoceCatalogo sintetica fatta dalla scansione riusa tutto questo.
- Un modello assente dal catalogo non rompe il dispositivo: useVoceCatalogo.ts tollera il 404.
- Sicurezza delle scritture già presente: write_min_role sul tag (project.rs:125) e member_write_roles sui membri (:166), lato server. Ogni scrittura va nell'audit come tag.write (sws-web/src/ws_audit.rs:199). require_confirm è sugli oggetti (synoptic.rs:198). sola_lettura è sulla mappatura.
- Strumento da riga di comando per provare una mappa sul campo: sws-plugin-modbus/examples/verifica_mappa.rs. Una scansione SunSpec da riga di comando può seguire lo stesso schema.
- Dispositivo finto per i test di cargo: Finto in sws-plugin-modbus/src/tests.rs:9, con registri per unità, eccezioni e unità mute.
- Dal 21-11-2026 ci sono enabled sulle sorgenti e tolerance_rounds (Tolerance in lib.rs:319). Un inverter che di notte perde risposte non lampeggia più.
- Simulatori: nel repo non c'è nessun simulatore Modbus. Il README di sws-validator (righe 1299-1394) usa un pymodbus lanciato a mano su 127.0.0.1:5020. Su questo portatile pymodbus non è installato, e la venv in tmp/venv-pip ha solo pip.
- Il validatore non ha sorgenti Modbus (README:1303): le prove Modbus si fanno su una copia del progetto, con un bus fatto a mano. La prova SunSpec sarà una sezione del README, come le altre.

### Le fasi proposte

- **F0 — Il piano** — Spostare il seme in docs/plans/ con git mv e scriverlo come piano, con le decisioni del maintainer. Aggiornare le righe nei due README (plans e semi) e i rimandi dal piano Solarman archiviato e dal seme 2026-11-10. Solo documenti, nessun codice.
- **F1 — Runtime: scala da registro e valori non implementati** — RegisterMapping riceve due campi nuovi con chiavi in inglese. scale_register: Option<u16> è l'indirizzo del registro sunssf, nella stessa area della mappatura. not_implemented: bool applica le sentinelle SunSpec secondo il formato. Mappatura e prepara (lib.rs:211, :231) li portano. In leggi_giro l'esponente viene dal blocco che lo contiene; se nessun blocco lo contiene, viene dalla cache del giro o da una richiesta sua. La scala effettiva è scale × 10^sf. Un sf pari a 0x8000, o fuori da -10..10, porta il tag a Bad. Un valore sentinella porta il tag a Bad prima della scala, e il registro lo dice una volta sola. La lettura di prova (TestRow, read_rows a test_read.rs:200) fa lo stesso e mette l'indirizzo dell'esponente nei suoi blocchi. scrivi (lib.rs:697) rifiuta, con un WARN, una scrittura su una mappatura con scale_register, finché la fase della scrittura non c'è. Validatore (validate.rs): segnala scale_register su un bit o una coil, con area diversa o uguale all'indirizzo della mappatura, e uno scale_register su una mappatura scrivibile. Aggiornare le Field di synoptic_schema.rs (vicino a :1378 e :1422), i tipi TS (RegisterMapping in types/index.ts:1405) e rigenerare lo schema.
- **F2 — Definizioni dei modelli e vocabolario canonico** — Scaricare i JSON di sunspec/models (Apache-2.0) per i modelli 1, 101, 102, 103, 111, 112, 113, 124 e 160. Annotare il commit. Il convertitore scripts/sunspec/from_models.py, con una ricetta scripts/sunspec/canonical.yaml, scrive una definizione SWS per modello: nome, offset, formato, unità, sf come nome del punto, canonico, gruppo, testi (enum St, bitfield Evt1). Le definizioni stanno nel crate, in sws-runtime/crates/sws-plugin-modbus/sunspec/<id>.json, caricate con include_str!. Vanno nel crate e non in catalog_root perché catalog_root punta a catalogo/dispositivi: lì le definizioni comparirebbero come modelli. Così restano anche della stessa versione del codice che le usa. Aggiungere a catalogo/canonico/inverter.json gli id della decisione 5. check_catalogo.sh riceve una sezione 4 per le definizioni SunSpec: id canonici e unità giusti, sf che puntano a un punto sunssf esistente, offset dentro la lunghezza del modello, fonte con licenza. Aggiungere l'attribuzione Apache-2.0 nella sezione licenze, d'accordo con il seme «avvisi delle dipendenze».
- **F3 — Scansione e composizione nel runtime** — Nuovo modulo sws-plugin-modbus/src/sunspec.rs. La funzione scan<D: Dispositivo>(dev, unit, timeout) legge due holding a 40000, poi 50000, poi 0. Riconosce la firma 0x5375 0x6E53. Segue la catena fino a 0xFFFF, con questi limiti: 64 modelli al massimo, lunghezza che non supera 65535, lunghezza zero accettata. Legge poi i dati di ogni modello noto, a pezzi di 120 registri al massimo. La funzione compose(catena, dati, definizioni) costruisce una VoceCatalogo JSON. La voce ha id sunspec/<mn>-<md> ripulito, marca = Mn, modello = Md, categoria inverter e verifica non_verificata con la data. Ha anche un blocco per modello (spezzato a 120 registri). I gruppi sono main (canonici), diagnostics (punti grezzi) e identity (stringhe del modello 1, spento di default). Le scale fisse sono, per esempio, 0.001 per passare da Wh a kWh, e scale_register porta il nome del punto sf. Ha decimals dall'sf letto e not_implemented su ogni punto. Fuori restano i punti non implementati al momento della scansione, i modelli sconosciuti (elencati nella risposta) e la seconda istanza dello stesso modello (elencata). Se nella catena ci sono il modello a float e quello intero, vince quello a float. Nuovo Job::SunSpec in test_read.rs:299, e scan_tcp/scan_rtu con through/on_its_own. Rotta POST /api/sources/modbus/sunspec nel router IDE (accanto a :806) e nel router del pannello (accanto a :2238). Ponte cloud /api/remote/sources/modbus/sunspec in remote.rs, sul modello di :1107, con un'attesa che cresce con i modelli. Ruolo: come la lettura di prova, perché la scansione legge soltanto. 409 nel cloud, 400 per un bus che non è Modbus. Esempio da riga di comando examples/sunspec_scan.rs: stampa la catena e con --dump scrive una fixture. La fixture condivisa è scripts/sunspec/fixtures/sim_3ph.json: modelli 1, 103 e 160 con due MPPT, un punto non implementato e un modello sconosciuto 120.
- **F4 — Simulatore SunSpec** — scripts/sunspec/simulator.py usa solo la libreria standard (sul portatile non c'è pip). Fa da server Modbus TCP con FC3, FC6 e FC16, e risponde con un'eccezione 2 fuori dall'immagine. Prende l'immagine dalla fixture di F3. Opzioni: --port (5021), --unit, --base 40000|50000|0, --dynamic-sf (W_SF passa da -1 a 0 ogni 10 s e W cambia con lui), --vary (potenza che cambia, per la colonna Valore), --self-test (avvia, legge la firma, si chiude). Usare python3 -I. Sempre su 127.0.0.1, e chiuso a fine prova.
- **F5 — IDE: la voce SunSpec nella finestra del catalogo** — In testa all'elenco di CatalogoDispositiviModal.tsx c'è una voce sintetica «SunSpec — leggi dal dispositivo», per TCP e RTU. Al secondo passo: unit id (default 1; un suggerimento dice 126 per SMA) e il pulsante «Leggi dal dispositivo». Il risultato elenca i modelli: usati, sconosciuti, non usati. Poi vengono nome e gruppi come oggi (regola 3: il nome prima, Annulla non crea niente) e daCatalogo sulla voce ricevuta. In api/client.ts: modbusSunSpecScan con suImpianto. In types: RegistroCatalogo.scale_register, not_implemented e decimals. In daCatalogo.ts: scale_register diventa l'indirizzo del punto sf; il tipo del membro è f32 se c'è scale_register; decimals vince su decimaliDa. Anche useTestRead manda scale_register e not_implemented. Nella riga del registro (TabellaRegistriModbus, finestra ⚙) compare un'indicazione in sola lettura «× 10^sf da @n»: un solo posto scrive il campo (regola 2). Testi it/en.
- **F6 — Documenti e prova nel validatore** — Nuova sezione nel README di examples/templates/sws-validator: «Communication ▸ SunSpec inverter read from the device (IDE)». In inglese, con l'italiano dove serve. Dice dove, gli oggetti, l'azione e «Correct if». Le prove: simulatore su 5021; copia del progetto; bus TCP 127.0.0.1:5021; «+ Dal catalogo…», poi SunSpec, poi unit 1; elenco 1, 103, 160 e 120 sconosciuto; nome «inv»; il tipo ha ac_power, grid_voltage_l1..3, pv1_power e pv2_power; la colonna Valore mostra W con la scala; con --dynamic-sf il valore resta continuo; con --base 50000 funziona uguale; su un pymodbus qualunque esce «nessuna firma SunSpec a 40000, 50000, 0»; TmpTrns non implementato non è nell'elenco. Poi: HOWTO §38 «Leggere un inverter SunSpec»; T04_modbus.md e 06_protocols.md; 13_api_reference.md con la rotta nuova; CHANGELOG [Unreleased]; NOVITA.yaml it/en; voci SS-1…SS-n in COLLAUDI_IN_SOSPESO.md che rimandano al validatore; STATUS.md.
- **F7 — Scrittura (solo con la decisione 6 B o C)** — Si aggiunge il modello 123: WMaxLimPct, WMaxLim_Ena e i tempi WinTms/RvrtTms, più Conn solo se il maintainer lo vuole. Con la scelta C si aggiunge il modello 124: WChaMax, InWRte, OutWRte, MinRsvPct, StorCtl_Mod. Lista bianca: nelle definizioni access rw solo per quei punti, tutto il resto sola_lettura. Mai i modelli 121, 126-136 e 7xx (CEI 0-21). scrivi legge lo sf prima di scrivere, codifica con scale × 10^sf e poi riletture al giro dopo. Il gruppo controls ha member_write_roles = Admin. Il validatore avvisa se un oggetto scrive un membro di controls senza require_confirm. L'audit tag.write c'è già.

### Le correzioni del critico

- «Un inverter che di notte perde risposte non lampeggia più» è falso per i dispositivi nuovi. Tolerance parte da 0 («Zero = as before», sws-plugin-modbus/src/lib.rs:317). tolerance_rounds è un u8 senza default diverso (sws-core/src/project.rs:719). impostazioniBus in daCatalogo.ts imposta solo diagnostica:true, mai tolerance_rounds. Un inverter SunSpec creato dal catalogo va Bad al primo giro perso.
- Rischio «Il min/max dal vocabolario limita il danno»: il vocabolario non ha min/max. Le chiavi dei punti di catalogo/canonico/inverter.json sono solo id, unita, descrizione e segno. I min/max stanno nei file dei modelli (per esempio sofar/_hyd_es.json, pv_power max 9000). La composizione deve quindi calcolarli, per esempio dalla targa del modello 120 (WRtg), oppure la voce nasce senza limiti.
- Deciso_da_me, «in catalog_root comparirebbero nell'elenco come modelli»: è falso. I file che cominciano con «_» non entrano nell'elenco (sws-web/src/catalogo.rs:166) e fanno da base per «includi» (sofar/_hyd_es.json). Tenere le definizioni nel crate con include_str! si può ancora fare, ma il motivo vero è un altro: la versione delle definizioni è quella del codice, e il crate non dipende da catalog_root.
- «La scala si applica nel codec in un posto solo: codec.rs:307»: è vero solo a metà. Senza tipo dichiarato, codec.rs:133-135 fa u16 × scala. Con un tipo dichiarato e senza formato, il codec non applica la scala: la applica il TagDb dal tag o dal membro (commento codec.rs:124-126). Le mappature del catalogo hanno sempre un formato (daCatalogo.ts:165, `formato: r.formato ?? "u16"`). Una mappatura fatta a mano con scale_register e senza formato non passa da :307, quindi il validatore deve chiedere il formato insieme a scale_register.
- «Nel repo non c'è nessun simulatore Modbus»: è vero solo in parte. In Rust ci sono già due server MBAP fatti a mano: fake_server a test_read.rs:905 e fake_server_rw a test_read.rs:957, con FC03 e FC06. Sono una base di circa 30 righe per un simulatore `cargo run --example`, senza Python.
- Rischio 3, «La composizione mette ogni modello in un blocco»: è falso per il modello 160. Il modello occupa 8+20·N registri, e con N ≥ 6 passa i 120 e si spezza. I suoi sf (offset 0-3) restano solo nel primo pezzo. Lo stesso vale nella lettura di prova: blocks() (test_read.rs:164) separa le righe distanti più di MAX_GAP = 8. L'esponente va quindi cercato in tutti i blocchi letti nel giro, non nel blocco del valore. La «richiesta sua» di F1 copre il caso, ma la frase del rischio è sbagliata.
- F3, «ponte cloud con un'attesa che cresce con i modelli»: il ponte non conosce i modelli prima della scansione. remote_modbus_read (remote.rs:1107) calcola l'attesa dalle righe del corpo e la limita fra 10 e 70 s. Per la scansione serve un tetto fisso e una scadenza dentro il Job del pannello (per esempio 55 s, poi una risposta parziale con «scansione interrotta»).
- «Ruolo: come la lettura di prova» è ambiguo. In locale la lettura di prova chiede Operator (operator_routes, router.rs:782-823). La rotta cloud /api/remote/sources/modbus/read sta invece in system_ctrl_routes (router.rs:1058), con require_admin a :1213. Bisogna dire che la scansione segue tutte e due le regole: Operator in locale e Admin nel cloud.
- F3: Finto è una struct privata del modulo di test (sws-plugin-modbus/src/tests.rs:9). I test di sunspec.rs non la vedono se Finto non diventa pub(crate) o se i test non vanno in tests.rs. tests.rs manca nell'elenco dei file di F3.
- Gia_fatto, audit: ws_audit.rs:199 è un aiuto dei test. Le righe vere di audit tag.write sono router.rs:4555 e router.rs:11274. require_confirm sta in sws-web/src/synoptic.rs:198, non in sws-core.
- Decisione 1, opzione C («prima si chiude fix/sito-legale»): in un lavoro senza supervisione non si può fare. Lo squash in main chiede la conferma del maintainer (CLAUDE.md, Definition of done e Git workflow, punto 4). Quindi C vuol dire «SunSpec non parte in questa sessione», non «parte da main».
- Decisione 5 e ricetta: «i moduli del 160 → pv{n}_*» è sbagliato sugli ibridi. Il Fronius Gen24, per esempio, mette nel modello 160 anche la carica e la scarica della batteria come moduli 3 e 4 (IDStr «StCha» e «StDisCha»). Diventerebbero pv3_power e pv4_power. Sugli ibridi anche DCW del 103 può contenere la batteria, e allora DCW → pv_power non vale più.
- F1, togliere la «richiesta sua» per lo sf (il caso dello sf fuori da ogni blocco). Il validatore dà un errore se scale_register non cade in un blocco del dispositivo con lo stesso `ogni`, o se manca `formato`. In leggi_giro lo sf si cerca in tutti i blocchi letti nel giro (letti_blocchi), non solo nel blocco del valore. Il codice è più piccolo e i casi da provare sono meno.
- F1, i file mancanti: il tipo TS ModbusTestRow (types/index.ts:2160), che deve portare scale_register; lo schema rigenerato, controllato da check_synoptic_schema; le voci nuove del glossario nel seme codice-in-inglese («scale register», «not implemented»), da scrivere prima del commit (docs/regole/lingua.md:63).
- F2, l'attribuzione non deve aspettare il seme «avvisi delle dipendenze». Basta la procedura che c'è già in third-party/README.md: un file third-party/sunspec-models.md, una riga nella tabella, e la licenza in third-party/licenses/Apache-2.0.txt, che c'è già. «La sezione licenze» dell'analisi è troppo vaga.
- F3 è troppo grande per un lavoro senza supervisione. Va divisa in due. F3a: sunspec.rs con scan e compose come funzioni pure, i test con Finto (reso pub(crate) o i test in tests.rs) e l'esempio sunspec_scan. F3b: Job::SunSpec, con i rami in serve, given_up, what e fail (test_read.rs:331-410); le rotte locali e del pannello; il ponte cloud con un tetto fisso e una scadenza nel Job; i test 409 e 400. Un commit e la definizione di fatto completa per ciascuna.
- F3, il controllo duplicato di check_catalogo in Rust va tolto. Il test Rust scrive un file golden (scripts/sunspec/fixtures/sim_3ph.voce.json) e lo confronta. check_catalogo.sh controlla lo stesso file, e vitest lo passa a daCatalogo in F5. Il formato della VoceCatalogo resta così uno solo fra Rust e TS.
- F4, il simulatore conviene scriverlo come esempio Rust (examples/sunspec_sim.rs), partendo da fake_server_rw (test_read.rs:957), con lo stesso lettore della fixture usato dai test. Così non c'è un secondo lettore in Python. Se si tiene Python, solo la libreria standard: sul portatile non c'è pip.
- F4 prima della parte manuale di F3b. La prova sunspec_scan contro il simulatore richiede il simulatore.
- F5, un test vitest in più: TabellaRegistriModbus, dopo una modifica della scala o della sola lettura, conserva scale_register e not_implemented (setRegister fa un merge, ma il test lo deve dimostrare).
- Ogni fase finisce con tutti e cinque i controlli (cargo check, cargo test, pnpm build, vitest, check_static) e con un commit suo, non solo F1 e F6. Le build di cargo vanno nella target del repo, mai in /tmp: sul portatile /tmp sta in RAM.
- Se il maintainer sceglie la guardia del firmware (decisione nuova), serve una fase F3c piccola: il campo `expect` del dispositivo in project.rs, il controllo a ogni collegamento in lib.rs, il test con Finto e la riga nel README del validatore.

### Scelte tecniche già prese nella sessione

- La scansione e la composizione stanno nel runtime, in sws-plugin-modbus/src/sunspec.rs, come un Job nuovo. Si testano da capo a fondo con Finto, e nel cloud le fa il pannello che vede l'impianto, come la lettura di prova.
- Le definizioni dei modelli stanno nel crate, caricate con include_str!. Non vanno in catalog_root: catalog_root è catalogo/dispositivi, e lì comparirebbero nell'elenco come modelli. Così restano anche della stessa versione del codice.
- Le definizioni si convertono da sunspec/models (Apache-2.0) con uno script e una ricetta, come da_solarman.py. Fonte, commit e licenza vanno nei file, e l'attribuzione va nella sezione licenze.
- Le chiavi nuove sono in inglese (scale_register, not_implemented, decimals), secondo la regola del codice in inglese. Nessuna chiave esistente cambia.
- L'ordine delle basi è 40000, 50000, 0. Area holding. Al massimo 64 modelli. Un blocco per modello, spezzato a 120 registri.
- I gruppi sono main (canonico), diagnostics (punti grezzi) e identity (stringhe del modello 1, spento di default).
- Quello che la scansione trova non implementato resta fuori dalla mappa. Il runtime porta a Bad le sentinelle che arrivano dopo, ma non lo 0 di un acc32, perché è un valore vero.
- Se la catena ha tutti e due i modelli, vince quello a float (111-113) su quello intero (101-103). Della seconda istanza di un modello si legge solo la prima; le altre si elencano.
- Fino a una fase di scrittura tutti i punti sono sola_lettura. Il runtime rifiuta la scrittura su una mappatura con scale_register.
- La voce scansionata non si salva nel catalogo dell'utente. Il modello del dispositivo è sunspec/<mn>-<md>@1, e il catalogo non lo risolve: oggi questo è già tollerato.
- La scansione legge soltanto: ha il ruolo della lettura di prova, non quello di Admin del setup.
- RTU e TCP usano lo stesso codice. Si prova solo su TCP, con il simulatore.
- Il simulatore usa solo la libreria standard di Python, perché sul portatile non c'è pip. Ha una fixture condivisa con i test di cargo.
- La prova nel validatore è una sezione del README, con una copia del progetto e il simulatore, come le altre prove Modbus: il template non ha sorgenti Modbus.
- Il runtime non controlla di nuovo la catena a ogni collegamento. Quel controllo va nel piano come punto per dopo.
- Lo storico della variabile resta com'è oggi (spento). Lo cambia il lavoro sul seme 2026-11-10 («storico» per gruppo), se il maintainer lo decide là.
- decimals viene dallo sf letto alla scansione (sf = -1 dà 1 decimale).
- Decisione 3 (sf a runtime o una volta sola): l'opzione B è sbagliata per costruzione sui dispositivi con sf dinamico, quindi non c'è una vera scelta. Default A: scale_register sulla mappatura, e i modelli float 111-113 quando ci sono. La chiave nuova è facoltativa e non cambia i progetti esistenti.
- Decisione 8 (da dove si crea l'inverter nell'IDE): l'opzione A segue il flusso e le regole che ci sono già (prima il nome, Annulla non crea niente). Default A: una voce «SunSpec — leggi dal dispositivo» in testa a «+ Dal catalogo…».
- I punti non implementati al momento della scansione: non è una scelta del maintainer, ma l'analisi la risolve male. Di notte molti inverter mettono le sentinelle nei punti misurati, e una scansione notturna toglierebbe W, A e V. Default: i punti di «main» della ricetta entrano sempre. Si escludono solo i punti di «diagnostics» con una sentinella. Se più della metà dei punti misurati è una sentinella, l'IDE avvisa: «inverter a riposo? rifai la scansione di giorno».
- La normalizzazione di St in inverter_status: default OFF → off, SLEEPING → standby, STARTING → starting, MPPT e THROTTLED → running, SHUTTING_DOWN → off, FAULT → fault, STANDBY → standby. Il codice grezzo va in inverter_status_code.
- I moduli del 160 sugli ibridi: default pv{n}_* solo per i moduli con un IDStr che non indica l'accumulo (St*, Batt*, Stor*). Gli altri moduli vanno in diagnostics.
- Il tipo dei contatori di energia con scale_register: default f64 per acc32 e acc64 (un f32 perde i Wh oltre circa 16 MWh). Per gli altri punti f32.
- tolerance_rounds per un bus creato da una scansione SunSpec: default nessun cambio. Le assenze di notte sono il tema del seme 2026-11-10 (livello 3).
- Dove si salva la voce scansionata: default da nessuna parte (modello `sunspec/<mn>-<md>@1`, già tollerato). Due inverter uguali si scansionano due volte.
- Il suggerimento nella finestra: default unit 126 per SMA e porta 1502 per SolarEdge, che ha una connessione TCP sola.
- La dev con SunSpec: in un lavoro senza supervisione non si fa. Lo squash chiede il tuo collaudo, e il piano 2026-12-13 dice che le dev le costruisce solo la sessione A su `ufficio`, mentre questa sessione gira sul portatile. Il ramo resta pronto e non va in main.

### Rischi

- Senza un inverter vero gli offset, i segni (W di un ibrido che carica dalla rete) e il comportamento dello sf non sono verificati. La mappa nasce «non_verificata».
- Un aggiornamento del firmware può spostare i modelli. Allora i tag leggono registri sbagliati senza nessun avviso, finché qualcuno non rifà la scansione. Il min/max dal vocabolario limita il danno.
- Se lo sf non sta nello stesso blocco del valore, i due vengono da due richieste e possono non andare d'accordo. La composizione mette ogni modello in un blocco, ma una mappa fatta a mano può non farlo.
- lib.rs e test_read.rs sono appena cambiati con la dev.52, e MS-1…MS-6 non sono ancora collaudati. Un difetto nuovo si confonderebbe con quelli. I campi nuovi sono opzionali, ma le prove Modbus vanno rifatte tutte.
- Lo stesso giro tocca anche altri semi. Il seme 2026-11-10 tocca daCatalogo.ts e lo storico. Il seme «avvisi delle dipendenze» tocca le licenze, e l'attribuzione Apache-2.0 dei modelli SunSpec ci entra. Ci possono essere conflitti se le fasi non hanno ognuna il suo commit.
- Il lavoro senza supervisione ha bisogno di GitHub per sunspec/models. Senza rete, le definizioni si scrivono a mano dalla specifica, con più rischio di errori di offset.
- Nel cloud la scansione fa circa 10-15 richieste attraverso gateway e pannello. L'attesa del ponte va dimensionata, altrimenti scade prima della risposta.
- Su un dispositivo Modbus che non è SunSpec, la lettura a 0, 40000 e 50000 dà eccezioni oppure valori a caso. Solo la firma esatta 0x53756E53 vale come SunSpec.
- SMA usa l'unit 126 per SunSpec: con l'unit 1 la scansione dice «nessuna firma». Il suggerimento nella finestra deve dirlo.
- CasaDomotica non si tocca. I campi nuovi non cambiano i progetti esistenti, quindi non serve nessun adeguamento.
- Scansione di notte: con le sentinelle nei punti misurati, la regola «fuori ciò che non è implementato» toglie dalla mappa i punti principali senza nessun avviso.
- Gli ibridi (Fronius Gen24, SolarEdge StorEdge) mettono la batteria nei moduli del 160 e a volte in DCW del 103. pv_power e pv{n}_* uscirebbero sbagliati, senza un dispositivo vero che lo mostri.
- SolarEdge accetta una sola connessione Modbus TCP (porta 1502). Se il bus della bozza non coincide con quello che gira, la scansione apre una connessione temporanea. Il dispositivo la può rifiutare, o può far cadere la sessione che gira.
- La scansione blocca la sessione che gira per tutta la sua durata: circa 25 richieste su un SMA con 15 modelli. Su RTU, con tre basi da provare e un'unità muta, l'attesa arriva a 3 timeout prima della risposta «nessuna firma».
- Il vocabolario non ha min/max. Una mappa SunSpec nasce senza limiti di plausibilità, se la composizione non li ricava dal modello 120.
- Il seme «sorgenti 2026-11-10» e SunSpec toccano tutti e due daCatalogo.ts nello stesso lavoro senza supervisione. Con i rami annidati, l'ordine dei rami decide i conflitti. Va fissato prima di partire.
- Un f32 per un contatore di energia con sf perde risoluzione oltre circa 16 MWh. Lo storico mostra allora scalini.
- Il download di sunspec/models in un lavoro senza supervisione può essere bloccato. Se passa, sono dati non fidati: vanno in una cartella loro e si leggono con python3 -I, e la licenza al commit fissato va controllata prima di copiarli.
- Le definizioni Solarman di oggi (StephanJoubert, Apache-2.0) non sono in third-party/README.md. Il buco c'è già, e SunSpec lo ripeterebbe se non si aggiunge la riga.
