# I valori `datetime` nei widget, in ora locale (seme, 01-12-2026)

> **Seme — decisione.** Quando questo lavoro comincia, il primo passo è una sessione di plan dedicata e approfondita,
> che definisce ogni dettaglio. Il testo qui sotto è l'idea e le misure del giorno, non il progetto.

## L'idea

Nella fase 2a di LogicLab (01-12-2026) il maintainer ha deciso che le date del PLC (DATE, DATE_AND_TIME, LDATE,
LDATE_AND_TIME, ore di orologio senza fuso) si leggono come **ora locale del pannello**: `DT#2026-12-01-12:34:56`
diventa l'istante giusto (11:34:56 UTC d'inverno), così storico, allarmi e confronti con l'ora attuale sono corretti.

Però oggi **i widget mostrano un `datetime` in UTC**, sul web e su LVGL: il formato `{value:datetime}` dà 11:34:56,
non le 12:34:56 che si leggono in LogicLab. Il maintainer ha scelto l'istante giusto e questo seme per la
visualizzazione.

## Le misure di oggi

- `formattaIstante` in `sws-editor/src/canvas/SvgCanvas.tsx` scrive l'istante in UTC, apposta: «il pannello LVGL non
  linka una libreria di fusi orari, e mostrare un'ora locale nel browser e una UTC sul vetro sarebbe la stessa
  divergenza»; il gemello è in `sws-lvgl-viewer` (`format_value`), con i casi condivisi della fixture dei formati.
- Il runtime conosce il fuso del pannello: `chrono::Local` legge `/etc/localtime`, che nel container riempie
  `Timezone=local` del quadlet (lo usano già il cron e i report, `sws-web/src/cron.rs`).
- Vale per tutte le sorgenti con un `datetime`, non solo per LogicLab.

## Le domande per la sessione di plan

1. Da dove prende il fuso il viewer: dal pannello (il runtime lo dice al viewer) o dal browser; e cosa vede un
   browser remoto in un altro fuso.
2. Come lo applica LVGL senza una libreria di fusi: lo scostamento corrente mandato dal runtime, e il cambio
   dell'ora legale.
3. Se il formato `{value:datetime}` resta UTC e nasce un formato locale, o se cambia il default (compatibilità con i
   progetti, CasaDomotica compresa).
