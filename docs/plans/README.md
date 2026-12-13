# I piani vivi — indice e stato

> Qui stanno i piani **ancora in gioco**: non finiti, o finiti a metà, o che sono vincoli
> riusabili invece che lavoro da fare. Quelli conclusi o superati sono stati spostati in
> [`docs/archive/`](../archive/README.md) l'11-09-2026, che ne tiene l'indice e l'evidenza.
>
> Un piano finito non si cancella: resta come **referto** — dice perché le cose sono fatte come
> sono fatte. C'è un precedente di cancellazione (`CHANGELOG` §2026.7.0: piani di lavoro già
> implementato, «recuperabili da git history»): vale solo per i piani mai iniziati e ormai falsi.
>
> **Nota sui percorsi**: fino all'11-09-2026 la regola era «i file di questa cartella non si
> spostano», perché citati da altri documenti e dal codice. Lo spostamento in archivio ha
> riscritto tutti e 33 i riferimenti; un `git log --follow` continua a seguirli.
> Il 10-11-2026 i 22 semi sono passati in [`semi/`](semi/README.md): 40 file con i rimandi riscritti, più sette
> link dell'archivio che erano già rotti.
> Il 16-11-2026 sono passati in archivio dodici piani finiti, dopo una ricognizione col maintainer. Lo stesso giorno, prima della rc.20, sono passati in archivio anche lo stile
> sobrio, l'assistente secondo giro e le chiavi IA dell'account.

## ▶ La serie coordinata del 04-11-2026 — l'ordine delle sessioni

La serie di sessioni decisa il 04-11-2026 («concludere il lavoro senza aprire altri plan») è finita, tranne il
manuale: restano **M3–M5** del [manuale pubblico](2026-11-03-manuale-pubblico.md) (le letture nella console, il link
prima del login e il menu Aiuto, i testi e le schermate). Le schermate di M5 si fanno
nello [stile sobrio](../archive/2026-11-14-stile-sobrio.md), finito il 16-11-2026. Le regole R6–R8 dei template, nate nella serie, stanno in
[`examples/templates/README.md`](../../examples/templates/README.md). La tabella della serie, con le anomalie della
2.25.0 e le decisioni di T1, è nella storia git di questo file (fino al 16-11-2026).

## I piani vivi, uno per file

Qui stanno solo i **piani**: lavoro definito, pronto o in corso. Le domande ancora da decidere — i **semi** — dal
10-11-2026 stanno in [`semi/`](semi/README.md), con il loro indice: richiesta del maintainer, «così da avere anche io il
colpo d'occhio su cosa sia poco più di una idea e cosa è attività in corso». Quando un seme diventa un piano, il file
passa da `semi/` a questa cartella (con `git mv` e i rimandi riscritti) e la riga passa a questa tabella.

Quattro stati, nella colonna «Cosa resta»: **pronto** (decisa o quasi, resta da costruire/misurare), **in corso** (c'è un
ramo o una serie di sessioni), **verifica** (il codice c'è già, manca la conferma a schermo), **parcheggiato** (resta
piano, ma si riprende dopo: dal 20-11-2026 CRA e manuale, perché «prima di questi è il caso di completare le funzioni»).

<!-- RIGHE-NUOVI-PIANI -->
| Piano | Origine | Cosa resta |
|---|---|---|
| [2026-12-13-lavoro-in-due-sessioni.md](2026-12-13-lavoro-in-due-sessioni.md) | il maintainer, 13-12-2026: «Ho a disposizione un'altra sessione Claude che lavora già su questo codice […] affida a lei la parte di codice restante per la prossima build mentre qua facciamo i test e organizziamo i plan» | **in corso** — la sessione A (`ufficio`) fa collaudi, piani, build e cloud; la sessione B (un'altra macchina) fa T5, il «⬇ CSV» del trend, `energy_view` su LVGL e il codice del portale di sviluppo. Ogni sessione squasha e pusha `main` col protocollo del piano; solo A costruisce le dev |
| [2026-12-12-revisione-gauge.md](2026-12-12-revisione-gauge.md) | il maintainer, 12-12-2026: «apriamo un plan per migliorare l'oggetto gauge che ora è molto primitivo. Tra l'altro vorrei avere più stili grafici da selezionare», poi «più controllo da ide dei parametri disegno»; nato da `/revisione-oggetto gauge` | **in corso** — le cinque fasi fatte il 13-12-2026 (base comune TS + Rust con fixture, i parametri di disegno col pannello per parti, gli stili arco, anello, strumento e ISA); manca il collaudo su una dev (voci GA1…GA5 in `docs/COLLAUDI_IN_SOSPESO.md`), poi si archivia. T5 del piano trend e barre viene dopo |
| [2026-12-12-pannello-lento-sui-grafici.md](2026-12-12-pannello-lento-sui-grafici.md) | il maintainer, 12-12-2026: «Ieri sera il tc620 era particolarmente lento, in particolare sui grafici» (il popup del trend di 24 ore della pagina Energy) | **verifica** — C1 e C2 nella dev.47 e collaudati il 12-12-2026 sul TC620 (L1-L5 passate; il processo GPU dal 100 % al 2,4 % col popup fermo); L5a corretto nella dev.48. Restano due prove: L5a sulla dev.48 e la memoria del processo GPU dopo qualche giorno (L6). Il «⬇ CSV» che copre l'asse va alla sessione B ([lavoro in due sessioni](2026-12-13-lavoro-in-due-sessioni.md)) |
| [2026-12-11-console-aziende-numeri-schede-cestino.md](2026-12-11-console-aziende-numeri-schede-cestino.md) | richiesta del maintainer, 11-12-2026, dalla pagina «Companies» del cloud | **in corso** — le quattro fasi in `main` dall'11-12-2026 (squash `1d3d7b9f`, dev.45 sul gateway): A (numeri nella tabella), B (scheda in tre parti, Save in testata, schermo stretto), C (azienda nel cestino 30 giorni, spostamento dei progetti) e D (utente nel cestino). Resta il collaudo su `sws.soligo.net` |
| [2026-12-10-grafici-trend-e-barre.md](2026-12-10-grafici-trend-e-barre.md) | il maintainer, 10-12-2026, sulla pagina Energy di CasaDomotica: «aprimao un piano per migliorare il grafico a barre […] Poi, difetti e migliorie che servono nel grafico trend» | **in corso** — 12 fasi: T1-T4, B1-B6 e G1 in `main`, tutte nella dev.49 (13-12-2026); il collaudo di T1-T4, B1-B6 e G1 è aperto. Resta **T5** (marker e misure su LVGL), affidata alla sessione B ([lavoro in due sessioni](2026-12-13-lavoro-in-due-sessioni.md)); dopo T5 e il suo collaudo il piano si archivia |
| [2026-12-09-banco-cicli-alimentazione-plx800.md](2026-12-09-banco-cicli-alimentazione-plx800.md) | il maintainer, 09-12-2026: il programma Python `PowerSupplyCycleTool` diventa un progetto SWS su un PLX800, con l'uscita 0 su un teleruttore | **in corso** — fasi 1 e 2 fatte il 09-12, in `main` dal 10-12 (dev.41 e dopo); prima versione del progetto `PowerCycleBench` l'11-12 in `docs/progetti/power-cycle-bench/`, provata sul PC con dispositivi finti; restano import nel cloud, deploy sul PLX800, collaudo col teleruttore e simboli |
| [2026-11-01-gestione-energia.md](2026-11-01-gestione-energia.md) | il seme del 01-11-2026 (domotica di CasaDomotica), portato in piano il 05-12-2026: «un componente globale […] visibilità sui consumi di casa divisi per utilizzatori» | **in corso** — fase 1 fatta il 05-12-2026 (ramo `feat/energy-engine`: motore, `energy.db`, tag, API, scheda Energia); fase 2 fatta il 06-12-2026 (ramo `feat/energy-view`: l'oggetto `energy_view` web, `summary`, i gemelli, `v_p11`); restano il collaudo delle due fasi e la fase 3 (LVGL e il resto, dev separate) |
| [2026-12-07-clearhmi.md](2026-12-07-clearhmi.md) | il maintainer, 07-12-2026: SWS resta il motore, ClearHMI e hmify sono i marchi commerciali | **da fare** — dopo la dev.35, il backup esterno e l'apertura della registrazione |
| [2026-12-06-aspetto-grafico-unificato.md](2026-12-06-aspetto-grafico-unificato.md) | il maintainer, 06-12-2026: «unificare i semi sull'aspetto in un piano, e rifare la pagina dei progetti, la pagina iniziale e i menù amministrativi» | **in corso** — fasi 0-2 fatte, 3 in parte; fasi 2b (i token del canvas) e 2c (testata, Configurazione, operatore sul telefono, pagina iniziale) in `main` il 10-12-2026, collaudate; restano lo stile degli oggetti, i simboli e i report (4-6) |
| [2026-12-05-valori-live-dei-dispositivi.md](2026-12-05-valori-live-dei-dispositivi.md) | il maintainer, 05-12-2026, su CasaDomotica (MCM260X-5AD su Modbus RTU): «vorrei vedere subito live i dati delle variabili lette»; sessione di plan lo stesso giorno | **verifica** — fasi 0-4 in `main` (la fase 4, il tag dalla scheda del dispositivo, dal 09-12-2026); resta il collaudo della fase 4 (prove 6-9 del README del validatore), poi l'archivio; gli altri protocolli nel seme |
| [2026-11-23-template-plx800-systeminfo.md](2026-11-23-template-plx800-systeminfo.md) | il maintainer, 23-11-2026, al collaudo del PLX800: «riprendi la scheda Systeminfo che ho su casadomotica […] graficando i dati di temperatura e tensione» e «come schermo, sul PLX, configuralo a 1920x1080» | **da collaudare** — 09-12-2026: tutta la demo nel template `plx800-io` (1920×1080, 9 pagine, eccezioni `R1_NATIVA` e `R3_PERMESSI`); resta la prova sul PLX800 col monitor Full HD |
| [2026-11-23-logiclab-memoria-diretta.md](2026-11-23-logiclab-memoria-diretta.md) | richiesta arrivata a Pixsys, 23-11-2026: le variabili di LogicLab senza protocolli, mappate da `PLC.sym.xml`; sessione di plan lo stesso giorno | **in corso** — fasi 0-2 fatte (lettura, tipi, discovery, scritture); fase 3 iniziata il 09-12-2026: pacchetto e installatore per arm64, provati sul PLX800 e sul WP630; resta la lettura sul WP630 (manca il demo mode o una licenza) e la misura lunga sul PLX800; TY570, TC e fase 4 nel [seme](semi/2026-12-09-logiclab-flotta-ty570-tc.md) |
| [2026-11-22-dev-rc-release-e-portale-di-sviluppo.md](2026-11-22-dev-rc-release-e-portale-di-sviluppo.md) | il seme «build veloce e due portali» (05-11-2026), portato in piano il 22-11-2026: «mi interessa in particolare per la fase in cui faccio delle rc», poi «le rc dovrebbero essere finalizzate alla release, quindi solo bugfix» | **in corso** — parti 0, 1 e 2 fatte il 22-11 (`release/2.26`, `main` a 2.27.0-dev; la versione in `VERSION`, letta da fuori del binario; `build_dev.sh` e `build_rc.sh`: una dev che non tocca il Rust in 1 min); resta la parte 3, il portale. Il piano diceva: la versione letta da fuori del binario, `build_dev.sh` (profilo leggero) e `build_rc.sh` (tre gambe in parallelo), il portale `dev.sws.soligo.net` |
| [2026-11-17-cra-sessioni-e-decisioni.md](2026-11-17-cra-sessioni-e-decisioni.md) | richiesta del maintainer, 17-11-2026: la parte CRA una sessione alla volta, con le decisioni prese in autonomia da validare alla fine | **parcheggiato** (20-11-2026, il maintainer: «prima di questi è il caso di completare le funzioni») — sessioni 1-3 (testi veri, isolamento nel cloud e sandbox, accesso al pannello di controllo) rilasciate nella rc.21 il 18-11; restano reset di fabbrica (C5), firma SBOM e scansione (C7), avvisi, fascicolo (C8) |
| [2026-11-03-manuale-pubblico.md](2026-11-03-manuale-pubblico.md) | richiesta del maintainer, 03-11-2026 | **parcheggiato** (20-11-2026, il maintainer: «prima di questi è il caso di completare le funzioni») — M1–M2 nella rc.16: il sito su `sws.soligo.net/manuale/`, crawler IA respinti. Restano M3 (le letture nella console), M4 (il link prima del login e il menu Aiuto), M5 (testi e schermate, per ultimi) |
| [2026-10-15-piano-prima-fascia-e-cra.md](2026-10-15-piano-prima-fascia-e-cra.md) | richiesta del maintainer, 15-10-2026: prima fascia SCADA e punti CRA scoperti, in parallelo | **parcheggiato** — le funzioni sono tutte fatte: P2, P3 e P4 il 25-26-10-2026, P6 (2FA e LDAP) il 22-11-2026 col [suo piano](../archive/2026-11-21-p6-2fa-e-ldap.md); P5 e C6 il 18-10, C4 parziale. Resta la sola parte CRA (C5, C7, C8), che si fa nelle [sessioni CRA](2026-11-17-cra-sessioni-e-decisioni.md), parcheggiate dal 20-11-2026. Resta qui perché è citato da 20 file, anche dal codice |
