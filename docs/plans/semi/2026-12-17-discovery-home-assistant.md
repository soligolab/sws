# Seme — la discovery MQTT di Home Assistant per le pubblicazioni

> **Seme, non piano.** Quando questo lavoro comincerà, il primo passo è **una sessione di plan approfondita e dedicata**
> per sviscerare ogni dettaglio. Qui ci sono l'idea, le misure e la decisione del maintainer.

## Come è nato

È una delle code del piano [Inverter Solarman](../../archive/2026-11-01-inverter-solarman.md) (02-11-2026). Il seme
delle sorgenti l'ha tenuta fino al 17-12-2026, quando è diventato il piano
[assenza prevista e code dell'inverter](../2026-12-17-assenza-prevista-e-code-inverter.md). Nella sessione di plan del
17-12-2026 il maintainer ha deciso: **la discovery non si fa ora, si fa dopo**. Questo seme la tiene.

## L'idea

Home Assistant trova da solo i sensori che SWS pubblica su MQTT. Oggi va configurato a mano: l'HOWTO 31 dice di
leggere il topic `inverter/<id>/state` con la variabile `inverter.main`, e la disponibilità
`<sorgente>.disponibile` su `inverter/<id>/availability`.

## Misure del 17-12-2026

- `sws-plugin-mqtt` pubblica solo le voci di `pubblica[]` (`PubblicazioneMqtt`, `sws-core/src/project.rs:1215`;
  formato in `FormatoPubblicazione`, riga 1237). Nessun messaggio `homeassistant/.../config`.
- La forma vista dall'analisi del 17-12-2026: un campo `ha_discovery: true` su una pubblicazione JSON. Per ogni foglia
  esce un messaggio retained `homeassistant/sensor/sws_<sorgente>_<foglia>/config`, con `name`, `unique_id`,
  `state_topic`, `value_template`, l'unità, `device_class` e `state_class` presi dall'unità (W, kWh
  `total_increasing`, V, A, °C, %), `availability_topic` dalla disponibilità e il blocco `device`. Nell'IDE: la spunta
  nella sezione PUBBLICAZIONE (`config/sorgenti/MqttPubblicazioni.tsx`) e lo schema.
- Dal piano dell'assenza prevista (fase P5) un valore Incerto si pubblica col suo valore, e solo Bad diventa `null`: di
  notte Home Assistant vede l'ultimo valore dei contatori.

## Cose da decidere nella sessione di plan

- I doppioni: i sensori della discovery si sommano a quelli già configurati a mano su `inverter/<id>/state`.
- La pulizia: quando la spunta si toglie, i messaggi config retained restano nel broker se non si pubblica un retained
  vuoto per ognuno.
- Quali tipi oltre a `sensor` (`binary_sensor` per i bool, nessun comando in scrittura).
- Il collaudo: si prova davvero solo con l'Home Assistant del maintainer. Il broker finto dei test copre solo i
  messaggi.
