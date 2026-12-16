# Versioni e rilasci

> Testo spostato da `CLAUDE.md`, che ne tiene il riassunto e vale come quello.

## Si tagga quando si costruisce (2026-10-21)

Un tag di versione senza immagine **perde le sue note di rilascio, per sempre**. Le voci di
`NOVITA.yaml` non si leggono dal file: viaggiano come etichette dentro l'immagine, e il pannello le
raccoglie dalle immagini delle versioni che sta per attraversare (`versioni_dopo` in
`sws-web/src/aggiornamento.rs`, che legge i tag del **registry**). Una versione taggata in git e mai
costruita non è dentro nessuna immagine: le sue voci non le vedrà nessuno.

Successo il 21-10-2026 con 2.16.0 e 2.16.1, taggate e mai costruite. L'avviso sul cambio di porte
8443→7443 — il più importante della giornata — stava nel blocco 2.16.1, ed è rimasto irraggiungibile
finché non è stato riportato in avanti a mano.

Quindi: **il tag si crea quando si costruisce l'immagine, non quando si decide il numero.** E se una
versione resta senza immagine, le sue voci di `NOVITA.yaml` vanno riportate nel blocco successivo
prima del rilascio. Vale anche al contrario: una voce aggiunta a un blocco **dopo** che quella
immagine è stata costruita non è nella sua etichetta, quindi non è vera — va spostata avanti.

## Dev, rc e release (regola del maintainer, 2026-11-22)

Le **rc** servono solo a finalizzare una release: correzioni e prestazioni, col profilo Rust pieno, e
sono quelle che si collaudano. Il lavoro nuovo esce come **dev** (`X.Y.Z-dev.N`) da `main`. Parole del
maintainer: «le rc dovrebbero essere finalizzate alla release, quindi solo bugfix, noi ora le usiamo
come dev». Il come sta in `docs/HOWTO.md` §19 e nel piano
[`docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md`](../plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md).

**La 2.26 non è mai uscita** (decisione del maintainer, 24-11-2026: «la 26 rc30 sia l'ultima e ora lavoriamo solo
alla 27, non esisterà una versione ufficiale 2.26.0»). Si è fermata alla `2.26.0-rc.30`; il ramo `release/2.26` è
stato eliminato dopo aver verificato che tutte le sue correzioni erano in `main`; la sua sezione del `CHANGELOG.md` e
il suo blocco di `NOVITA.yaml` sono passati alla 2.27.0. Oggi non c'è nessun ramo di release: si lavora solo in
`main`, come dev, fino alla prossima stabilizzazione.

**Prima di una release stabile, la skill `/cra-vulnerabilita` è obbligatoria** (regola del maintainer, 06-12-2026).
Si lancia sull'ultima rc, prima di scrivere la versione vera: le falle note che ci toccano si correggono prima del
rilascio ufficiale, non dopo. Una falla che ci tocca e non si corregge in tempo vuole una decisione scritta del
maintainer nel report. Parole del maintainer: «usare questa skill di tanto in tanto e obbligatorio prima di una
release stabile così da correggere falle note prima del rilascio ufficiale». **Di tanto in tanto** vuol dire: a ogni
rc, e quando una sessione chiude una serie di dev, sull'ultimo tag costruito. I database crescono: un tag già
controllato può avere falle nuove.
