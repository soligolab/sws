# La riaccensione automatica di un modulo dal banco — seme

> **Stato: seme — decisione.** Nato il 17-12-2026, dalla sessione di plan dei
> [moduli Modbus](../2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md).
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

## L'idea

- La messa in servizio del 2000.35.021 chiede di spegnere e riaccendere il modulo (prova al banco del 17-12-2026).
  Oggi lo fa l'operatore e conferma con «Fatto».
- Sul banco plx800-a-p3-c6-084dcf il [piano del banco dei cicli di alimentazione](../2026-12-09-banco-cicli-alimentazione-plx800.md) comanda un contattore dall'uscita 0
  del PLX800. Un modulo alimentato da lì si può riaccendere da programma.

## Da decidere

- Se la finestra della messa in servizio può chiamare una riaccensione (un tag da scrivere, un tempo di spento).
- Come si evita di spegnere anche i prodotti sotto test.
