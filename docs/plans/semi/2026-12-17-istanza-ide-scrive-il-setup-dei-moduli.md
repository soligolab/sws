# Un'istanza IDE che raggiunge il bus scrive il setup dei moduli — seme

> **Stato: seme — decisione.** Nato il 17-12-2026, dalla sessione di plan dei
> [moduli Modbus](../2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md).
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

## Le misure di oggi (17-12-2026)

- Un'istanza IDE non governa l'impianto: `SourceDef::sola_lettura` (`sws-core/src/project.rs:4405`) toglie le
  scritture alle sorgenti, ma lascia Modbus TCP e RTU come sono. Il commento dice che il divieto vero è «a valle in
  `write_tag`».
- `applica_setup` (`sws-plugin-modbus/src/lib.rs:961`) non passa da `write_tag`: a ogni sessione scrive nel modulo le
  differenze del setup. Quindi un IDE che raggiunge il bus (per esempio un PC con un adattatore USB-RS485, o un
  Modbus TCP in LAN) scrive il setup nei moduli veri.
- `write_tag` (`sws-web/src/router.rs:4467`) controlla solo il ruolo, non il tipo d'istanza.

## Da decidere

- Se un'istanza IDE può scrivere il setup (messa in servizio al banco prima dell'installazione) o mai.
- Se il divieto sta nel plugin, nel supervisore o in `sola_lettura`.
- Cosa fanno «Applica ora» e la «Messa in servizio» su un'istanza IDE senza pannello collegato.
