# La guardia delle rotte pre-auth non legge `schermo_dal_gateway()` — seme

> **Stato: seme — decisione.** Nato il 18-12-2026, da chi ha implementato e dal revisore della fase L3 del piano
> [link remoto al sinottico](../2026-12-17-link-remoto-al-sinottico.md). Scritto nella fase D7.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

## Il contesto

- `scripts/check_rotte_preauth.sh` controlla che i gruppi aperti dei router contengano solo le rotte dichiarate.
  Dalla fase L3 legge anche `gateway_aperto` e `tunnel_aperto` del gateway (punto 6 della guardia).
- Sul **pannello** c'è un altro gruppo senza `require_auth`: `schermo_dal_gateway()` in `router.rs`, con
  `/schermo`, `/schermo/` e `/schermo/*resto` verso `schermo::dal_gateway`. Lo protegge la firma del gateway
  (`x-sws-dal-gateway`), che l'handler verifica. È montato in due punti: `open.merge(schermo_dal_gateway())` nel
  router completo e `.merge(schermo_dal_gateway())` nella porta di gestione (`deploy_only_app`).
- La guardia non legge questa funzione. Una rotta aggiunta lì per distrazione sarebbe pre-auth senza che nessuna
  guardia lo dica.

## La cura che si vede

- Un punto 7 della guardia: legge il corpo di `fn schermo_dal_gateway()` e pretende solo le tre rotte dichiarate,
  tutte verso `crate::schermo::dal_gateway`.
- Forse anche un controllo che `dal_gateway` verifichi la firma prima di tutto (come il punto 5 fa per
  `registrazione_aperta`).

## Da decidere

- Solo il nome delle rotte, o anche la verifica della firma dentro l'handler.
