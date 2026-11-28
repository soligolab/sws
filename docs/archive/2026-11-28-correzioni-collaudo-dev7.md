# Le correzioni del collaudo della 2.28.0-dev.7 sul TC620 (28-11-2026)

Ramo `fix/collaudo-dev7` da `main`. Esce come `2.28.0-dev.8`. Il maintainer: «Correggi tutto e nuova build».

## Il collaudo che le ha trovate

TC620 di casa (`pixsys@tc620-a-p3-c6-07aff9.local`), dalla 2.27.0 alla dev.7 sul canale Sviluppo. Test 1-5
passati (aggiornamento con la base scaricata una volta, partenza, tendine, blocco tolto, versione fissata e ritorno
al canale). Test 6 (il Bad di default) non passato. Test 7-9 rimandati alla dev.8.

## Le anomalie

1. **Il cambio di canale aggiorna subito, ma la conferma non lo dice chiaro.** Il testo è condizionale («se il
   canale ha una versione più alta…»), non nomina la versione e mette la frase importante a metà.
   Correzione: `GET /api/update/versions` dice anche, per ogni canale, la versione della sua etichetta mobile e se
   la scelta installa subito (`channels`). La conferma comincia con «Il canale Sviluppo ha la 2.28.0-dev.7: il
   pannello la installa adesso». Con un pannello più vecchio resta il testo di prima.
2. **Un falso «Aggiornamento non riuscito» dopo «Fissa una versione…» sulla versione che gira.** `decidi()`
   (`aggiornamento_esito.rs`) legge «gira ancora `da`» come un ritorno indietro; con `a == da` non si può
   distinguere. Correzione: con `a == da` niente esito, come per una richiesta senza riavvio. L'avviso arrivava
   sullo schermo del pannello e sui canali del progetto.
3. **Il «?» lontano dalle lettere** su un testo con `text_wrap` allineato a destra (Clima, Lavanderia ed Esterno
   nord): andava nell'angolo del riquadro largo 336 px. Correzione, web e LVGL insieme: su un testo con
   `text_wrap` di una riga il segno va nell'angolo in alto a sinistra delle lettere stimate (ancoraggio e
   `text_valign`); su un testo più lungo di una riga resta nell'angolo del riquadro.
4. **I faceplate non mostrano mai il Bad.** Il segno guarda solo il campo `tag`, e un faceplate legge i tag dai
   suoi parametri di tipo `tag`. Luci (Mansarda, stampante 3D «Spenta» con un valore Bad), termostato Studio (0.0 °C
   come un valore buono). Decisione del maintainer (28-11-2026, la proposta della sessione): **il faceplate intero
   diventa grigio con il «?» quando un suo parametro di tipo `tag` è Bad; prende il pallino giallo quando uno è
   Uncertain** (non un tag mai ricevuto). Si spegne con `bad_value_style: none`; `quality_dot: false` spegne il
   pallino. Un faceplate con il suo `tag` di stato usa quello, come oggi. Web e LVGL insieme.

Non è un'anomalia: il pallino che manca sulle scritte di Clima. Il progetto ha `quality_dot: false` su quelle
scritte; il «?» c'è.

## Compatibilità con CasaDomotica

Nessuna chiave cambia. Cambia l'aspetto: i faceplate con un parametro Bad diventano grigi con il «?» (Luci,
termostato Studio, i serramenti dei dispositivi spenti). È lo scopo della correzione; dove non lo si vuole, si mette
`bad_value_style: none` sul faceplate (voce 4 del collaudo dev.7).

## Verifica

Definition of done di `CLAUDE.md`; test nuovi per `decidi` con `a == da`, per la scelta dei tag di un faceplate e
per la posizione del segno (web e LVGL). Collaudo della dev.8 sul TC620: test 6-9 della dev.7 e le anomalie 1-4.
