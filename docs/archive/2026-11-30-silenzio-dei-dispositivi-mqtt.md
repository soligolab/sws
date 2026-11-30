# Il silenzio di un dispositivo MQTT — piano superato

> Nato e chiuso il 30-11-2026. **Stato: SUPERATO.** Il codice è stato scritto e i test Rust erano verdi, ma la
> premessa era falsa: il ramo `feat/mqtt-device-silence` è stato eliminato senza merge, per scelta del maintainer
> («Abbandonarlo»). Il codice non è conservato: se il bisogno torna, si riparte da questo documento.

## La premessa, e perché era falsa

- La richiesta per la presa della TV del soggiorno in CasaDomotica (`presa.TelevisioneSoggiorno`, NEO NAS-WR01B dietro
  Zigbee2MQTT) diceva: «`zigbee2mqtt/presa.TelevisioneSoggiorno/availability` NON esiste: in zigbee2mqtt la
  disponibilità per dispositivo è disattivata».
- Su questa base è nato il piano: un tempo massimo di silenzio per dispositivo (`max_silence_s`), per dire «non
  risponde» senza un topic di disponibilità.
- La stessa sera, una lettura del broker (`zigbee2mqtt/+/availability`, solo sottoscrizione) ha trovato il topic,
  conservato, con `{"state":"online"}`, per la presa della TV e per altri 18 dispositivi. La disponibilità per
  dispositivo è accesa in Zigbee2MQTT, e la sezione DISPOSITIVI di CasaDomotica era già giusta.

**La lezione:** prima di costruire su un fatto del broker, leggere il broker. Bastavano 8 secondi di sottoscrizione.

## Cosa era stato fatto (non in `main`)

1. `sws_core::DispositivoMqtt`: `disponibilita` facoltativa, `max_silence_s` nuovo.
2. `sws-plugin-mqtt/src/devices.rs`: vivo = topic vivo (se c'è) **e** silenzio sotto il limite (se c'è); il conto
   partiva col collegamento, così un riavvio non dava un falso allarme; oltre il limite, righe del dispositivo `Bad`.
3. Validatore: avviso per un dispositivo senza topic e senza silenzio.
4. IDE: impostazione pronta «Solo silenzio» (4500 s: una presa Zigbee spenta manda un messaggio fino a ogni ora) e la
   colonna «Silenzio max (s)».

## Cosa resta del lavoro

- **Manuale** (`06_protocols.md`): la sezione «I dispositivi dietro lo stesso broker», che mancava (il testo diceva
  ancora «in SWS arriverà dopo»).
- **CasaDomotica**: lo script `zigbee_plugs` (potenza effettiva, accesa, kWh di oggi, reporting perso) e la TV in sola
  lettura. Non dipendono dal silenzio.

## Quando il bisogno potrebbe tornare

Un dispositivo che davvero non ha un topic di disponibilità: Tasmota senza LWT, un sensore fatto in casa, un servizio
che pubblica e basta. Allora si riparte da qui, con una sessione di plan.
