# LogicLab sulla flotta: TY570 e TC, e l'aggancio al ciclo (seme, 09-12-2026)

> **Seme — decisione.** Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita per
> sviscerarne tutti i dettagli. Qui ci sono solo l'idea e le misure del 09-12-2026.

## L'idea

Il plugin `LLXPlugin_SwsBridge` e la sorgente `logiclab` funzionano sul PLX800 (fasi 0-2 del
[piano LogicLab](../2026-11-23-logiclab-memoria-diretta.md)). La fase 3 ha fatto il pacchetto e l'installatore per
arm64. Restano gli altri prodotti con LogicLab e la fase 4.

## Le misure di oggi

- **Quali prodotti** (il maintainer, 09-12-2026): LogicLab solo sui TC e PLX con -L1, -L2 o -L3 nel codice. Il TC620
  di casa (`tc620-a-p3-c6`) non ce l'ha.
- **TY570** (Tiny TY, armv7, `ty570-1ad-p1-…`, a casa del maintainer): LLExec in `/data/plcsys`, avviato da
  `runLLExec.sh`, un solo core. Serve: build armhf del plugin (oggi `build_llx_plugin.sh` fa solo aarch64), un
  `install.sh` che conosca `/data/plcsys` e il modo in cui parte LLExec lì, la prova del banco dei guasti
  (un plugin che non carica non deve fermare il PLC).
- **TC con LogicLab** (arm64): la configurazione `TCxxx` c'è in `configs/<cpu>/`; manca un dispositivo con -L per la
  prova.
- **Fase 4, il (B) completo**: la copia a fine ciclo e le scritture a inizio ciclo, agganciate al ciclo real-time. Il
  piano la fa solo se le misure della v1 la giustificano: fino al 09-12-2026 nessuna misura lo chiede (zero overtime
  sul PLX800).
- **Licenze**: senza `LLExec.key` LLExec 3.2.46 non esegue il codice («system not started»); il demo mode è da
  capire con Pixsys.

## Le domande per la sessione di plan

1. Il TY570: lo stesso plugin in armhf, o un ponte diverso per un core solo?
2. Su quale TC con -L si prova, e chi lo prepara?
3. La fase 4 si fa, o si chiude il piano senza?
