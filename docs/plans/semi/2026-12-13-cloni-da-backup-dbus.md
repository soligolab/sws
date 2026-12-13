# Seme — un pannello clonato da un backup dBUS: SWS se ne accorge?

**Seme, non piano d'esecuzione.** Nato il 13-12-2026 da una domanda del maintainer alla sessione B. **Quando si
comincia questo lavoro, il primo passo è una sessione di plan approfondita per sviscerarne tutti i dettagli.**

## La domanda

Parole del maintainer: «se faccio un backup di un TCxxx (usando le funzioni di backup previste da dBUS implementate da
Pixsys) e poi faccio il restore su più dispositivi, SWS riesce ad accorgersene e non accettare i cloni?»

**Risposta breve, dal codice del 13-12-2026: no.** SWS non confronta l'identità salvata con l'hardware su cui gira. I
cloni partono tutti con la stessa identità. Nel cloud si rubano il tunnel a vicenda, e nessuno lo dice.

## Cosa non sappiamo ancora

1. **Cosa salva il backup dBUS di Pixsys.** Se prende la partizione dati (`/data/user/sws/`), porta con sé tutto lo
   stato del dispositivo qui sotto. Se prende solo il sistema, il problema non c'è. Da misurare su un TC620: un backup,
   poi l'elenco dei file.
2. **Se il restore riscrive anche il seriale.** Il seriale sta nel device-tree (`/sys/firmware/devicetree/base/
   serial-number`) o in `/etc/device.info` (Tiny TY). Se il restore lo lascia, ogni clone ha il suo seriale vero.

## Cosa c'è nel codice (13-12-2026)

Lo stato del dispositivo sta in `<config>/`, fuori dal progetto:

| File | Cosa tiene | Con un clone |
|---|---|---|
| `abbinamento.json` | il codice di abbinamento, `hw` (il seriale o il MAC **al primo avvio**), `tunnel_nome` e `tunnel_token` del cloud | ogni clone si presenta al gateway col nome e il token dell'originale |
| `instance_id` | 3 byte casuali, per gli id client MQTT (`RandomClientId`) | i cloni sullo stesso broker hanno lo stesso id client e si scollegano a vicenda |
| `utenti_dispositivo.yaml` | l'Admin del dispositivo | stessi utenti e password su tutti |
| `tls.crt` / chiave | il certificato del pannello | stesso certificato su tutti |
| `known_projects.json`, `projects/` | i progetti e lo storico | stesso progetto, storico copiato |

- `identita_hardware()` (`sws-web/src/abbinamento.rs:107`) legge il seriale Pixsys, poi il seriale del device-tree,
  poi il MAC. La si chiama **solo** quando `abbinamento.json` non c'è (`carica_o_crea`). Il campo `hw` salvato non si
  confronta mai con l'hardware attuale.
- Con le credenziali del tunnel il pannello manda solo `authorization` e `x-sws-pannello`
  (`tunnel/pannello.rs:136`), non `x-sws-hw`: il gateway non può vedere da quale scatola arriva.
- Il gateway fa entrare **l'ultimo arrivato** (`Registro::entra`, `tunnel/multiplex.rs:161`). È voluto: un pannello che
  richiama dopo una caduta deve prendere il posto della connessione vecchia. Con due cloni, ognuno butta fuori l'altro
  a ogni richiamo. Il log dice solo «tunnel aperto» e «tunnel chiuso», e la console mostra un pannello solo.
- Il factory reset (`control_panel/reset.rs`) toglie `abbinamento.json` e gli utenti, ma tiene `instance_id`.

## Le strade che si vedono

1. **Il pannello si riconosce clonato all'avvio.** Se `hw` in `abbinamento.json` è diverso da `identita_hardware()`,
   il file viene da un'altra scatola. Allora il pannello butta via le credenziali del tunnel, genera un codice nuovo e
   un `instance_id` nuovo, e lo scrive nel log e sullo schermo. Il clone torna «in attesa» e si abbina come un pannello
   nuovo. Non serve il gateway. Non vale per un PC o una VM (`hw` = `casuale:…`).
2. **Il gateway rifiuta il clone.** Il pannello manda `x-sws-hw` anche col token; il gateway ricorda l'`hw`
   dell'abbinamento e rifiuta (o mette in quarantena nella console) un tunnel con lo stesso nome e un `hw` diverso.
   Protegge anche da una copia fatta a mano, non solo dal restore.
3. **Il gateway vede il ping-pong.** Due tunnel con lo stesso nome che si alternano entro pochi secondi diventano un
   avviso nella console («due dispositivi usano l'identità di …»). Non decide niente, ma lo dice.
4. **Le tre insieme**: la 1 per l'impianto senza cloud, la 2 per il cloud, la 3 come rete di sicurezza.

Da decidere anche cosa vuol dire «non accettare»: il clone non entra nel cloud ma funziona in locale, oppure non
parte proprio? La prima è coerente con l'abbinamento di oggi (il possesso fisico decide); la seconda è una licenza.

## Collegamenti

- Il piano dell'abbinamento: [`docs/archive/2026-10-11-abbinamento-e-primo-accesso.md`](../../archive/2026-10-11-abbinamento-e-primo-accesso.md).
- Il factory reset e i file che toglie: `sws-runtime/crates/sws-web/src/control_panel/reset.rs`.
