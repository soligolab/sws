# Il socket dello schermo remoto dopo il logout dal cloud — seme

> **Stato: seme — decisione.** Nato il 18-12-2026, dai punti aperti delle fasi L1 e L2 del piano
> [link remoto al sinottico](../2026-12-17-link-remoto-al-sinottico.md). Scritto nella fase D7.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

## Il contesto

- Il viewer apre due socket vivi sul pannello: `/ws/tags` (valori e scritture) e `/ws/alarms`.
- **Da fuori con un utente del pannello il problema è chiuso.** Nella revisione della fase L1 (18-12-2026) è nata
  `GuardiaDaFuori` (`router.rs`): ogni 2 s (`INTERVALLO_GUARDIA_DA_FUORI`) il socket rilegge la sessione e la spunta
  «Accesso remoto», e chiude con il codice `4403` quando la spunta è tolta o la sessione è finita. Ogni scrittura
  rilegge la spunta prima di scrivere. Vale anche per l'utente del pannello entrato dal link (`/open/<pannello>`),
  perché il gateway mette il suo token nella richiesta.
- **Resta aperto l'utente cloud dello schermo remoto** (fase L2). Non ha una sessione del pannello:
  `GuardiaDaFuori::per_il_socket` non lo controlla (`!da.dal_cloud`), e le scritture vanno come `cloud:<email>` con il
  ruolo dell'apertura. Il gateway ricontrolla la sessione cloud a **ogni richiesta HTTP** (`schermo.rs`,
  `chi_adesso`), ma un socket già aperto attraverso il tunnel non è una richiesta nuova.
- Quindi, dopo il logout dal cloud, la scadenza della sessione cloud, un ruolo ridotto nell'azienda o l'uscita
  dall'azienda, un socket già aperto continua a mandare i valori e accetta scritture con il ruolo dell'apertura,
  finché il browser non lo chiude. Il manuale lo dice (capitolo 09, avviso sotto «Lo schermo remoto»).

## La cura che si vede

- Il gateway tiene l'elenco dei socket dello schermo aperti, per sessione cloud. Alla fine della sessione (logout,
  scadenza, ruolo cambiato, pannello spostato) li chiude.
- Oppure il gateway manda al pannello, con la firma, un rinnovo periodico dell'identità; il pannello chiude il socket
  quando il rinnovo non arriva più.

## Da decidere

- Se il rischio vale il lavoro: la sessione cloud dura ore, e chi chiude il browser chiude anche il socket.
- Quale delle due cure, o un'altra. Con la prima: dove il gateway sente il logout e il cambio di ruolo.
