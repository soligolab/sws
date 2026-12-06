# I valori live dei dispositivi, per gli altri protocolli — seme

> **Stato: seme — decisione.** Nato il 06-12-2026, dal piano
> [valori live dei dispositivi](../2026-12-05-valori-live-dei-dispositivi.md): il piano chiedeva questo seme «alla fine
> della fase 3». Le fasi 0-3 valgono per **Modbus** (TCP, RTU, Solarman) e sono in `main`.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.** Una dev per gruppo di protocolli, ognuna col suo piano breve.

## L'idea

Nella scheda di un dispositivo la colonna «Valore» mostra il dato letto ogni 2 s prima di creare i tag, e il
catalogo resta in bozza fino al Save. Lo stesso serve per gli altri protocolli, così chi configura riconosce le
variabili prima di salvarle.

## Le misure di oggi (06-12-2026)

- Per Modbus ci sono la funzione pura `decodifica_riga`, la richiesta `LetturaProva` (`sws-web/src/modbus_test_read.rs`),
  le rotte `POST /api/sources/modbus/read` e `/api/remote/sources/modbus/read`, il hook di lettura ogni 2 s e la
  colonna «Valore» in `TabellaRegistriModbus.tsx`.
- Gli altri protocolli non hanno nessuna lettura di prova. Ognuno ha già un «browse» o una tabella, da cui partire.

## I gruppi, nell'ordine proposto dal piano

1. **OPC-UA**: la lettura dei `node_id` della tabella.
2. **MQTT**: l'ultimo payload per topic, dal browse.
3. **S7 ed EtherNet/IP**.
4. **host, LogicLab, PLX800, Home Assistant**.

## Da decidere nella sessione di plan

- Una rotta per protocollo o una rotta sola con il tipo nel corpo (la guardia
  `ogni_chiamata_dell_ide_ha_la_sua_rotta_sul_dispositivo` vuole la rotta anche sul pannello).
- Come si riusa il bus già in marcia senza aprire due volte la stessa porta o la stessa sessione.
- La colonna larga del nome della variabile (fase 0) e il segno «anteprima» valgono per tutte le tabelle.
