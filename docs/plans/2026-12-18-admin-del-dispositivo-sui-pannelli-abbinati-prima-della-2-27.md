# L'Admin del dispositivo sui pannelli abbinati dal cloud prima della 2.27

> **Stato: decisione.** Piano corto nato il 18-12-2026 dal collaudo della dev.52 sul banco PLX800 (anomalia 3 di
> `tmp/test-changes/2026-12-18/esito.md`), fase D6 del workflow 3. Il piano presenta le strade e i compromessi di
> sicurezza. **Non decide**: la scelta è di Mauro. Quando il lavoro comincia, il primo passo è una sessione di plan
> dedicata, per tutti i dettagli.

## Il problema

Un pannello abbinato dal cloud **prima della 2.27** non ha l'Admin del dispositivo. La rivendica del codice
(`sws-runtime/crates/sws-web/src/abbinamento.rs`, `rivendica`) crea l'Admin del dispositivo solo dalla 2.27. Prima,
il pannello abbinato dal cloud riceveva nome e token del tunnel e restava senza utenti propri: gli utenti arrivavano
col primo deploy, e sono **utenti del progetto**.

Conseguenza, vista il 18-12-2026 sul plx800 (`PowerCycleBench_Rev1`):

- dall'IDE locale si entra solo con un utente del progetto;
- il deploy con riavvio chiude il progetto, e con lui la sessione di quell'utente: il deploy si ferma prima di
  toccare niente (`conferma: project-session`, `remote.rs`);
- dalla fase D6 il deploy a caldo senza utenti passa (stesso progetto, utenti non sostituiti). Resta impossibile
  dall'IDE locale: il deploy con riavvio, un progetto con un altro nome, il deploy con gli utenti, una modifica che il
  deploy a caldo rifiuta (per esempio l'orientamento);
- l'unica strada di oggi per quei deploy è l'IDE nel cloud.

Mauro ha chiesto: un utente Admin **del progetto** può fare la parte dell'utente locale?

## Le strade

### A. La console del cloud crea l'Admin del dispositivo

Un pulsante nella console (scheda del pannello) chiede nome e password e manda al pannello, nel tunnel firmato, la
creazione dell'Admin del dispositivo. Il pannello accetta solo se non ha già un Admin del dispositivo, e scrive la riga
nell'audit con l'utente del cloud.

- **Sicurezza**: la fiducia è quella che il pannello dà già al gateway (la firma che oggi fa il deploy dal cloud). Non
  apre niente di nuovo in LAN. Chi ha la console dell'azienda può già cambiare tutto il pannello col deploy.
- **Costo**: una rotta nuova sul pannello (solo dal gateway, firma obbligatoria), una sul gateway, un modulo nella
  console. Serve un pannello almeno della versione che porta la rotta: i pannelli vecchi vanno aggiornati prima, e
  l'aggiornamento dal cloud c'è già.
- **Limite**: il pannello deve essere in linea col cloud.

### B. L'Admin del progetto vale per il deploy

Il pannello accetta il deploy con riavvio da una sessione di un utente Admin del progetto. Prima di chiudere il
progetto il pannello tiene la sessione in vita (o ne fa una temporanea del dispositivo) fino alla riapertura.

- **Sicurezza**: è la strada più comoda e la più delicata. Chi conosce la password di un Admin del progetto può
  sostituire il progetto, **compresi gli utenti**: con un progetto nuovo si porta via il pannello. Oggi l'Admin del
  progetto può già fare il deploy a caldo senza utenti, ma non sostituire il progetto intero.
  Il progetto può arrivare da chiunque abbia avuto il file: le password del progetto sono meno custodite di quelle del
  dispositivo. Un progetto senza utenti o con un Admin sbagliato lascia il pannello chiuso a tutti.
- **Costo**: cambia il cuore del deploy (chiusura, cancellazione, upload, apertura con la stessa sessione). Il
  controllo `close_locks_out` va riscritto. Più casi di prova: utenti sostituiti, progetto con un altro nome, deploy
  fallito a metà.
- **Variante più stretta**: solo con lo stesso progetto (stesso nome) e senza sostituire gli utenti. È quasi il caso
  che il deploy a caldo copre già; restano l'orientamento e i cambi che il caldo rifiuta.

### C. Un codice una tantum sul pannello

Il pannello mostra un codice nuovo, a richiesta di chi è davanti allo schermo (menu di sistema, o un Admin del
progetto loggato sul pannello). Il codice vale una volta, per pochi minuti, e crea l'Admin del dispositivo dall'IDE
locale, come la rivendica della 2.27.

- **Sicurezza**: serve la presenza fisica davanti al pannello, come per l'abbinamento. È lo stesso modello già
  accettato. Oggi la rivendica locale di un pannello abbinato al cloud è chiusa di proposito (`abbinato_al_cloud`,
  decisione 4 della fase C del piano [deploy, utenti e connessione](../archive/2026-12-04-deploy-utenti-e-connessione.md)): questa strada riapre
  una porta, con un codice diverso e solo a richiesta.
- **Costo**: una schermata sul pannello (web e LVGL), una rotta, il modulo nell'IDE. Serve un pannello aggiornato.
- **Limite**: un pannello senza schermo o lontano (quadro chiuso) non lo può fare.

## Confronto

| | A. dalla console | B. Admin del progetto | C. codice sul pannello |
|---|---|---|---|
| Chi decide | l'azienda nel cloud | chi ha la password del progetto | chi è davanti al pannello |
| Porta nuova in LAN | no | sì (deploy completo con una password del progetto) | sì, breve e a richiesta |
| Pannello in linea col cloud | sì | no | no |
| Cambi al deploy | nessuno | grandi | nessuno |
| Pannello da aggiornare | sì | sì | sì |

Le strade A e C non si escludono: A per chi ha il cloud, C per il pannello isolato.

## Da sapere quando si decide

- Quanti pannelli sono stati abbinati dal cloud prima della 2.27: il banco plx800, e forse altri (da contare nella
  console).
- Il testo `cfg.deployProjectSession` dell'IDE dice già che per questi pannelli vale solo il deploy dal cloud: va
  aggiornato con la strada scelta.
