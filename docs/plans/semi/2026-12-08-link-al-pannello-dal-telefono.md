# Seme — un link al pannello (e a una pagina) usabile dal telefono

> **Seme — decisione.** Quando questo lavoro comincia, il primo passo è **una sessione di plan approfondita**,
> dedicata, per sviscerarne tutti i dettagli. Qui c'è solo l'idea e quello che si è misurato oggi.

## La richiesta (maintainer, 08-12-2026)

«Mi serve spesso accedere ad un pannello specifico e, alle volte, anche ad una pagina specifica. Sarebbe utile avere
la possibilità di generare un link dall'IDE che sia usabile da telefono. Ovviamente il link deve essere autenticato,
possiamo farlo con utente e password o, forse ancora meglio, autenticando il dispositivo specifico se è possibile.»

## Cosa c'è oggi

- Lo schermo remoto (`sws-web/src/schermo.rs`, capitolo 18 del manuale): `POST /api/pannelli/<p>/schermo` dà un
  biglietto di 60 secondi; il cookie `sws_schermo` vale al massimo 8 ore ed è legato alla sessione cloud.
- Si apre solo col pulsante, dall'IDE (Viewer) o dalla console (Pannelli). Un indirizzo salvato nei preferiti, a
  sessione scaduta, mostra solo «sessione non valida».
- La sessione cloud dura 8 ore, o 30 giorni con «ricordami».

## Strade già visibili (da valutare, non decise)

1. **Link che chiede l'accesso**: `sws.soligo.net/apri/<pannello>?pagina=…`. Se non sei entrato, login e poi lo
   schermo di quel pannello sulla pagina giusta. Con «ricordami» basta una volta al mese. È il passo più piccolo, e il
   link non contiene segreti.
2. **Dispositivo autenticato con passkey (WebAuthn)**: il telefono si registra una volta; poi si entra con impronta o
   volto. Nessuna password, e una lista dei dispositivi da revocare.
3. **Gettone di dispositivo nel link o nel QR**: più semplice, ma chi copia il link entra. Sconsigliata se i comandi
   arrivano al campo.

## Da decidere nella sessione di plan

- Solo guardare, o anche comandare, dal link.
- Come si indica la pagina (nome o id), e cosa succede se non c'è più.
- Il rapporto con gli utenti del progetto sul pannello.
- Il legame col problema aperto dell'origine dello schermo remoto (`schermo.sws.soligo.net`).
