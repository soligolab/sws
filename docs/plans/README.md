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
| [2026-12-01-assistente-pipe-e-foglie.md](2026-12-01-assistente-pipe-e-foglie.md) | il maintainer, 01-12-2026: «organizzali tutti in un piano unico a fasi ben ordinato»; decisioni prese lo stesso giorno a risposta multipla | **pronto** — dieci fasi in tre blocchi, una dev per fase: A l'assistente (chat in JSON e «chi risponde», il residuo dell'assistente dei simboli, la chiusura di quel piano); B il pipe (spessore in px veri, punti e tratti, più valori sul tubo, diramazioni); C le foglie (Live value formattato, storico per foglia, ruolo per foglia). Raccoglie cinque semi interi e parti di due |
| [2026-11-23-template-plx800-systeminfo.md](2026-11-23-template-plx800-systeminfo.md) | il maintainer, 23-11-2026, al collaudo del PLX800: «riprendi la scheda Systeminfo che ho su casadomotica […] graficando i dati di temperatura e tensione» e «come schermo, sul PLX, configuralo a 1920x1080» | **in corso** (30-11-2026) — la demo unica nel progetto del cloud `PLX800_Orizzontale`; prima: template `plx800-io` a 1920×1080, le sei pagine SystemInfo di CasaDomotica con la sorgente `host` coi nomi del PLX800, i trend di temperatura e tensioni del modulo, le tensioni in V e non in mV (25-11-2026); prima due decisioni (R1 a 1920×1080, R3 a 7 pagine) |
| [2026-11-23-plx800-sws-e-modulo-io.md](2026-11-23-plx800-sws-e-modulo-io.md) | il maintainer, 23-11-2026: «per il PLX800, sws non è stato ancora testato su quella piattaforma ma servirebbe oltretutto integrare un driver simile a quello host»; sessione di plan lo stesso giorno | **in corso** — `feat/plx800-io`: SWS installato sul PLX800 (`/dev/shm` dell'host nel container quando c'è il modulo I/O) e la sorgente `plx800_io` sul segmento `qmb800_registers` (lettura sempre, scrittura a scelta, uno scrittore solo, uscite a riposo allo stop) |
| [2026-11-23-logiclab-memoria-diretta.md](2026-11-23-logiclab-memoria-diretta.md) | richiesta arrivata a Pixsys, 23-11-2026: le variabili di LogicLab senza protocolli, mappate da `PLC.sym.xml`; sessione di plan lo stesso giorno | **pronto** — dopo il PLX800: plugin nostro dentro LLExec (schema B in due tempi: prima un thread non real-time, poi la copia a fine ciclo), socket astratto, sorgente `logiclab` con importazione nell'IDE; si parte dalla prova sul PLX800 (fase 0) |
| [2026-11-23-assistente-dei-simboli.md](2026-11-23-assistente-dei-simboli.md) | collaudo della rc.29 sul WP630 (23-11-2026), test 5: «non ci sono più bottoni ma un assistente che prima aiuta a definire le caratteristiche del simbolo e poi si occupa di generarlo»; approvato dal maintainer il 23-11 | **in corso** — dal 01-12-2026 il residuo è nelle fasi A1…A3 del [piano unico](2026-12-01-assistente-pipe-e-foglie.md); questo piano passa in archivio alla fine di A3. Prima: lavoro nuovo per la 2.27.0-dev, da fare dopo la rc.30, quattro sessioni (chat con ambito «simbolo», intervista, foto a gradini, chiusura): l'assistente con intervista e generazione in più passi al posto di «Disegno con l'IA» e «Genera foto». La parte 1 (i nomi alla creazione) è superata dalla sezione D del piano della rc.30. La regola UI 3 in `CLAUDE.md` («ciò che si crea chiede prima il nome») aspetta il sì del maintainer |
| [2026-11-22-dev-rc-release-e-portale-di-sviluppo.md](2026-11-22-dev-rc-release-e-portale-di-sviluppo.md) | il seme «build veloce e due portali» (05-11-2026), portato in piano il 22-11-2026: «mi interessa in particolare per la fase in cui faccio delle rc», poi «le rc dovrebbero essere finalizzate alla release, quindi solo bugfix» | **in corso** — parti 0, 1 e 2 fatte il 22-11 (`release/2.26`, `main` a 2.27.0-dev; la versione in `VERSION`, letta da fuori del binario; `build_dev.sh` e `build_rc.sh`: una dev che non tocca il Rust in 1 min); resta la parte 3, il portale. Il piano diceva: la versione letta da fuori del binario, `build_dev.sh` (profilo leggero) e `build_rc.sh` (tre gambe in parallelo), il portale `dev.sws.soligo.net` |
| [2026-11-17-cra-sessioni-e-decisioni.md](2026-11-17-cra-sessioni-e-decisioni.md) | richiesta del maintainer, 17-11-2026: la parte CRA una sessione alla volta, con le decisioni prese in autonomia da validare alla fine | **parcheggiato** (20-11-2026, il maintainer: «prima di questi è il caso di completare le funzioni») — sessioni 1-3 (testi veri, isolamento nel cloud e sandbox, accesso al pannello di controllo) rilasciate nella rc.21 il 18-11; restano reset di fabbrica (C5), firma SBOM e scansione (C7), avvisi, fascicolo (C8) |
| [2026-11-03-manuale-pubblico.md](2026-11-03-manuale-pubblico.md) | richiesta del maintainer, 03-11-2026 | **parcheggiato** (20-11-2026, il maintainer: «prima di questi è il caso di completare le funzioni») — M1–M2 nella rc.16: il sito su `sws.soligo.net/manuale/`, crawler IA respinti. Restano M3 (le letture nella console), M4 (il link prima del login e il menu Aiuto), M5 (testi e schermate, per ultimi) |
| [2026-10-15-piano-prima-fascia-e-cra.md](2026-10-15-piano-prima-fascia-e-cra.md) | richiesta del maintainer, 15-10-2026: prima fascia SCADA e punti CRA scoperti, in parallelo | **pronto** per le funzioni (P2, P3, P4, P6); la parte CRA è **parcheggiata** dal 20-11-2026 con le sessioni CRA — P5 e C6 fatti il 18-10, C4 parziale dal 26-10 (rimisurato il 17-11). Restano P6 (2FA e LDAP, con sessione di plan) e C5, C7, C8, che si fanno nelle [sessioni CRA del 17-11](2026-11-17-cra-sessioni-e-decisioni.md) |
