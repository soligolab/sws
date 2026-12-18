# Lo stato della sorgente nella card dice di quale configurazione è

> **Seme — decisione.** Nato il 18-12-2026 dal collaudo della dev.52 sul banco plx800
> (`tmp/test-changes/2026-12-18/esito.md`, «Semi»). **Quando questo lavoro comincia, il primo passo è una sessione di
> plan approfondita e dedicata, per tutti i dettagli.**

## L'osservazione

Nell'IDE locale collegato al pannello, la card della sorgente `rtu-COM2` mostrava «non risponde dalle 08:48». La bozza
dell'IDE aveva la porta `/dev/ttyCOM2`; sul pannello girava ancora la configurazione di prima, con `/dev/ttyUSB1`. Lo
stato era vero, ma di **un'altra configurazione**: quella distribuita, non quella che Mauro stava guardando. Sembrava
che la porta nuova non rispondesse.

## Cosa fa oggi il codice (misurato il 18-12-2026)

- La pastiglia dello stato (`sws-editor/src/config/sorgenti/card/PastigliaStato.tsx`) legge `stato_sorgenti` per **id**
  (`useStatoSorgenti()[id]`, `statoSorgenti.ts`). Con un pannello collegato, lo stato arriva dal pannello.
- L'id è lo stesso nella bozza e sul pannello: niente confronta la configurazione della bozza con quella in esecuzione.
- La pastiglia compare in due punti della card: la testata (`TestataSorgente.tsx`) e la sezione Disponibilità
  (`DisponibilitaSezione.tsx`).

## Le strade che si vedono

1. **Dirlo**: quando la configurazione della sorgente nella bozza è diversa da quella distribuita, la card scrive accanto
   allo stato «stato della configurazione distribuita» (o «sul pannello: `/dev/ttyUSB1`»), e propone il deploy.
2. **Confrontare solo i campi di collegamento** (porta, indirizzo, velocità, id dello slave): un cambio di descrizione o
   di intervallo di lettura non rende lo stato di un'altra configurazione.
3. **Nascondere lo stato** finché la bozza non è distribuita: più semplice, ma toglie un'informazione vera.

Da capire nella sessione di plan: da dove l'IDE legge la configurazione distribuita (il pannello la espone già, o serve
una rotta), il confronto con la bozza non salvata e con quella salvata ma non distribuita, e il caso dell'IDE senza
pannello (il runtime locale, dove bozza e configurazione in esecuzione coincidono dopo il Save).
