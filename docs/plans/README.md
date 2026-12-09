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
| [2026-12-09-descrizione-template-tradotta.md](2026-12-09-descrizione-template-tradotta.md) | il maintainer nel cloud, 09-12-2026, con l'IDE in inglese (nato come seme lo stesso giorno) | **in corso** — `label` e `description` dei template come mappa `{en, it}`, `GET /api/templates?lang=`, i 18 template tradotti, la guardia in `check_templates.sh` |
| [2026-12-09-banco-cicli-alimentazione-plx800.md](2026-12-09-banco-cicli-alimentazione-plx800.md) | il maintainer, 09-12-2026: il programma Python `PowerSupplyCycleTool` diventa un progetto SWS su un PLX800, con l'uscita 0 su un teleruttore | **in corso** — fasi 1 e 2 fatte il 09-12 sui rami `feat/bench-http-probe` e `feat/bench-ssh-exec`, da collaudare (sorgenti `http_probe` e `ssh_exec`, `tags.quality` e `tags.timestamp_ms`, `host_tag` sul Modbus TCP); poi il progetto `PowerCycleBench`, i simboli con l'assistente IA e il collaudo |
| [2026-12-07-dev36-registrazione-e-console.md](2026-12-07-dev36-registrazione-e-console.md) | il maintainer, 07-12-2026: «facciamo anche i punti aperti prima della build» | **in corso** — approvazione, limite pannelli, rifiuto, promemoria, logo, menù e console; poi la dev.36 |
| [2026-11-10-backup-su-un-secondo-server.md](2026-11-10-backup-su-un-secondo-server.md) | il seme del 10-11-2026, deciso il 07-12-2026: copia a casa su Proxmox e NAS | **pronto** — il maintainer dà il prompt all'assistente di casa; qui si installa la chiave pubblica sul VPS |
| [2026-12-06-cra-vulnerabilita-2.28.0-dev.31.md](2026-12-06-cra-vulnerabilita-2.28.0-dev.31.md) | la prima scansione della skill `cra-vulnerabilita`, 06-12-2026, sul tag `2.28.0-dev.31` | **da decidere** — nessuna falla sfruttata e nessuna che ci tocchi con certezza; tre da capire e correggere: la verifica TLS di MQTT con una CA ancora su `rustls-webpki` 0.102 (V1), l'immagine base Ubuntu da rinfrescare (V2), il motivo vecchio dell'eccezione `rsa` (V3); poi dipendenze JS e debito Rust (V4-V6) |
| [2026-11-01-gestione-energia.md](2026-11-01-gestione-energia.md) | il seme del 01-11-2026 (domotica di CasaDomotica), portato in piano il 05-12-2026: «un componente globale […] visibilità sui consumi di casa divisi per utilizzatori» | **in corso** — fase 1 fatta il 05-12-2026 (ramo `feat/energy-engine`: motore, `energy.db`, tag, API, scheda Energia); fase 2 fatta il 06-12-2026 (ramo `feat/energy-view`: l'oggetto `energy_view` web, `summary`, i gemelli, `v_p11`); restano il collaudo delle due fasi e la fase 3 (LVGL e il resto, dev separate) |
| [2026-12-07-clearhmi.md](2026-12-07-clearhmi.md) | il maintainer, 07-12-2026: SWS resta il motore, ClearHMI e hmify sono i marchi commerciali | **da fare** — dopo la dev.35, il backup esterno e l'apertura della registrazione |
| [2026-12-06-aspetto-grafico-unificato.md](2026-12-06-aspetto-grafico-unificato.md) | il maintainer, 06-12-2026: «unificare i semi sull'aspetto in un piano, e rifare la pagina dei progetti, la pagina iniziale e i menù amministrativi» | **in corso** — fase 0 (pacchetto per Claude Design) fatta; fase 2 avviata con un primo intervento sulla pagina dei progetti; poi la pagina iniziale e i menù (1, 3) e lo stile degli oggetti, i simboli e i report (4-6) |
| [2026-12-06-build-una-gamba-alla-volta.md](2026-12-06-build-una-gamba-alla-volta.md) | il seme del 30-11-2026 (la dev.13 blocca `ufficio`) e l'OOM del 06-12-2026 (la build della dev.31 in parallelo ferma VS Code); decisione del maintainer lo stesso giorno | **da provare** — fatto il 06-12-2026 (ramo `fix/build-ram`, annidato su `feat/energy-view`): le gambe una alla volta di default (`--parallelo` per insieme), un limite di memoria di 10 GB per ogni container di build; si prova alla prossima dev |
| [2026-12-05-valori-live-dei-dispositivi.md](2026-12-05-valori-live-dei-dispositivi.md) | il maintainer, 05-12-2026, su CasaDomotica (MCM260X-5AD su Modbus RTU): «vorrei vedere subito live i dati delle variabili lette»; sessione di plan lo stesso giorno | **in corso** — fasi 0-2 di fila, rami annidati su `feat/header-assistant`; fasi 3 (catalogo in bozza) e 4 (proprietà del tag in anteprima) dopo un piano breve; poi gli altri protocolli |
| [2026-11-23-template-plx800-systeminfo.md](2026-11-23-template-plx800-systeminfo.md) | il maintainer, 23-11-2026, al collaudo del PLX800: «riprendi la scheda Systeminfo che ho su casadomotica […] graficando i dati di temperatura e tensione» e «come schermo, sul PLX, configuralo a 1920x1080» | **da collaudare** — 09-12-2026: tutta la demo nel template `plx800-io` (1920×1080, 9 pagine, eccezioni `R1_NATIVA` e `R3_PERMESSI`); resta la prova sul PLX800 col monitor Full HD |
| [2026-11-23-logiclab-memoria-diretta.md](2026-11-23-logiclab-memoria-diretta.md) | richiesta arrivata a Pixsys, 23-11-2026: le variabili di LogicLab senza protocolli, mappate da `PLC.sym.xml`; sessione di plan lo stesso giorno | **in corso** — fasi 0-2 fatte (lettura, tipi, discovery, scritture); fase 3 iniziata il 09-12-2026: pacchetto e installatore per arm64, provati sul PLX800 e sul WP630; resta la lettura sul WP630 (manca il demo mode o una licenza) e la misura lunga sul PLX800; TY570, TC e fase 4 nel [seme](semi/2026-12-09-logiclab-flotta-ty570-tc.md) |
| [2026-11-22-dev-rc-release-e-portale-di-sviluppo.md](2026-11-22-dev-rc-release-e-portale-di-sviluppo.md) | il seme «build veloce e due portali» (05-11-2026), portato in piano il 22-11-2026: «mi interessa in particolare per la fase in cui faccio delle rc», poi «le rc dovrebbero essere finalizzate alla release, quindi solo bugfix» | **in corso** — parti 0, 1 e 2 fatte il 22-11 (`release/2.26`, `main` a 2.27.0-dev; la versione in `VERSION`, letta da fuori del binario; `build_dev.sh` e `build_rc.sh`: una dev che non tocca il Rust in 1 min); resta la parte 3, il portale. Il piano diceva: la versione letta da fuori del binario, `build_dev.sh` (profilo leggero) e `build_rc.sh` (tre gambe in parallelo), il portale `dev.sws.soligo.net` |
| [2026-11-17-cra-sessioni-e-decisioni.md](2026-11-17-cra-sessioni-e-decisioni.md) | richiesta del maintainer, 17-11-2026: la parte CRA una sessione alla volta, con le decisioni prese in autonomia da validare alla fine | **parcheggiato** (20-11-2026, il maintainer: «prima di questi è il caso di completare le funzioni») — sessioni 1-3 (testi veri, isolamento nel cloud e sandbox, accesso al pannello di controllo) rilasciate nella rc.21 il 18-11; restano reset di fabbrica (C5), firma SBOM e scansione (C7), avvisi, fascicolo (C8) |
| [2026-11-03-manuale-pubblico.md](2026-11-03-manuale-pubblico.md) | richiesta del maintainer, 03-11-2026 | **parcheggiato** (20-11-2026, il maintainer: «prima di questi è il caso di completare le funzioni») — M1–M2 nella rc.16: il sito su `sws.soligo.net/manuale/`, crawler IA respinti. Restano M3 (le letture nella console), M4 (il link prima del login e il menu Aiuto), M5 (testi e schermate, per ultimi) |
| [2026-10-15-piano-prima-fascia-e-cra.md](2026-10-15-piano-prima-fascia-e-cra.md) | richiesta del maintainer, 15-10-2026: prima fascia SCADA e punti CRA scoperti, in parallelo | **pronto** per le funzioni (P2, P3, P4, P6); la parte CRA è **parcheggiata** dal 20-11-2026 con le sessioni CRA — P5 e C6 fatti il 18-10, C4 parziale dal 26-10 (rimisurato il 17-11). Restano P6 (2FA e LDAP, con sessione di plan) e C5, C7, C8, che si fanno nelle [sessioni CRA del 17-11](2026-11-17-cra-sessioni-e-decisioni.md) |
