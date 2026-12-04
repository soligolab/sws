# I residui dello spegnimento e dello storico (28-11-2026)

Seme nato chiudendo il piano [il SIGKILL allo stop](../../archive/2026-11-28-sigkill-allo-stop.md), collaudato sul
TC620 il 28-11-2026 con la `2.28.0-dev.9`: l'uscita in 26 ms, lo storico su cambio, `/api/system` in 0,13 s. Restano
cinque punti brevi, nessuno urgente.

1. **L'IDE non torna allo stato normale a fine aggiornamento.** Dopo «Update now», con la pagina sempre aperta,
   arriva «✅ Update completed», ma resta anche «Update to ? started: the runtime is restarting» e il menù del canale
   resta nascosto finché non si ricarica la pagina. In `boot/AggiornamentoRuntime.tsx` lo stato `avviato` torna falso
   solo a un nuovo montaggio; il «?» è `stato.disponibile` che a quel punto è vuoto. Visto il 28-11 alle 23:05.
2. **Un plurale ancora sbagliato**: «Confirming removes 1 old images (the previous one stays)», nella sezione «After
   the update». Gli altri due («1 version», «1 image removed») sono corretti nella dev.9.
3. **I tag dell'inverter hanno un campione con un timestamp vicino al 1970** (misurato sul vecchio storico del TC620,
   copia in `tmp/test-changes/2026-11-28/storico-tc620-prima-ripartenza-20261128.tar` su `ufficio`): da capire se lo
   scrive la sorgente Modbus `inverter-zcs` o il registratore, e se succede ancora col database nuovo. **Chiarito il
   29-11-2026**: era il seme «mai ricevuto» dei tag (timestamp 0) che il registratore su disco scriveva; nei trend dava
   una rampa da 0. Corretto nel ramo `fix/collaudo-2911` (non si scrive, e l'àncora non lo ripete).
4. **I commenti del codice** che rimandano a `docs/plans/2026-11-28-sigkill-allo-stop.md` (sws-historian, sws-web,
   sws-runtime, `sorgenteHost.ts`): il piano è in `docs/archive/`. **Fatto il 29-11-2026** nel ramo
   `feat/kpi-media-pesata`, insieme ai rimandi dei piani dell'immagine base e della versione fissata.
5. **Il deploy di CasaDomotica (TC620_Verticale)** porta sul pannello `history_min_interval_ms: 60000` sui tag
   `host.*` (già nel progetto sul cloud): fino ad allora CPU, RAM, rete e temperature si scrivono ogni 2 s. **Fatto il
   29-11-2026** alle 08:18, dal cloud, senza sostituire gli utenti del pannello: 22 tag host a 60 s sul TC620.

Quando questo lavoro comincia, il primo passo è una sessione di plan dedicata e approfondita per definirne ogni
dettaglio.
