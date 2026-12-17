# La messa in servizio degli MCM260X — seme

> **Stato: seme — decisione.** Nato il 17-12-2026, dalla sessione di plan dei
> [moduli Modbus](../2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md), che fa il caso del 2000.35.021.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

## Le misure di oggi (17-12-2026)

- Dal manuale `docs/2300.10.265-A5-RevG.pdf`: indirizzo, velocità e formato della seriale stanno ai registri
  2004/2005/2006, dentro l'area `setup_ritardato` 2001-2100. Di fabbrica: indirizzo 1, **57600**, 8N1. Non ci sono
  dip: il setup si fa da terminale, NFC o MyPixsys. C'è anche un'assegnazione automatica dell'indirizzo (registri
  1502/1503, password 1234, catena I-ID/Q-ID).
- Nel catalogo `indirizzo_slave` (registro 5) è in sola lettura, e i registri 2004-2006 non ci sono.
- I file `mcm260x-*.json` dicono `seriale` 19200 8N1, il manuale 57600 di fabbrica: uno dei due è sbagliato.
- Niente è provato al banco.

## Da decidere

- Se il blocco `modbus.messa_in_servizio` del catalogo basta (un modo «temporaneo» a indirizzo 1 e 57600), o serve
  l'assegnazione automatica.
- Il baud vero nel catalogo, dopo una prova al banco.
