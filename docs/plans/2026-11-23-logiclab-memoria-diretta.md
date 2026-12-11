# La sorgente LogicLab a memoria diretta (`kind: logiclab`)

> **Piano del 23-11-2026**, sessione di plan col maintainer su `elitedesk`, dopo una lettura in parallelo del manuale
> LLExec, degli header dei plugin, della toolchain e del codice SWS, due proposte indipendenti e una revisione critica.
> Richiesta arrivata a Pixsys: un driver SWS che legga e scriva le variabili di un PLC LogicLab **senza passare dai
> protocolli**, accedendo all'area di memoria dove il runtime le tiene, e che le mappi **da solo** da
> `/data/logiclab/PLC.sym.xml`, il file che l'IDE LogicLab scrive a ogni download. Tutti i dispositivi con LogicLab:
> arm64 (WP630, TC620, PLX800) e arm32 (TY570/RV1106).
>
> **Decisioni del maintainer**: plugin nostro dentro LLExec e modifica di `LLExecLinux.conf` ammessi; schema **(B)**
> «copia e casella di posta» in **due tempi** (prima senza agganci al ciclo real-time, poi la copia a fine ciclo e le
> scritture a inizio ciclo); lettura e scrittura; **dopo** [il PLX800 in SWS](../archive/2026-11-23-plx800-sws-e-modulo-io.md);
> CODESYS dopo ([seme](semi/2026-11-23-codesys-memoria-diretta.md)). Il materiale di Axel sta in `tmp/LogicLab/`
> (manuale SP10013, `PluginHeaders_2.22.61.zip`, `Toolchain.zip`) e non si committa. 10–13 sessioni.

## Cosa è stato misurato sul PLX800 (23-11-2026, sola lettura)

- **LLExec 3.2.29** (gli header sono **2.22.61**: rischio di ABI), da root, `logiclab.service`
  (`WorkingDirectory=/data/logiclab`, `ExecStartPre=/usr/lib/logiclab/setup-logiclab.sh`, `Restart=on-abort`),
  `mlockall` attivo (VmLck 1,1 GB), capability piene, niente seccomp.
- `LLExecLinux.conf` è un symlink verso `configs/RK3399/PLX800/LLExecLinux.conf`, creato da `setup-logiclab.sh` **solo
  se manca**. Conf: dati 1 MB, ritentivi 4 KB, codice 4 MB; task Fast io 5 ms, Slow 10 ms, Background; datablock memo
  1–4, 100 (sola lettura), 101; 17 plugin Axel (fra cui `LLSymbolsServer`, OPC-UA, WebServer, MQTT).
- **Le variabili sono in mapping anonimi privati** di LLExec: DATA+RETAIN `0x7f7571000000-0x7f7571101000`, codice
  `0x7f7579…`, datablock `0x7f7581000000-0x7f758102a000`. Il container SWS è rootless: da fuori non si arriva.
- **`PLC.sym.xml`** (162 KB): `<LLSymbolTable CodeId DataRelocation="none" is64bit isBigEndian …>`; `GlobalVars/Var`
  con `Name`, `Type`, `Addr` assoluto; per le variabili sui datablock `DataBlockType`, `DataBlockNumber`,
  `DataBlockIndex`, `Access` (1 sola lettura, 3 lettura/scrittura); `Dims`, `length` per le stringhe; `Structures/Stru`
  con offset relativi `0x0[n]`; `Enums`; `DataBlocks/DBlock` (65009 = DATA, 65010 = RETAIN, i blocchi della conf, i
  blocchi di sistema anche su heap). Il progetto di prova ha tre variabili utente: `cnt` nell'area dati, `ProvaInt` e
  `ProvaBool` sul blocco 101.

## Fase 0, sessione 1 (30-11-2026, `ut1-HP-EliteBook-850-G6`, sola lettura)

Il PLX800 risponde solo all'indirizzo `pixsys@192.168.1.70` (il nome mDNS no). Artefatti in
`sws/tmp/logiclab/2026-11-30/`. Niente è stato cambiato sul dispositivo.

- **Il dispositivo è cambiato dal 23-11**: **PixsysOS 2.2.0** (era 2.1.3) e **LLExec 3.2.46** (era 3.2.29; sha256
  `7cfb86b1…`). SWS non gira più sul PLX800: ci sono solo i due container di atvise.
- **Le aree del PLC hanno gli stessi indirizzi del 23-11**, con un'altra versione di LLExec e dopo riavvii: DATA+RETAIN
  `0x7f7571000000` (1028 KB), codice e debug `0x7f7579000000` (8448 KB), datablock `0x7f7581000000` (168 KB). Oggi le tre
  aree sono `rwxp`. È un indizio forte di indirizzi fissi, ma non una prova: il confronto fra due riavvii della stessa
  versione resta da fare.
- **I blocchi di sistema 65000-65006 non stanno in quelle aree**: 65000-65003 e 65019 sono sullo stack del processo
  (`0xffffbe7a…`), 65004-65006 e 65015 sullo heap (`0xaaaacc…`). Il piano li esclude già (solo DATA, RETAIN e i memo
  della conf).
- **La lettura da root via `/proc/992/mem` funziona**: `cnt` (INT a `0x7F7571000014`) sale di 200 al secondo e
  ricomincia da -32768; `sysTimer` sale di 1000 al secondo; `sysHours/Minutes/Seconds/Year` danno l'ora del pannello.
  L'indirizzo `Addr` di `PLC.sym.xml` è l'indirizzo vero nel processo (`DataRelocation="none"`).
- **`PLC.sym.xml`**: `Version="1.5"`, `CodeId="0x6F9287DB"`, `dataSignature="0x32177333"`, `is64bit="true"`; 95
  datablock, 55 globali, 19 strutture, 30 enum. Il progetto `TestVar` ha una sola variabile utente, `cnt`. Il file è
  stato riscritto alle 13:00 con LLExec acceso dalle 8:29: è un download, e gli indirizzi di stack e heap scritti nel
  file sono quelli del processo in corso.
- **I thread di LLExec** (32): `ControlTask` SCHED_FIFO 20, `IOTimerHandler` FIFO 60, `LLScheduledTask` FIFO 36, i task
  CANopen ed EtherCAT fino a FIFO 71, tutti sulla CPU 0; i thread non real-time (WebServer, MQTT, GDB, LLScanServer) sulle
  CPU 1-3. Il thread helper del plugin (SCHED_OTHER) starà con questi ultimi.
- **Il formato `<plugin>`**: `<plugin filename="…/lib/X.so"/>`, con i parametri in un attributo `params="…"`
  (`LLXPlugin_Alarms`) o in un elemento figlio (`<WebServer http_port="9090" …/>`).
- **`configs/` è scrivibile**: `/data` è un overlay con la parte scrivibile in `/mnt/data/overlay/upper`, e anche `/etc`
  è un overlay. `/usr/lib/logiclab` (dove sta `setup-logiclab.sh`) è sulla squashfs in sola lettura.
- **I plugin di Pixsys sono C++ e chiedono GLIBC_2.38** (`LLXPlugin_PixsysRk3399.so`, `LLXPlugin_Alarms.so`):
  esportano `InitializePlugin`, `GetFunctionDefs`, `GetDataBlockDefs` e anche `GetPluginParDatabase`. Sull'arm64 non serve
  una toolchain con glibc vecchia: basta una glibc non più nuova di quella del dispositivo (2.39). Il vincolo di glibc 2.23
  resta per il TY570 armhf.
- **Il carico**: load average 6,5 su 6 core, quasi tutto atvise (`atserver` 22 %), Chromium e weston; LLExec 4 %.

## Fase 0, sessione 1 — il banco dei guasti (30-11-2026, col sì del maintainer)

Un plugin sonda in C (`tmp/logiclab/probe/`, cross gcc aarch64 di Ubuntu 24.04, glibc 2.34 richiesta) e lo script
`banco.sh`: copia la conf originale in `LLExecLinux.conf.prima-sws-20261130`, aggiunge **una** riga `<plugin>` fra
marcatori, riavvia `logiclab`. Alla fine la conf è tornata identica all'originale (`diff` vuoto), il PLC gira e i due
`.so` di prova sono stati tolti da `/data/logiclab/lib`.

| Caso | Esito |
|---|---|
| plugin sano (`params="ok"`) | carica; il PLC gira |
| `.so` che non c'è | **LLExec esce con stato 14**, `Restart=on-abort` non riparte: **PLC fermo finché qualcuno non interviene** |
| simbolo non risolto | uguale: stato 14, PLC fermo |
| `InitializePlugin` → FALSE | uguale: stato 14, PLC fermo |
| SIGSEGV in `INIT_L0` | systemd riparte 5 volte in 10 s, poi «Start request repeated too quickly»: **PLC fermo** |
| SIGSEGV nel thread helper, 3 s dopo l'avvio | ciclo di riavvii: il PLC gira 3 s per volta |

**La sequenza delle chiamate** (plugin sano):
- avvio: `InitializePlugin` e `GetFunctionDefs` nel thread principale (SCHED_OTHER); `RTNOTIFY ev=10` (PLC_ENDLOAD) da
  `ControlTask` (FIFO 20); poi da `LLSystemTask` (FIFO 1) `ev=6` (STARTRT, `rt=65535`), `INIT_L0`…`INIT_L5`, `ev=11`
  (WARMRESTART), `ev=1` (STARTPLC);
- arresto: `ev=8` (STOPPINGRT), `ev=2` (STOPPLC), `SHUTDOWN`, `ev=7` (STOPPEDRT) da `LLSystemTask`, poi `DestroyPlugin`
  nel thread principale. **STOPPLC arriva prima dello shutdown**;
- un thread creato in `INIT_L0` con `PTHREAD_EXPLICIT_SCHED` e SCHED_OTHER parte come SCHED_OTHER: l'helper non eredita
  la priorità real-time di `LLSystemTask`.

**Cosa vuol dire.** È il caso che il piano chiama «un guasto che lascia il PLC fermo senza rimedio automatico». Il
piano prevede già le difese, e il banco dice quali bastano:
1. `.so` mancante, simbolo non risolto: li ferma solo la **prevenzione**. `llx-ensure.sh` in `ExecStartPre` mette la
   riga solo se il preflight `dlopen` in un processo a parte riesce. Dopo, nessuno riparte da solo.
2. FALSE: il plugin **restituisce sempre TRUE** (già nel piano).
3. SIGSEGV: con `Restart=on-abort` systemd riesegue `ExecStartPre`. `llx-ensure.sh` può contare gli avvii sporchi
   (2 in 10 minuti) e **togliere la riga** prima del terzo avvio: il PLC riparte senza il plugin. È più forte del
   plugin «inerte» del piano, perché vale anche per un crash dentro LLExec causato dal plugin. Il limite di systemd (5
   avvii in 10 s) arriva prima, se il crash è immediato: il drop-in deve alzare `StartLimitBurst` o contare dal primo.
4. Quello che resta a Pixsys: se un drop-in nostro può cambiare `Restart=` e i limiti di `logiclab.service`, e se
   preferiscono che LLExec salti un plugin che non carica invece di uscire.

## Fase 0, sessione 1 — il primo download col progetto di prova (30-11-2026)

Progetto `TestVar` in LogicLab (sul PC del maintainer): le globali `cnt` e `arr` (`ARRAY[0..9] OF INT`), e le locali di
`main` `swsReal`, `swsLReal`, `swsBool`, `swsDword`, `swsString` (`STRING[20]`), `swsTime`, `swsDT`. I nomi corti
(`r`, `s`, `st`, `dt`) LogicLab li rifiuta: non distingue maiuscole e minuscole, e sono parole del linguaggio.

- **Le locali** stanno in `Programs/Prog Name="MAIN"/Var`, con l'indirizzo assoluto nell'area dati come le globali. Una
  variabile che il codice non usa (`swsDT`) **non è nella tabella**.
- **I layout, letti da `/proc/PID/mem`**: REAL, LREAL, DWORD, INT little-endian; BOOL un byte (0/1); l'array è
  contiguo; **TIME è un intero a 32 bit in millisecondi**; **STRING[20] è un testo chiuso da zero, senza byte di
  lunghezza**, in 22 byte. DATE_AND_TIME resta da misurare (serve una variabile usata dal codice).
- **`CodeId` cambia a ogni download** (`0x6F9287DB` → `0x34DA69E4` → `0x3C5F9296`): è l'identità del codice che serve alle
  scritture, e sta nel file dei simboli.
- **Correzione delle 16:30 (30-11-2026): il crash non era del download a caldo, era del programma di prova.** Il codice
  che ho dato al maintainer scrive `arr[cnt MOD 10]`, con `cnt` INT che sale di 200 al secondo. Dopo 32767 `cnt` diventa
  negativo, `cnt MOD 10` dà un indice negativo e il programma scrive **fuori dall'array**: LLExec va in SIGSEGV. Con
  `cnt` che riparte da 0 a ogni avvio, il crash si ripete **ogni 195 s** dalle 14:54 alle 16:28 (19 volte), con la sonda,
  col ponte e senza niente. Il download a caldo delle 14:50 conservava un `cnt` già negativo: per questo il crash è
  arrivato 28 s dopo. Il ponte ha retto ogni riavvio (Bad, poi di nuovo Good in circa 1,5 s). La riga giusta:
  `arr[(cnt MOD 10 + 10) MOD 10] := cnt;`. La frase qui sotto resta com'era scritta, ed è sbagliata:
- **LLExec 3.2.46 va in crash dopo un download a caldo**: SIGSEGV 28 s dopo il download con la sonda, **e 16 s dopo anche
  senza la sonda** (14:54:00 → 14:54:16; conf originale). Il processo muore **senza notifiche** (niente STOPPLC né
  SHUTDOWN); systemd lo riavvia in 0,4 s e il PLC riparte da zero (`cnt` da 0). LogicLab mostra «connected» rosso e si
  ricollega. Nessun core dump: `core_pattern` è `/bin/false`. **La causa non è il plugin.** Per il ponte vuol dire che un
  download a caldo è, oggi, un riavvio del processo: il socket si chiude, la sorgente va Bad e si ricollega.

## Fase 0, sessione 1 — stop e restart da LogicLab, con la sonda (30-11-2026)

LogicLab 3.2.46 non ha «Start» dopo uno stop: offre Hot, Warm e Cold restart. Ogni comando lascia LogicLab bloccato
alcuni secondi (domanda per Axel). Il processo di LLExec resta lo stesso per tutta la prova (nessun riavvio).

| Azione | Notifiche (tutte da `ControlTask`, FIFO 20) | Variabili |
|---|---|---|
| Stop | `ev=2` STOPPLC | `cnt` fermo, `sysTimer` continua; la memoria si legge |
| Hot restart | `ev=10` ENDLOAD, `ev=12` HOTRESTART, `ev=1` STARTPLC | tutte conservate (`cnt` riparte da dove era) |
| Warm restart | `ev=10`, `ev=11` WARMRESTART, `ev=1` | non ritentive azzerate |
| Cold restart | `ev=10`, **`ev=11`**, `ev=1` | non ritentive azzerate |

- **Warm e Cold danno la stessa notifica** (`ev=11`): dal plugin non si distinguono. Per il ponte non serve: dopo
  `ev=11` e `ev=12` i valori si rileggono comunque.
- **Il ponte segue tre stati**: STOPPLC → Uncertain (valori fermi ma letti); ENDLOAD → si rilegge `PLC.sym.xml` e si
  confronta `CodeId`; STARTPLC → Good. Un download a caldo, oggi, è un riavvio del processo senza notifiche (sezione
  sopra).
- **I ritentivi** li gestisce `MemoryBackUpFile`: carica e salva da `/data/logiclab/retain/` le aree a indirizzo fisso
  (RETAIN `0x7f7571100000`, i datablock M2, M3, M4). L'area degli allarmi sta sullo heap e si sposta a ogni avvio
  (`0xffff94003480` → `0xffff60003480`). Che una scrittura del ponte finisca nel file resta da provare.
- **Un dettaglio da capire**: dopo Warm e Cold `swsReal` (locale di `main`) ha decimali che non vengono da passi di 0,25
  partendo da 0 (823,18; 974,97). Forse le locali non si azzerano come le globali. Non cambia il ponte.

**Resta della fase 0**: il prototipo dell'helper letto da un container rootless per 30 minuti, senza overtime. Serve
SWS di nuovo sul PLX800 (oggi non c'è) e un helper col socket: è la prossima sessione.

## Fase 1, sessione 1 (30-11-2026, ramo `feat/logiclab-read`) — la lettura end-to-end

Disegno rivisto col maintainer prima di scrivere: **la v1 non usa nessuna API di LLExec**. Gli indirizzi vengono da
`PLC.sym.xml` (`DataRelocation="none"`), e il plugin legge con `process_vm_readv` sul proprio processo: un indirizzo non
mappato dà EFAULT, mai un SIGSEGV dentro LLExec. Per le scritture (fase 2) servono guardie più forti.

- **Plugin** `llexec-plugin/sws_llx.c` (C, circa 400 righe), `scripts/build_llx_plugin.sh` col compilatore
  dell'immagine builder aarch64 (glibc 2.39), guardia `scripts/check_llx_plugin.sh` (quattro simboli, solo libc, glibc
  ≤ 2.39). Thread helper SCHED_OTHER, socket astratto `@sws-llx-0`, uid 1000 e root, **fino a 4 client** (il quinto è
  rifiutato: la prima versione buttava fuori il client precedente, e il client di prova staccava SWS). Messaggi HELLO,
  GET_SYM (l'fd di `PLC.sym.xml`), READ, EVENT (battito a 1 Hz e notifiche di LLExec).
- **Sorgente** `kind: logiclab` (crate `sws-plugin-logiclab`): i punti per nome (`cnt`, `main.swsReal`, `arr[5]`), letti
  ogni 100 ms in una richiesta, `ingest` solo dei valori o delle qualità che cambiano; rilegge i simboli quando cambia la
  generazione. Nell'IDE c'è solo il tipo: la scheda in Protocolli manca.
- **Sul PLX800**, demo `PLX800_Orizzontale`, pagina «LogicLab» con 9 punti di `TestVar`:

| Criterio | Esito |
|---|---|
| Good a 10 Hz | sì: 9 punti il 30-11; **50 punti il 01-12** (50 aggiornamenti di `cnt` in 5 s), più 6 rifiutati (sotto) |
| PLC fermo → Uncertain | sì: STOPPLC arriva, la qualità cambia, i valori restano leggibili |
| Download a freddo | i simboli si rileggono (nuovo `CodeId`), senza passare da Bad |
| Hot restart | i valori ripartono da dove erano, Good |
| LLExec che muore | Bad subito, di nuovo connesso dopo circa 1,5 s (19 crash del programma di prova, e i riavvii del banco) |
| Overtime | **nessuno** in 120 s con SWS che legge: ciclo I/O di 5 ms, durata mediana 33 µs, massima 79 µs; periodo reale 4910-5081 µs. Con 56 punti (01-12): mediana 35 µs, 99 % 75 µs, massima 98 µs; periodo 4902-5127 µs |

- **Il gateway del cloud deve conoscere la sorgente**: il deploy passa dal gateway, che rilegge `project.yaml`; un
  gateway più vecchio la scarta senza dirlo (successo con la dev.16). Fino alla dev con la gamba amd64, la sorgente sul
  PLX800 è stata aggiunta a mano (`project.yaml.prima-logiclab-20261130` la copia di prima).

- **La prova con 50 punti (01-12-2026)** ha usato i simboli che c'erano già: `cnt`, `arr[0..9]`, i 6 `sws*` di
  `main`, e variabili di sistema (`sysTimer`, l'orologio, `sysDigitalInputs/Outputs[0..7]`, `sysUserDataBlock[0..7]`).
  Ha trovato due difetti, corretti nel ramo:
  - un indirizzo illeggibile (EFAULT) faceva saltare tutta la richiesta: gli altri punti restavano fermi, con un avviso
    ogni 100 ms. Ora quel punto va in Bad ed esce dalla lettura fino al download successivo;
  - **i blocchi di sistema fuori dalle aree fisse si spostano a ogni avvio di LLExec** (`DbRelocation="patch"`): 60040,
    60041, 60200, 60311 (`sysAlarm*`, `FS_LastError`, `sysMQTTLastJsonSent`) hanno in `PLC.sym.xml` un indirizzo
    `0xFFFF…` che dopo un riavvio dà EFAULT o, peggio, altri byte. La sorgente non risolve una variabile
    `OnDataBlock` fuori dalla finestra di 4 GiB dell'area DATA, e lo dice con un avviso suo. Leggerle davvero chiede
    `LLGetDataBlockAddress` dal plugin: domanda per la fase 2.

**Resta della fase 1**: la dev con le due gambe e il gateway. La scheda nell'IDE e `llx-ensure.sh` sono fatti.

## Fase 2a — tutti i tipi, le prime misure (01-12-2026, ramo `feat/logiclab-types`)

Programma di prova del maintainer, progetto `sws_test2` (`CodeId` 0xF7BBC171), copia in `tmp/logiclab/tipi/`. Come lo
descrive `PLC.sym.xml`:
- **array a più dimensioni**: da 0, `Dims="3,4"`; con un limite basso diverso, `idxMin0="1" idx0="2" idxMin1=… idx1=…`
  per ogni dimensione (anche `ARRAY[5..9]` ha `idxMin0="5" idx0="9"` e nessun `Dims`). Oggi la sorgente legge un
  `tstOff[6]` come fuori dai limiti (nessun valore sbagliato);
- **strutture**: `Structures/Stru` con `Size` e i campi `Addr="0x0[offset]" Attribs="relative"`; una struttura dentro
  l'altra ha il `Type` della struttura; `swsOuter` = 44 byte (`name` STRING[16] a 4, `inner` a 24, `vals` a 32,
  `color` a 40). Un array di strutture ha `Dims` sulla variabile;
- **enum**: la variabile ha `Type="DINT"` e `Range="swsColor"`; `Enums/Enum` ha `baseType` e i valori;
- **function block**: `FunctionBlocks/FBlock` con `FrameSize`; i campi sono `VarI`/`VarO`/`Var`/`VarExt`, con
  `Addr="0x7[offset]"`. Il `TON` del PLX800 ha `PT` e `ET` **UDINT** (ms), non TIME;
- **date e ore**: TIME, DATE, TIME_OF_DAY, DATE_AND_TIME a 4 byte; LTIME, LDATE, LTIME_OF_DAY, LDATE_AND_TIME a 8.
  WSTRING[20] ha `length="20"`;
- **i byte, letti col plugin dopo l'accensione** (`tmp/logiclab/tipi/dump.txt`), tutti little endian e tutti uguali ai
  valori scritti dal programma:
  - TIME e TIME_OF_DAY in **ms** (u32); LTIME e LTIME_OF_DAY in **ns** (u64);
  - DATE e DATE_AND_TIME in **secondi dal 1970** (u32), LDATE e LDATE_AND_TIME in **ns dal 1970** (u64); il valore
    è l'ora scritta nel programma, senza fuso (DT#…12:34:56 → 12:34:56 UTC);
  - WSTRING in **UTF-16LE**, 2 byte per carattere, finita da 0: WSTRING[20] occupa 42 byte;
  - gli array a più dimensioni **per righe** (l'ultimo indice corre più veloce), anche con i limiti bassi diversi da 0;
  - le strutture con l'allineamento naturale: in `swsOuter` dopo `name` (17 byte, da 4 a 20) ci sono 3 byte di
    riempimento, `inner` sta a 24; i valori di `tstSt` e di `tstASt[1]` sono quelli scritti;
  - il `TON`: `timStart` a 0, `IN` a 4, `PT` a 8 (2000), `Q` a 12, `ET` a 16; le istanze si leggono come una struttura;
  - l'enum è un DINT con il valore (BLUE = 2).

  Tutto si decodifica dal solo `PLC.sym.xml`: tipi, offset e dimensioni ci sono. Restano decisioni di SWS (i nomi delle
  foglie, il tipo SWS di ogni tipo IEC, l'enum come numero o come testo), per la sessione di plan;
- **i blocchi che si spostano**: dopo l'accensione del mattino `FS_LastError` è passato da `0xFFFFBACB0650` a
  `0xFFFF87700650`. Conferma la regola della fase 1.

**La discovery entra nella fase 2a** (il maintainer, 01-12-2026: «sì, la discovery entra nella fase 2a»): nella
scheda della sorgente, «Sfoglia le variabili del PLC» apre l'albero dei simboli (dal plugin, attraverso il pannello;
oppure da un `PLC.sym.xml` caricato dal PC), con ricerca, filtri, valore attuale e caselle; «Collega» crea tag, tipi e
righe tag ↔ simbolo; dopo un download la finestra mostra le variabili nuove e quelle sparite. I dettagli nella sessione
di plan della fase 2a, prima del codice.

**Difetto del plugin**: dopo il download di un progetto **diverso** il thread `sws-llx` non c'era più (la libreria sì)
e LLExec restava in marcia: SWS in Bad fino al riavvio di LLExec. Correzione nel ramo: `SHUTDOWN` non ferma l'helper,
`INIT_L0` lo fa ripartire, un errore di `poll` non lo fa uscire. Il syslog di LLExec non arriva al journal: il plugin
scrive anche `/run/sws-llx/plugin.log`.

**Provata il 01-12-2026** col log del plugin, scaricando `TestVar` e poi `sws_test2`: al cambio di progetto LLExec manda
STOPPLC, ENDLOAD, STOPPINGRT, **SHUTDOWN**, STOPPEDRT (due volte), ENDLOAD, STARTRT, WARM, STARTPLC, e **non chiama più
`INIT_L0`**: per questo il vecchio plugin restava senza helper. Con la correzione il canale resta aperto, SWS rilegge i
simboli a ogni generazione nuova e torna Good in circa 3 s (50 Good, i 6 blocchi che si spostano in Bad).

## Fase 2a — il piano (sessione di plan del 01-12-2026)

**Decisioni del maintainer (01-12-2026)**:
1. **Una struttura diventa un tag strutturato**: «Collega» su `tstSt : swsOuter` crea il tipo SWS `swsOuter` (TypeDef,
   con `swsInner` dentro) e il tag `plc.tstSt` di quel tipo; le foglie sono `plc.tstSt.inner.a`. Lo stesso per i
   function block (un `TON` è una struttura con IN, PT, Q, ET).
2. **Gli indici come in LogicLab**: `plc.tstOff[5]…[9]`, `plc.tstM3[1][1][1]`. Il tipo SWS tiene il limite basso di
   ogni dimensione (campo nuovo accanto a `array`); senza il campo, da 0 come oggi.
3. **Le date con l'ora locale del pannello**: DATE, DATE_AND_TIME, LDATE, LDATE_AND_TIME sono ore di orologio senza
   fuso; diventano `datetime` (ms UTC) leggendole come ora locale del pannello. TIME, LTIME, TIME_OF_DAY, LTIME_OF_DAY
   diventano numeri in ms con l'unità.
4. **Un enum è un numero con le etichette**: il tag vale 2, i nomi (`RED`, `GREEN`, `BLUE`) vengono dal PLC e si
   mostrano come testo dove il valore si legge (campo nuovo del tag e del membro: valore → etichetta).

**Le sessioni** (una per ramo di lavoro, tutte sul ramo `feat/logiclab-types`):
1. **La sorgente legge tutti i tipi.** `sym.rs`: `Structures`, `FunctionBlocks`, `Enums`, `Dims="3,4"`,
   `idxMin`/`idx`; percorsi `a.b[1][2]` risolti in indirizzo, tipo e dimensione. Codec: date in ora locale, L* in ns,
   WSTRING in UTF-16. Un punto su una struttura o un array intero legge il blocco in una richiesta e scrive il valore
   composito del tag. Test con il `PLC.sym.xml` di `sws_test2` e i byte di `tmp/logiclab/tipi/dump.txt`.
2. **Il modello di SWS**: il limite basso degli array e le etichette dei valori, in `sws-core` (validatore, percorsi),
   nell'IDE (scheda Tags e tipi) e dove il valore si mostra (web e LVGL). Campi nuovi e facoltativi: CasaDomotica non
   cambia.
3. **La discovery.** Sul pannello `GET /api/logiclab/symbols` (l'albero dal plugin, con i valori attuali) e il proxy
   dall'IDE; il caricamento di un `PLC.sym.xml` dal PC. Nell'IDE, nella scheda della sorgente, «Sfoglia le variabili
   del PLC»: albero (globali per gruppo, programmi, strutture, array), ricerca, filtri (variabili di sistema nascoste),
   caselle; «Collega» crea tipi, tag e righe tag ↔ simbolo con nomi proposti e modificabili; dopo un download, le
   variabili nuove e quelle sparite.
   **Sessione 1 fatta il 01-12-2026** (`5e1f6277`), provata sul PLX800 con l'archivio locale costruito dal ramo e 24
   punti `plc2a.*` nel progetto del pannello (copia `project.yaml.prima-2a-20261201`): tutti Good e con i valori del
   programma. Date: `DT#2026-12-01-12:34:56` → 12:34:56 ora locale; LTIME e LTOD in ms; WSTRING «Ciao WSTRING»;
   `tstM3[2,1,3]` = 213, `tstOff[7]` = 700, `tstASt[1].name` = «second»; la struttura `tstSt` intera, il `TON` intero
   e l'array `tstM2` 3×4 intero arrivano come tag strutturati di SWS, foglia per foglia.
   **Sessione 2 fatta il 01-12-2026** (`a27f7355`, `abe11935`): `array_start` e `value_labels` nel modello, nell'IDE
   (schede Tags e Tipi) e nei viewer (testi, righe delle tabelle, etichette dei tubi). Confermata dal maintainer sul
   PLX800 nel web: «colore: BLUE», `tstSt.color` = GREEN, `tstOff[5]`…`[9]` = 500…900. Il `datetime` nei widget resta
   UTC (11:34:56): seme [datetime in ora locale](../archive/2026-12-01-datetime-in-ora-locale-nei-widget.md).
4. **Collaudo e chiusura**: sul PLX800 con `sws_test2`, un esempio nel template `plx800-io`, il manuale, una dev.

   **Sessione 3 fatta il 01-12-2026** (`1f6d49aa`, `23406e2a`, `277a137c`, `d7fd763b`), confermata dal maintainer
   nell'IDE 8460 collegato al PLX800. Dal collaudo: i nomi senza `main.` (il programma è il titolo del gruppo) e il
   limite per una variabile collegata intera.
4. Sessione 4 il 01-12-2026: manuale (06, «LogicLab»), pagina «PLC LogicLab» nel template `plx800-io`, dev.19.

**I limiti di una variabile collegata intera, e chi li fissa** (il maintainer, 01-12-2026: «basta sapere che è una cosa
che abbiamo fissato noi in caso ci siano contestazioni»):
- **64 KB** (65 504 byte di dati): li fissa **il nostro protocollo**, non LogicLab né LLExec. `MAX_MSG 65536` in
  `llexec-plugin/sws_llx.c` è la misura di un messaggio fra plugin e SWS, e dei due buffer statici del plugin dentro
  LLExec. La sorgente unisce già molti punti piccoli in più letture; il limite pesa su **una** variabile più grande.
  Si supera senza toccare il plugin facendo dividere alla sorgente una variabile grande in più intervalli (non fatto,
  scelta del maintainer: «per adesso lasciamo così»).
- **4096 foglie**: le fissa **l'IDE** (`MAX_FOGLIE` in `config/sorgenti/logiclab/discovery.ts`), perché ogni foglia è
  un tag che passa dal database dei tag, dal WebSocket e dallo storico. Nato dal collaudo: un `ARRAY[0..100, 0..50,
  0..25] OF INT` intero (133 926 foglie) rendeva l'IDE quasi inutilizzabile. Un array grande si collega per parti.

Le scritture (fase 2) restano dopo la 2a.

## Fase 2 — le scritture (sessione di plan del 01-12-2026, ramo `feat/logiclab-write`)

**Decisioni del maintainer (01-12-2026)**:
1. **Solo DATA e RETAIN**: le variabili del programma (globali, locali, foglie di strutture e array) nelle aree DATA e
   RETAIN. Mai I/O (`%I`/`%Q`), datablock, variabili di sistema o con `Access="1"`, mai le variabili `$$…` del
   compilatore.
2. **Due interruttori, spenti**: `write=1` nei parametri del plugin (`install.sh --writes`, lo decide chi gestisce il
   PLC) **e** `writes: true` nella sorgente. Senza tutti e due, sola lettura come oggi.
3. **Subito, fuori dal ciclo**: l'helper scrive appena arriva la richiesta, con `process_vm_writev` sul proprio
   processo (un indirizzo non mappato dà EFAULT, mai un SIGSEGV in LLExec). Uno scalare alla volta; una struttura intera
   non è atomica fra i campi. L'aggancio al ciclo I/O resta per la fase 4.
4. **Il banco**: uno script scrive di continuo una variabile e controlla delle variabili «testimoni» che non deve
   toccare; il maintainer fa circa 20 download (freddo, caldo, progetto diverso, variabili spostate). Fatto quando:
   zero testimoni cambiate, e zero scritture accettate con una generazione vecchia.

**Le aree, misurate il 01-12-2026**: in `PLC.sym.xml` `$$STKPOINTER$$` è l'inizio di DATA (0x7F7571000000) e
`$$DATASIZE$$` la sua fine usata (0x…218); RETAIN parte dopo `<data size>` della conf (0x100000) e finisce a
`$$RITDATASIZE$$`. Nella conf del PLX800: `data size="0x100000"`, `dataret size="0x1000"`.

**Il disegno**:
- **Plugin**: messaggio WRITE (generazione, elenco di `{addr, len, byte}`) e WRITE_RESULT (esito, generazione, indice
  dell'errore). Rifiuta tutto se `write=1` manca, se la generazione non è quella corrente (un download in mezzo), se un
  intervallo esce dalle aree scrivibili: le legge lui da `PLC.sym.xml` a ogni generazione nuova, con i parametri
  `data=` e `dataret=` che `llx-ensure.sh` copia dalla conf. Log di ogni scrittura rifiutata.
- **Sorgente**: `writes: true`; registra sul `TagWriteBus` i tag dei punti scrivibili (anche le foglie di un tag
  strutturato, col percorso relativo); codifica il valore SWS nei byte del tipo IEC (con i limiti del tipo; una
  stringa troncata alla sua lunghezza, chiusa da 0); manda WRITE con la generazione dei simboli in uso; dopo la
  scrittura rilegge.
- **IDE**: nella scheda della sorgente la casella «Scritture» con l'avviso dei due interruttori; il ruolo minimo per
  scrivere resta quello del tag.

**Il banco, 03-12-2026 sul PLX800** (ora a 192.168.1.98, `plx800-a-p3-l2-a2-0891bc.local`; log in
`tmp/logiclab/banco/`): **21 prove, zero scritture fuori posto.** Due corse di `llx_bench.py`: 642 s e 17 generazioni
(28 247 scritture accettate, 1232 rifiutate), poi 513 s e 24 generazioni (21 193 accettate, 202 rifiutate, PASS).
Le prove: 7 download con F5 (anche col codice cambiato, CodeId nuovo), stop + cold/warm/hot restart, 4 «Rebuild
all» (Ctrl+Alt+F7) con la memoria ridisposta, il cambio di progetto (`TestVar` e ritorno), 4 F5 di seguito. Il caso
peggiore è successo davvero: con `benchW` da DINT a LINT, `benchW` e la testimone `benchA` si sono **scambiate di
posto** (`…41854` ↔ `…41858`), e la testimone è rimasta a 0. Misure nuove:
- **LogicLab alloca in modo incrementale**: un download tiene le variabili dove sono e mette le nuove in coda; l'ordine
  della dichiarazione non conta. Solo «Rebuild all» ridispone la memoria, e **fa sempre un Cold restart** (lo dice
  l'IDE: «ALL retain data areas will be reinitialized»);
- un download con F5 a PLC in marcia manda **solo ENDLOAD** (niente STOPPLC): la generazione cambia lì, e il plugin
  rifiuta le scritture partite prima (ESTALE). A ogni download la fine usata di DATA cresce di 12 byte;
- **LogicLab toglie da `PLC.sym.xml` le variabili che il codice non usa**: per il banco servono letture nel codice
  (`benchR := benchW + benchA + …`);
- durante un download con la memoria ridisposta, finché il PLC non riparte, ai nuovi indirizzi ci sono ancora i byte
  della disposizione vecchia: un falso allarme della prima corsa (`0x0B140B13`, due INT di `arr`), non una scrittura
  (il plugin rifiuta tutto a PLC fermo). Il banco ora controlla le testimoni solo a PLC in marcia.

## Architettura

### Il plugin `LLXPlugin_SwsBridge.so`
C99, cartella `llexec-plugin/` in cima al repo, circa 900 righe. Gli header Axel non si committano: `llx_abi.h`
ridichiara il sottoinsieme minimo con `_Static_assert` (passo di `LLEXEC_FUNDEF` 48 B LP64 / 40 B ILP32).
- Esporta solo `InitializePlugin`, `DestroyPlugin`, `GetFunctionDefs`, `GetDataBlockDefs` (zero blocchi).
  **Restituisce sempre TRUE**: al minimo dubbio resta inerte con un motivo, e LLExec parte comunque.
- Della API usa solo il **membro #0, `LLGetDataBlockAddress`**, e i callback. Il resto (il `codeID` in
  `LLGetRuntimeData`, indice 37) solo dietro una lista di build-id di LLExec validati in laboratorio.
- `LLFUNCT_INIT_L0`: avvia un **thread helper SCHED_OTHER** (nice 10, segnali bloccati) e risolve i datablock elencati
  nei parametri (base, passo, estensione, tutto dentro mapping `rw` di `/proc/self/maps`; mai 65007/65008/65013 né
  codice).
- `LLFUNCT_RTNOTIFY`: a STARTRT, STOPPLC, PLC_ENDLOAD, WARM/HOTRESTART, STOPPING/STOPPEDRT incrementa la generazione e
  aspetta che l'helper esca dalla sezione d'accesso (al massimo 50 ms, altrimenti scritture bloccate fino al riavvio).
- **v1, senza agganci al ciclo I/O**: l'helper copia a parole allineate (nessuno strappo sul singolo scalare; nessuna
  coerenza fra variabili diverse, come la watch di LogicLab) e scrive con store atomici; stringhe con la sequenza
  vecchio → "" → nuovo; bit con fetch_or/fetch_and.
- **v2 (fase 4), il (B) completo**: copia in `LLFUNCT_POST_IO` in un doppio buffer privato e scritture applicate in
  `LLFUNCT_IO`, dopo le misure della v1.
- Guardie: contatore di avvii in `/run/sws-llx/` (2 avvii sporchi in 10 minuti → inerte); preflight `dlopen` in un
  processo a parte prima di LLExec.

### Il canale
- `AF_UNIX SOCK_SEQPACKET` astratto `\0sws-llx-0`: il container ha già `Network=host`, quindi nessun `Volume=`.
  Credenziali del peer controllate nei due sensi.
- Messaggi: HELLO/WELCOME (stato, generazione, datablock con basi); GET_SYM (il plugin passa **l'fd** di
  `PLC.sym.xml`: niente mount, niente percorsi diversi sul TY570); SUBSCRIBE (intervalli **relativi**
  `(db_type, db_id, offset, len)`, mai indirizzi assoluti); READ/DATA; WRITE/WRITE_RESULT (con generazione, `CodeId` e
  scadenza); EVENT (battito a 1 Hz e ciclo di vita).
- **Scritture**: doppio interruttore — `write=1` nei parametri del plugin nella conf LLExec (lo decide chi gestisce il
  PLC) **e** `writes: true` nella sorgente; whitelist dei datablock (DATA, RETAIN, memo RW della conf; mai I/Q, il
  100, i 6xxxx); senza un'identità del codice verificabile, niente scritture.

### La sorgente SWS: crate `sws-plugin-logiclab`
Circa 1600 righe: `transport.rs` (socket, SCM_RIGHTS, `AsyncFd`), `sym.rs` (roxmltree in `spawn_blocking`; rifiuta
big-endian, `is64bit` diverso, `DataRelocation` ≠ none), `layout.rs` (variabile → intervallo, strutture e array,
scrivibilità da `Access`), `codec.rs` (IEC → tipi SWS; TIME e DATE_AND_TIME da misurare in fase 0), `source.rs`
(macchina a stati, poll 100 ms, 200 sul TY570, in `ingest` solo i valori cambiati). Qualità: Good; Uncertain (PLC
fermo, breakpoint, ri-sottoscrizione); Bad (socket chiuso, battito oltre 3 s, basi o `CodeId` diversi, simbolo
sparito).

### La mappatura automatica
Endpoint sul pannello `GET /api/logiclab/symbols` e il proxy `/api/remote/…`; nell'IDE una finestra che crea TypeDef
→ TagDef → mappature come il catalogo Modbus. Le mappature salvano il **nome** del simbolo (globali per nome, locali
`MAIN.x`, foglie `.membro` e `[i]`), risolto a ogni cambio del sym: un download con gli stessi nomi non chiede un nuovo
deploy di SWS.

### Installazione del plugin
Root e finestra di manutenzione (il PLC si ferma qualche secondo): `.so` in `/data/logiclab/lib`; drop-in
`logiclab.service.d/50-sws-llx.conf` con `ExecStartPre=llx-ensure.sh`, che inserisce o toglie **una** riga
`<plugin>` fra marcatori nel file di conf risolto, con la copia dell'originale; rollback di una riga. Se `configs/` non
è scrivibile, un file vero al posto del symlink (`setup-logiclab.sh` non lo ricrea).

### Build
armhf con la Linaro 6.5 di Axel (glibc 2.23, flag di `setenvRV1106.sh`); aarch64 con una toolchain a glibc vecchia
(Linaro 6.5 aarch64 o `zig cc … gnu.2.17`) finché non arriva l'SDK arm64. Guardia nuova `scripts/check_llx_plugin.sh`
(GLIBC ≤ 2.23, `DT_NEEDED` ⊆ libc/libpthread, quattro simboli esportati).

## Fase 3 — la flotta, prima sessione (09-12-2026, ramo `feat/plx800-logiclab-fleet`)

**La regola dei prodotti** (il maintainer, 09-12-2026): «LogicLab è previsto solo nei prodotti TC e PLX e solo dove il
nome prevede il "-L1", "-L2" o "-L3" nel codice». Il PLX800 di prova è `plx800-a-p3-l2-a2` (L2). Il WP630 e il TC620
di casa (`tc620-a-p3-c6`) non hanno LogicLab.

**Fatto** (`b9b9f8ed`):
- `scripts/build_llx_plugin.sh` costruisce anche il pacchetto `dist/llexec-plugin/sws-llx-<versione>-arm64.tar.gz`
  (plugin, `install.sh`, `llx-ensure.sh`, `tools/`, `README.txt`);
- `install.sh --status`: servizio, configurazione, plugin, drop-in, riga nella configurazione, scritture, disabilitato,
  caricato in LLExec. `install.sh` rifiuta un dispositivo senza `/data/logiclab` (il TY570 tiene LLExec in
  `/data/plcsys`) o non `aarch64`;
- `llx_overtime.py [secondi] [ogni]`: una riga di riepilogo a intervalli, per una misura lunga.

**Provato**:
- sul PLX800 (PixsysOS 2.2.0, LLExec 3.2.46): `--status` dice il plugin caricato, con le scritture;
- sul **WP630** (PixsysOS 2.2.0, `board_name=qmb210_rk3399`), dove LogicLab non è previsto: in `configs/RK3399/` ci
  sono solo `PLX800` e `TCxxx`, quindi `setup-logiclab.sh` non trova la configurazione, e `/mnt/protected/logiclab`
  non c'è (niente licenza). Col sì del maintainer, la cartella `/data/logiclab` del PLX800 copiata senza
  `LLExec.key` (l'originale in `/data/logiclab.orig-20261209`), il pacchetto installato in sola lettura, LogicLab
  avviato a mano (`systemctl start`, non abilitato). **L'installatore e `llx-ensure` funzionano**: la riga entra, i
  parametri di scrittura arrivati dal PLX800 escono da soli, LLExec carica il plugin.
- **Ma senza licenza il PLC non gira**: il log di LLExec dice «License key is invalid or missing» e, a ogni avvio,
  «INVALID LICENSE KEY: system not started». L'IDE vede «Started PLC, result 1», ma i task del sistema
  (`LLSystemTask`, `LLBackgroundTas`, `LLScheduledTask`, `IOTimerHandler`) non nascono, LLExec non chiama
  l'`INIT_L0` del plugin, e il socket `@sws-llx-0` non c'è. Il demo mode di 2 ore che il maintainer ricordava non
  compare nel log, né dopo un riavvio del WP630 né con LLExec avviato a mano.
- **Perché il demo mode non parte (disassemblato di LLExec 3.2.46, 09-12-2026).** Il codice del demo mode c'è
  («DEMO mode activated», un conto alla rovescia, «DEMO mode has expired»), ma la funzione che controlla `LLExec.key`
  restituisce solo 1 (chiave valida) o 0 (chiave assente o non valida). Il ramo del demo mode chiede 3, e il 3 arriva
  solo dal controllo di altre chiavi (`Motion.key`), che copiano lo stato già deciso. Con questa versione, senza una
  chiave valida per l'HardwareID (calcolato da `ethernet0`) il PLC non parte mai. HardwareID del WP630:
  `b4183b15e66e87b6c8`. Sul WP630 si ferma qui: installazione, `llx-ensure`, caricamento del plugin e `--status`
  verificati; lettura, scrittura e overtime a PLC in esecuzione verificati sul PLX800.

**La prova di 24 ore**: il maintainer, 09-12-2026, «24h ora sono un target troppo lungo, a cosa serve esattamente
questa prova?». Serve a vedere quello che 30 minuti non vedono: memoria o descrittori di LLExec che crescono, overtime
rari. Al suo posto, col sì del maintainer, 2 ore con `llx_overtime.py 7200 600`, e memoria e descrittori di LLExec
letti all'inizio e alla fine.

**La misura di 2 ore sul PLX800 (09-12-2026, 11:31–13:31)**, programma di prova in esecuzione, plugin con le scritture
attive, ciclo I/O di 5000 µs:
- 71 540 campioni in 7200 s; durata del ciclo in mediana 34 µs, al 99 % 64 µs, al massimo 98 µs;
- periodo reale in mediana 5000 µs, fra 4882 e 5116 µs;
- **nessun overtime** (soglia 4500 µs), in nessuno dei 12 intervalli di 10 minuti;
- LLExec (pid 1022) all'inizio e alla fine: VmRSS 79 432 kB (VmHWM uguale), 32 thread, 20 descrittori. **Niente
  cresce.**

Il log completo è in `tmp/test-changes/2026-12-09/plx800-misura-2h.txt` (non versionato).

**La prova sul WP630 non serve** (il maintainer, 09-12-2026): «quando avrò un prodotto reale da testare te lo
segnalerò». Il WP630 resta com'è (cartella del PLX800 senza chiave, plugin installato, originale in
`/data/logiclab.orig-20261209`): se arriva la chiave, il maintainer la installa. **La fase 3 sul PLX800 è chiusa.** Il
TY570 (armhf, `/data/plcsys`) e un TC con LogicLab vanno nel seme
[LogicLab sulla flotta](semi/2026-12-09-logiclab-flotta-ty570-tc.md), con la fase 4.

## Fasi
0. **Prova sul PLX800** (2 sessioni; artefatti in `sws/tmp/logiclab/`; ogni passo col via del maintainer e la conf
   originale salvata). Inventario (maps fra due riavvii, thread, build-id, formato `<plugin>` e passo di
   `LLEXEC_FUNDEF` da un plugin Pixsys, scrivibilità di `configs/` e `/etc`); lettura da root via `/proc/PID/mem` per
   confermare indirizzi, `DataBlockIndex × DataSize`, layout di STRING, array e TIME, e dove sta il `CodeId`; banco dei
   guasti con un plugin vuoto (`.so` mancante, simbolo irrisolto, FALSE, SIGSEGV in INIT_L0 e nell'helper); plugin
   sonda che registra INIT_Lx e ogni RTNOTIFY (thread, politica) attraverso stop/start, download a caldo e a freddo,
   modifica online, riavvio, spegnimento; prototipo dell'helper letto dal container rootless per 30 minuti senza
   overtime. **Esiti che decidono**: un guasto iniettato che lascia il PLC fermo senza rimedio automatico → ci si ferma
   e si chiede a Pixsys; basi che si spostano col ciclo di vita → si ri-risolve a ogni STARTPLC; STOPPLC che non arriva
   prima del reset, o nessuna identità del codice → la v1 resta in sola lettura.
1. **Lettura end-to-end** (3–4 sessioni): plugin con HELLO/GET_SYM/SUBSCRIBE/READ/EVENT, sorgente SWS con i tag scritti
   a mano. Fatto quando 50 globali sono Good a 10 Hz, Bad entro 1 s se LLExec muore, Uncertain a PLC fermo, di nuovo
   Good 1–2 s dopo un download, e zero overtime.
2. **Scritture e importazione nell'IDE** (3–4 sessioni): WRITE con le guardie, `TagWriteBus`, foglie di strutture e
   array; endpoint e finestra; banco di 1000 download con scritture continue e **zero scritture fuori posto**.
3. **Flotta** (2–3 sessioni): TY570 armhf (`/data/plcsys`, `runLLExec.sh`, single core), WP630/TC620, installatore,
   24 h di prova; l'esempio nel template `plx800-io`.
4. **Il (B) completo**, agganciato al ciclo, quando le misure della v1 lo giustificano.

## Domande per Axel / Pixsys (da mandare all'avvio della fase 0)
- L'SDK 3.2.x arm32/arm64, e se `LLEXEC_API` cresce solo in coda (il manuale del 2025 fa pensare a inserimenti in mezzo).
- Licenza e supporto per un plugin di terzi (`TRG_USER_PLUGINS`); una procedura d'installazione concordata; se gli
  aggiornamenti riscrivono `configs/` o `/etc`.
- Se `LLGetDataBlockAddress` risolve 65009, 65010 e 60000 da un thread del plugin, anche durante un download.
- Se le aree vengono mai riallocate (`bDynAreaAlloc`, attributo `addr` della conf).
- Dove leggere il `codeID`, e se cambia a una modifica online.
- Se STOPPLC arriva prima di `ResetPlcIEC`, e da quale thread.
- Se il servizio di ritenzione salva le scritture fatte da un plugin.
- Sul TY570: la versione di LLExec, i percorsi sotto `/data/plcsys`, come parte `runLLExec.sh`.
- (30-11-2026, dal banco) Un plugin che non carica (`.so` mancante, simbolo non risolto, `InitializePlugin` FALSE) fa
  uscire LLExec con stato 14, e `Restart=on-abort` non lo riavvia: il PLC resta fermo. LLExec può saltare il plugin? Un
  drop-in nostro può cambiare `Restart=` e i limiti di riavvio di `logiclab.service`?
- ~~(30-11-2026) LLExec in SIGSEGV dopo un download a caldo~~: ritirata, era il programma di prova che scriveva fuori
  da un array (sezione «il primo download»). Resta una domanda più piccola: LLExec non controlla gli indici degli array?
- (30-11-2026) Dopo Stop, Hot, Warm e Cold restart LogicLab resta bloccato alcuni secondi: sembra un timeout troppo
  breve. Si può allungare, lato LogicLab o lato LLExec?
- (09-12-2026) Su LLExec 3.2.46 il demo mode senza chiave esiste ancora, e come si attiva? Senza `LLExec.key` il log dice
  «INVALID LICENSE KEY: system not started» e il PLC non esegue il codice. Dal disassemblato il ramo del demo mode non
  si raggiunge per `LLExec.key` (sezione «Fase 3»): è una scelta della build Pixsys? Per le prove su un pannello senza
  LogicLab (WP630, HardwareID `b4183b15e66e87b6c8`) serve una chiave di sviluppo, o un LLExec col demo mode?
  **Risposta (11-12-2026)**: Axel ha consegnato **LLExec 3.2.49** col demo mode. Sul WP630, senza chiave, il PLC
  parte: nascono i task del sistema e il plugin SWS apre `@sws-llx-0` (vedi `docs/TEST_SETUPS.md`, riga «LogicLab»).
  La durata del demo mode e cosa succede alla scadenza sono ancora da misurare.
- (09-12-2026) Il WP630 (`qmb210_rk3399`) non ha una configurazione in `configs/RK3399/`: è voluto (LogicLab solo sui
  TC e PLX con -L1/-L2/-L3)?

