# Gli allarmi in corso sopravvivono al riavvio e alla rinomina — piano

> Nato il 30-11-2026 dalle notifiche Telegram di CasaDomotica: «pompa SPENTA» Critical del Sandokan a ogni riavvio del
> pannello, con la pompa ferma da settimane. Scelte del maintainer, lo stesso giorno: «Riprende in silenzio»;
> «Subito, poi dev.17». Regola «un'anomalia che rovina l'uso passa davanti».
>
> **Stato: FATTO** — in `main` il 30-11-2026 (`0b366abb`, il test del punto 5 in `58e34620`), uscito nella
> `2.28.0-dev.17`; collaudato sul TC620 di casa il 30-11-2026. Archiviato lo stesso giorno.

## Il fatto, misurato sul TC620 di casa (2.28.0-dev.11)

- L'allarme `sandokan_power_on` (Critical sotto 0,1 W) è vero da settimane: `power` = 0.
- Nello storico allarmi del pannello ogni riga di quell'allarme finisce «interrotta» al riavvio del runtime, e una
  riga nuova parte pochi secondi dopo, con un Telegram Critical. Dal 23-11 al 30-11 il runtime è partito 16 volte
  (aggiornamenti dev, deploy con rotazione dello schermo): una notifica quasi a ogni avvio.
- Il 30-11 alle 04:35:49 UTC un deploy ha rinominato la cartella del progetto (`CasaDomotica (TC620_Verticale)` →
  `CasaDomotica`). Lo stato messo da parte alla chiusura è legato alla cartella: non si è ripreso, e l'allarme è
  ripartito con un Telegram (04:35:51), anche senza un riavvio.

## Perché

1. **Riavvio.** Lo stato degli allarmi vive solo in memoria. All'avvio `chiudi_eventi_interrotti` chiude come
   interrotte le righe rimaste aperte, e il primo valore buono fa scattare di nuovo l'allarme: `Normal → ActiveUnacked`,
   una riga nuova, la notifica.
2. **Rinomina.** `AlarmDb::chiudi` mette da parte lo stato col percorso della cartella; `carica` lo riprende solo con
   lo stesso percorso. `rename_project` sposta la cartella fra la chiusura e la riapertura del deploy.

## La correzione

1. **Lo storico** (`sws-historian`): una funzione che legge le righe aperte (non interrotte, senza rientro o senza
   conferma), l'ultima per allarme.
2. **Il motore** (`sws-core::alarm`): `resume_from_journal(righe)`. Per ogni riga di un allarme che c'è ancora, che è
   a riposo e senza riga aperta (quindi non ripreso dalla memoria), e il cui livello (severità e messaggio) c'è ancora
   nella definizione:
   - riga senza rientro → `ActiveUnacked`, o `ActiveAcked` se era confermata;
   - riga rientrata ma non confermata → `NormalUnacked`;
   - stessa ora d'inizio, stessa conferma, la riga torna aperta. **Nessuna trasmissione**: il motore delle notifiche
     non vede uno scatto.
   Al primo valore buono: condizione ancora vera → niente cambia; condizione falsa → il rientro normale.
3. **L'apertura del progetto** (`projects.rs`): dopo `carica`, prima di `chiudi_eventi_interrotti`, le righe aperte si
   riprendono; si chiudono come interrotte solo quelle che non si riprendono.
4. **La rinomina** (`rename_project`): dopo lo spostamento della cartella, `AlarmDb::project_moved(vecchia, nuova)`
   aggiorna il percorso della memoria e del progetto aperto.
5. **Le notifiche**: il compito che manda le notifiche parte sapendo quali allarmi sono già attivi (dallo stato del
   motore), così il rientro di un allarme ripreso si notifica come quello degli altri.

## Limiti dichiarati

- Un allarme ripreso, non confermato e con `escalate_after_s` già passato, ha una escalation in più dopo il riavvio:
  il registro delle escalation fatte vive in memoria.
- Un allarme la cui definizione è cambiata mentre il runtime era spento non si riprende: si comporta come oggi.

## Verifica

- Test del motore: ripreso attivo, il primo valore vero non trasmette niente; il primo valore falso fa il rientro;
  confermato resta confermato; livello sparito dalla definizione → non ripreso.
- Test dello storico: le righe aperte, l'ultima per allarme.
- Test di `project_moved`: chiudi, sposta, carica col percorso nuovo → lo stato si riprende.
- Collaudo sul TC620: riavvio del runtime con `sandokan_power_on` attivo → nessun Telegram, la riga dello storico è la
  stessa di prima.
