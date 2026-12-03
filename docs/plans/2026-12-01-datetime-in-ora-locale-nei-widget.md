# Le ore nelle pagine in ora del pannello: i `datetime` nei widget, il viewer LVGL (piano, 03-12-2026)

> **Stato: fatto, da collaudare** (03-12-2026, ramo `feat/panel-local-time`, in `main` senza dev: la scelta del
> maintainer, «non fare build»). Prima: **pronto** (03-12-2026). Nato come seme il 01-12-2026, durante la fase 2a di LogicLab. Sessione di plan del
> 03-12-2026 (maintainer, «una sessione di plan su un seme», poi «Datetime in ora locale»). Le quattro decisioni sono
> prese, tutte sulla proposta (tabella in fondo). Primo passo del ramo: la misura del punto 3 sul TC620, col sì per
> ssh.

## L'idea (dal seme del 01-12-2026)

Nella fase 2a di LogicLab il maintainer ha deciso che le date del PLC (DATE, DATE_AND_TIME, LDATE, LDATE_AND_TIME, ore
di orologio senza fuso) si leggono come **ora locale del pannello**: `DT#2026-12-01-12:34:56` diventa l'istante giusto
(11:34:56 UTC d'inverno), così storico, allarmi e confronti con l'ora attuale sono corretti.

Però **i widget mostrano un `datetime` in UTC**, sul web e su LVGL: il formato `{value:datetime}` dà 11:34:56, non le
12:34:56 che si leggono in LogicLab.

## Le misure (03-12-2026)

1. **Il formato.** `formattaIstante` in `sws-editor/src/canvas/formatValue.ts` scrive `{value:date}`, `{value:time}` e
   `{value:datetime}` in UTC, con `toISOString`. Il gemello è `formatta_istante` in `sws-lvgl-viewer`
   (`lvgl_render.rs`, riga 2555 circa); i casi condivisi stanno in `tests/fixtures/formattazione-valori.json`. Il
   commento del web dice il motivo: «il pannello LVGL non linka una libreria di fusi orari».
2. **Quel motivo non vale più del tutto.** Il viewer LVGL ha già `trend::ora_locale`, che usa `libc::localtime_r`: la
   libc legge il fuso di sistema, senza librerie in più, e conosce l'ora legale. La usano gli assi dei trend, le ore
   della tabella (`ora_hms`), lo storico allarmi e il registro dei dati.
3. **Il viewer LVGL però non ha il fuso del pannello.** Il quadlet del runtime ha `Timezone=local` (dal 28-09-2026,
   per la finestra degli aggiornamenti e il cron). Il quadlet del viewer (`sws-lvgl-viewer.container`, quadlet 8)
   **no**: il container del viewer è in UTC. Quindi oggi, sul vetro, le ore che il codice chiama «del pannello» sono
   con buona probabilità UTC. **Da verificare sul TC620** (un'ora della tabella o di un trend contro l'orologio), con
   ssh solo col sì del maintainer.
4. **Il web usa il fuso del browser** fuori dal formato: la colonna «ora» della tabella (`toLocaleTimeString`), gli
   assi dei trend, gli allarmi, la discovery di LogicLab (`toLocaleString`). Un browser in un altro fuso vede la sua
   ora. Quindi oggi la stessa pagina mostra fino a tre ore diverse: UTC nel formato, l'ora del browser nella tabella
   web, UTC (probabilmente) nella tabella LVGL.
5. **Il runtime sa il fuso del pannello**: `chrono::Local` per cron e report, e `aggiornamento_finestra::nome_fuso()`
   dà il nome IANA (`Europe/Rome`) da `TZ`, da `/etc/localtime` o da `/etc/timezone`.
6. **Chi usa il formato oggi: nessuno.** Zero `{value:datetime}`, `{value:date}` o `{value:time}` nei template, in
   CasaDomotica (copia del 28-11) e nella demo del PLX800. Cambiare il comportamento del formato non chiede di
   adeguare nessun progetto.

## Cosa si fa (la proposta, da confermare con le decisioni qui sotto)

1. **Il viewer LVGL prende il fuso del pannello**: `Timezone=local` nel suo quadlet (quadlet 8 → 9,
   `check_quadlet.sh --aggiorna`). Arriva coi pannelli che si aggiornano (`--solo-unita` riscrive le unità). Da quel
   momento `ora_locale` dà davvero l'ora del pannello, ora legale compresa.
2. **Il formato in ora del pannello**: `{value:date}`, `{value:time}` e `{value:datetime}` usano l'ora del pannello;
   nascono `{value:date_utc}`, `{value:time_utc}` e `{value:datetime_utc}` per chi vuole UTC. Sul pannello con
   `ora_locale`; sul web con `Intl.DateTimeFormat` e il nome IANA del pannello.
3. **Il web prende il fuso del pannello dal runtime**: il nome IANA (punto 5 delle misure) in una risposta che il
   viewer legge già all'avvio; il browser lo applica con `Intl`, che conosce l'ora legale di ogni fuso. Senza il nome
   (un runtime vecchio, un fuso che non si riconosce) si usa il fuso del browser, come oggi.
4. **Le altre ore della pagina** (tabella, trend, allarmi) usano lo stesso fuso del formato: secondo la decisione 2.
5. **La fixture** dei casi condivisi prende un fuso fisso (`Europe/Rome`) e i casi d'inverno e d'estate, sui due
   motori.
6. **Manuale** (capitolo dei formati), `CHANGELOG.md`, `NOVITA.yaml` (con un avviso di compatibilità per chi usava il
   formato, anche se oggi non risulta nessuno).

## Le decisioni del maintainer (03-12-2026)

Tutte e quattro sulla proposta.

| | Domanda | Decisione |
|---|---|---|
| 1 | Il fuso di una pagina: quello del **pannello** o quello del **browser** che la guarda? | **Del pannello**, ovunque: è l'ora dell'impianto, quella del PLC, del cron e dei report. Un browser remoto in un altro fuso vede l'ora dell'impianto, come sul vetro. |
| 2 | Quali ore: solo il **formato** `{value:…}`, o **tutte le ore delle pagine** (tabelle, trend, allarmi)? | **Tutte le ore delle pagine del viewer**, sui due motori: una pagina con due fusi diversi è peggio del problema di partenza. Le pagine dell'IDE (Datastore, registri) restano col fuso del browser: fuori da questo piano. |
| 3 | Il formato `{value:datetime}`: **cambia** e nasce `_utc`, o **resta UTC** e nasce un formato locale? | **Cambia**, con `{value:datetime_utc}` per chi vuole UTC: nessun progetto lo usa oggi (misura 6), e «l'ora» per chi guarda è quella locale. |
| 4 | Se il fuso del pannello non si sa (runtime vecchio, fuso non riconosciuto) | **Il fuso del browser** sul web e la libc del viewer su LVGL (cioè UTC senza `Timezone=local`), senza avvisi. |

## Verifica

- `vitest` e `cargo test` sui casi condivisi, d'inverno e d'estate, con un fuso fisso.
- Sul TC620: prima del lavoro, la misura del punto 3 (il viewer è in UTC?); dopo, l'ora di un `{value:datetime}`,
  della tabella e di un trend uguale all'orologio del pannello, sul vetro e nel browser.
- Un browser con un altro fuso (`TZ` di Chromium in Playwright) che guarda la pagina: vede l'ora del pannello.
- `check_quadlet.sh` verde col quadlet 9 del viewer.

## Com'è andata (03-12-2026, sessione su `ufficio`)

- **La misura sul TC620 non si è fatta**: serviva ssh, e il sì non c'era. Il quadlet nuovo corregge il viewer in ogni
  caso; la misura passa al collaudo (prima e dopo l'aggiornamento).
- **Il fuso nel runtime**: `/api/system` (anche la versione per il viewer) porta `panel_time_zone` (il nome IANA, da
  `aggiornamento_finestra::nome_fuso`) e **`panel_utc_offset_min`**, lo scostamento di adesso. Lo scostamento non era
  nel piano: serve quando podman copia `/etc/localtime` invece di collegarlo e il nome si perde; allora il web usa uno
  scostamento fisso invece del fuso del browser. Senza nessuno dei due, il fuso del browser (decisione 4).
- **Il web**: `canvas/panelTime.ts` (parti dell'istante con `Intl`, ritorno dall'ora del pannello all'istante per i
  campi del trend allargato, `toLocale…String` col fuso). Lo usano il formato, «Data e ora» (`componentiDi`), gli assi
  dei trend, i campi del trend allargato, la colonna «ora» della tabella, le ore degli allarmi e del registro dati. Il
  viewer legge il fuso prima della prima pagina; l'IDE quando legge `/api/system` per gli utenti.
- **LVGL**: `formatta_istante` sposta l'istante di `tm_gmtoff` (libc) prima di scriverlo; le altre ore usavano già
  `ora_locale` e `chrono::Local`, che col quadlet nuovo diventano l'ora del pannello. Il quadlet del viewer è passato a
  9, e anche quello del runtime: la guardia vuole i due numeri uguali.
- **La fixture**: i casi di prima sono passati a `_utc` (stesso risultato); tre casi nuovi nell'ora del pannello
  (`fuso: Europe/Rome` per il web, `scostamento_min` per LVGL, che nei test non può cambiare il fuso del processo).
- **Da collaudare** (sulla prossima dev): sul TC620 prima e dopo l'aggiornamento, l'ora di «Data e ora», di un trend e
  di una tabella contro l'orologio di PixsysOS; un browser in un altro fuso; un `{value:datetime}` e un
  `{value:datetime_utc}` sulla stessa pagina, web e LVGL.
