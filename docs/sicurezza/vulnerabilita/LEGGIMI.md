# Le vulnerabilità note dei rilasci — indice

> Un report **interno** per tag, scritto dalla skill `cra-vulnerabilita` (`.claude/skills/cra-vulnerabilita/`). Serve
> all'Allegato I, parte II, del CRA: sapere quali falle note ha un rilascio già uscito, quali toccano SWS, cosa si fa.
> Un report si aggiorna quando si rifà la scansione dello stesso tag: i database crescono.
>
> Interni come la valutazione dei rischi: non si pubblicano finché nominano una falla che ci tocca e non è corretta.

| Tag | Ultima scansione | Ci toccano | Da capire | KEV | Piano |
|---|---|---|---|---|---|
| 2.28.0-dev.37 (solo scansione, senza report) | 08-12-2026 | `serde_json` (corretto nella dev.38) | immagine: 0 avvisi con correzione | nessuno | nel piano della dev.31 |
| [2.28.0-dev.31](2.28.0-dev.31.md) | 06-12-2026 | 0 | 3 punti (MQTT TLS con CA, `rsa`, immagine base) | nessuno | [2026-12-06-cra-vulnerabilita-2.28.0-dev.31](../../archive/2026-12-06-cra-vulnerabilita-2.28.0-dev.31.md) |
