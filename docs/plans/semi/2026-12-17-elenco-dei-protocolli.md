# Seme — l'elenco dei Protocolli: chiudi tutto, ordine, clona

> **Seme, non piano.** Quando questo lavoro comincerà, il primo passo è **una sessione di plan approfondita e dedicata**
> per sviscerare ogni dettaglio. Qui c'è solo l'idea e quello che si è misurato.

## Come è nato

Il 17-12-2026 il maintainer ha chiesto: «Nella visualizzazione dei Protocolli serve una opzione per fare il collapse di
tutti perché per esempio nel PowerCycleBench_Rev1 ora ho 20 protocolli ed è comodo vederli compattati e aprire solo
quello che serve. Aggiungi anche il sort con dei pulsanti UP/DOWN a destra di DELETE sulla riga di ciascun protocollo e
il CLONE per creare una copia da modificare. Che altre opzioni ha senso implementare?»

## L'idea

1. **Chiudi tutto / apri tutto**, in testa all'elenco. Con 20 sorgenti si vedono solo le testate (tipo, id, riepilogo,
   stato, acceso), e si apre solo quella che serve.
2. **▲ e ▼ sulla testata di ogni sorgente**, a destra di «Elimina»: spostano la sorgente di un posto nell'elenco.
3. **Clona**, sulla stessa testata: crea una copia della sorgente, con un id nuovo, subito sotto l'originale e aperta.

## Misure del 17-12-2026

- **La vista è** `sws-editor/src/config/schede/ProtocolsTab.tsx` (488 righe). L'elenco è `sources.map(cardDi)`: una card
  per sorgente, 13 tipi di card in `config/sorgenti/`.
- **La testata è già comune**: `config/sorgenti/card/TestataSorgente.tsx` (tipo · id · riepilogo · stato · acceso ·
  `azioni` · ▲▼), usata da 27 punti. Lo stato si legge già a card chiusa. Il posto per ▲▼ e Clona è la prop `azioni`,
  dove oggi c'è solo «Elimina» (per esempio `ModbusSourceCard.tsx:62`).
- **Ogni card tiene da sé se è aperta**: `useState(true)` in ogni card (ModbusSourceCard, ModbusRtuSourceCard,
  MqttSourceCard, OpcUaSourceCard, OpcUaServerSourceCard, HomeAssistantSourceCard…), e le sezioni interne in
  `SezioneSorgente.tsx`. «Chiudi tutto» chiede di portare lo stato fuori dalle card, per esempio in un contesto del
  tab o nello store, e di tenerlo fra una visita e l'altra.
- **Tutte le card partono aperte.** Con 20 sorgenti la pagina è lunga anche prima di ogni scelta.
- **Il focus esiste già**: dall'albero di Configurazione si apre una sorgente sola (`useFocus("protocols", …)`,
  `ProtocolsTab.tsx:145`). Con il focus l'elenco mostra solo quella.
- **L'ordine dell'elenco è l'ordine dell'array `sources`** nel file del progetto. Spostare una sorgente cambia il file,
  e va col Save come ogni altra modifica della bozza.
- **Clonare non è copiare e basta.** Una sorgente lega i suoi registri, topic o nodi a delle variabili (`tag`). Una copia
  identica avrebbe due sorgenti che scrivono le stesse variabili. Un bus Modbus RTU porta i suoi dispositivi, e un
  dispositivo dal catalogo porta il suo import (tipo e variabile, `saveCatalogImports`).
- **Il progetto `PowerCycleBench_Rev1` non è su questo portatile**: il numero di 20 sorgenti è quello detto dal
  maintainer, non misurato.

## Le domande per la sessione di plan

- **Clona e le variabili**: la copia tiene i legami (e l'utente li cambia), li perde, o li sposta su variabili nuove
  con un suffisso? Per un bus con dispositivi dal catalogo: si clona anche l'import, con una variabile nuova?
- **L'id della copia**: `<id>_copia`, `<id>_2`, o lo chiede prima (regola UI 3, «ciò che si crea chiede prima il
  nome»)? L'id si usa altrove (il focus, lo stato, gli allarmi di comunicazione), quindi la regola 3 vale.
- **Chiudi tutto**: si ricorda per progetto, per utente, o solo nella visita? Una sorgente con un errore si apre da sé?
- **▲▼ o trascinamento**: due pulsanti bastano con 20 righe, o serve anche «in cima» / «in fondo»?

## Altre opzioni che hanno senso (proposte da discutere)

- **Filtro e ricerca** sopra l'elenco: per tipo (Modbus, MQTT, OPC-UA…), per stato (non risponde, spenta), per testo
  sull'id e sul riepilogo.
- **Raggruppare per tipo**, con le intestazioni dei gruppi apribili.
- **«Apri solo quelle che non rispondono»**: un pulsante accanto a «Chiudi tutto».
- **Accendi / spegni più sorgenti insieme**, con una selezione multipla.
- **Esporta / importa una sorgente** come file, per portarla da un progetto a un altro (vicino al seme
  [CANopen e risorse dell'utente](2026-12-17-canopen-e-risorse-dell-utente.md), che chiede le risorse dell'utente
  valide in tutti i progetti).
- **Una nota o un'etichetta** per sorgente, per dire a cosa serve, letta a card chiusa.
- **Il conteggio delle variabili legate** sulla testata, e un collegamento alla scheda Variabili filtrata su quella
  sorgente.
