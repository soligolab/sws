# OpenPLC a memoria diretta, come LogicLab (seme, 01-12-2026)

> **Seme — decisione.** Quando questo lavoro comincia, **il primo passo è una sessione di plan dedicata e
> approfondita** che ne sviscera tutti i dettagli. Quello che segue è l'idea e le misure di oggi, non un progetto.

## L'idea

Il maintainer, 01-12-2026, durante la fase 2a di LogicLab: «finito il lavoro logiclab andrà fatto qualcosa di simile
per OpenPLC senza dover passare per OPCUA». Cioè: SWS legge (e poi scrive) le variabili del programma OpenPLC che gira
sullo stesso dispositivo, con l'elenco delle variabili preso dal programma e una «discovery» nell'IDE, senza un
protocollo di rete in mezzo.

**Si comincia dopo la fine del lavoro su LogicLab** (fasi 2a e 2), e se ne riusano le parti: la sorgente con i punti
per nome, la qualità dallo stato del PLC, la discovery con l'albero e «Collega».

## Cosa si sa oggi (da verificare quando si parte)

- OpenPLC sul pannello è arrivato col piano archiviato
  [OpenPLC sul dispositivo](../../archive/2026-10-20-openplc-sul-dispositivo.md): un container a parte, con Modbus TCP,
  S7 e OPC-UA su porte alte. Oggi SWS lo legge con una sorgente Modbus su `127.0.0.1` (zero righe di codice) oppure
  con OPC-UA (`sws-plugin-opcua`).
- Il limite di quelle strade: i tag si scrivono a mano (indirizzi Modbus o nodi OPC-UA), e Modbus non porta i nomi,
  i tipi, le strutture.
- Semi vicini: [OpenPLC, finestra, credenziali e tempo reale](2026-11-10-openplc-finestra-credenziali-tempo-reale.md),
  [server Modbus](2026-10-23-server-modbus.md), [CODESYS a memoria diretta](2026-11-23-codesys-memoria-diretta.md).

## Le domande per la sessione di plan

- Dove sono i nomi e gli indirizzi delle variabili di un programma OpenPLC (il programma compilato, i file che
  produce l'Editor, l'interfaccia di debug del runtime), e se cambiano a ogni caricamento.
- Il runtime è in un altro container: come lo si legge senza root e senza toccare il suo ciclo (un componente dentro
  il runtime come il plugin di LLExec, memoria condivisa, o l'interfaccia di debug).
- Come si comporta quando il programma si ricarica o il runtime riparte.
- Quanto della sorgente e della discovery di LogicLab si riusa così com'è.
