# Seme — il log non dice se il PIN di accesso è partito o è stato saltato

> **Seme, non piano.** Quando questo lavoro comincerà, il primo passo è **una sessione di plan approfondita e dedicata**
> per sviscerare ogni dettaglio. Qui c'è solo l'idea e quello che si è misurato.

## Come è nato

Il 10-12-2026, nel collaudo della fase 2c sull'IDE locale 8460, il maintainer ha chiesto il PIN di accesso per e-mail
e la mail non arrivava. Dopo qualche minuto è arrivata: era un ritardo del server di posta. Per capirlo, però, il log
dell'IDE non aiutava: non dice né «PIN inviato a …» né «PIN non inviato, perché …».

## Misure del 10-12-2026

- `sws-web/src/registrazione.rs`, `chiedi_pin`: risponde sempre 204, apposta (non dice a chi chiede se l'utente
  esiste). Poi chiama `spedisci`, che scrive nel log **solo** un `warn!` quando l'invio fallisce
  («posta della registrazione non partita»). Un invio riuscito non lascia traccia.
- `sws-identita/src/registrazione.rs`: `chiedi_pin` dà `None`, e quindi nessuna mail e nessuna riga, in tre casi:
  utente sconosciuto, utente bloccato, meno di 60 s dall'ultimo PIN (`INTERVALLO_INVII`).
- Risultato: chi amministra non distingue «la mail è partita e il server di posta è lento» da «la richiesta è stata
  saltata» da «il server non è configurato».

## L'idea

Una riga di log `info!` per l'invio riuscito e una per ogni caso saltato, con il motivo. La risposta al browser resta
204 in tutti i casi. Da decidere: quanto dell'indirizzo scrivere nel log (intero, mascherato, solo il dominio), e se
la riga va anche nel registro di audit.
