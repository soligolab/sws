# Seme — CANopen come il Modbus RTU, e le risorse dell'utente in tutti i progetti

> **Seme, non piano.** Quando questo lavoro comincerà, il primo passo è **una sessione di plan approfondita e dedicata**
> per sviscerare ogni dettaglio. Qui c'è solo l'idea e quello che si è misurato.

## Come è nato

Il 17-12-2026 il maintainer ha chiesto: «implementare la gestione del CanOpen sulla falsa riga del modbus RTU. Il
catalogo dispositivi deve essere un elenco di file EDS che in parte precaricheremo noi e in parte potrà caricare
l'utente. I file sono dell'utente, quando li carica li ha a disposizione in tutti i progetti. Nella pagina
`https://sws.soligo.net/accedi#edit` permettere all'utente di gestire quello che viene caricato e reso disponibile in
tutti i progetti (file EDS, simboli, font, immagini) introducendo un menù apposito».

## L'idea, in tre parti

1. **Una sorgente CANopen.** Un bus con i suoi nodi, come il bus Modbus RTU con i suoi dispositivi: l'utente crea il
   bus, aggiunge un nodo, sceglie il modello, e riceve tipi e variabili.
2. **Il catalogo dei nodi CANopen è un elenco di file EDS.** Una parte arriva con il prodotto. Una parte la carica
   l'utente. Un file EDS caricato è dell'utente, ed è disponibile in tutti i suoi progetti.
3. **Un menù «risorse dell'utente» nell'IDE.** L'utente vede e gestisce in un posto solo quello che ha caricato e che
   vale per tutti i progetti: file EDS, simboli, font, immagini.

## Misure del 17-12-2026

- **CANopen non esiste nel codice.** Nessun crate, nessuna dipendenza `socketcan`. Il nome compare solo in due
  documenti (`STATUS.md`, il piano di LogicLab), come dato dell'hardware: l'MCM260X è «Modbus RTU / CANopen».
- **Il Modbus RTU** sta in `sws-runtime/crates/sws-plugin-modbus` (4983 righe, `trama_rtu.rs`, `trasporti.rs`), sulla
  seriale con `tokio-serial`. È il modello da seguire per bus, dispositivi e lettura di prova.
- **Il catalogo dei dispositivi** (`sws-web/src/catalogo.rs`, piano archiviato del 04-10-2026) ha già due radici:
  il prodotto (`--catalog-root`, 42 file in `catalogo/dispositivi/`, marche `pixsys`, `sofar`, `zcs`) e l'utente
  (`<config>/catalogo-dispositivi`). Con lo stesso id vince l'utente. Il formato è un JSON per modello, con i
  frammenti `_nome.json`. Il runtime non interpreta i registri: l'IDE ne fa tipo, variabile e dispositivo
  (`config/sorgenti/daCatalogo.ts`). Un file EDS è un formato diverso (INI, dizionario degli oggetti).
- **La cartella dell'utente del catalogo è per istanza**, non per utente: sta in `--config`. Nel cloud non è misurato
  se è già separata per utente o per azienda.
- **Simboli e immagini sono oggi del progetto**: rotte `/api/project/custom-symbols`, `/api/project/simboli`,
  `/api/project/images`. La libreria dei simboli del prodotto ha rotte sue (`/api/symbols/library`,
  `/api/simboli-lib`).
- **Font**: il router non ha nessuna rotta con «font». Il caricamento di un font dell'utente non esiste.
- **`#edit`** è la modalità Editor dell'IDE (`App.tsx`, deep link `#edit | #view | #config`). Non è una pagina a sé:
  il menù nuovo va nella testata o nel menù del progetto dell'IDE.

## Domande da decidere

- **Di chi sono le risorse: dell'utente o dell'azienda.** Il maintainer ha detto «dell'utente». Nel cloud i progetti
  sono dell'azienda: un collega che apre il progetto deve vedere lo stesso simbolo e lo stesso file EDS.
- **Come arriva una risorsa sul pannello.** Il pannello riceve il progetto, non l'utente. Una risorsa dell'utente usata
  in un progetto si copia nel progetto al momento dell'uso o al deploy, oppure il progetto non è più autosufficiente.
- **Che cosa succede quando l'utente cambia o elimina una risorsa usata** in più progetti.
- **L'EDS si legge così com'è, o si converte** nel JSON del catalogo all'importazione. La conversione riusa il
  percorso di oggi; la lettura diretta tiene il file originale. I file DCF e XDD entrano o no.
- **Quanto CANopen**: solo SDO a polling (il più vicino al Modbus), oppure anche PDO, NMT, heartbeat, emergenze.
  SWS fa il master della rete, o ascolta una rete che ha già un master.
- **L'hardware CAN**: quali pannelli hanno un'interfaccia CAN, con quale driver (SocketCAN), e che cosa serve nelle
  immagini Yocto e nel container. Il banco di prova: quale nodo vero.
- **Il motore PLC** (LogicLab) ha già un suo CANopen sugli stessi pannelli: chi possiede il bus.
- **Tetti e controlli sui file caricati**: dimensione, tipo, licenza dei font, spazio per utente nel cloud.
- **Un piano o due.** Il CANopen e il menù delle risorse si toccano solo nel catalogo EDS: possono essere due piani.
