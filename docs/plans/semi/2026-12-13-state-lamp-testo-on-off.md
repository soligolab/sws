# Seme — lo `state_lamp` con un tag di testo «ON»/«OFF» e le voci `true`/`false`

**Seme, non piano d'esecuzione.** Nato il 13-12-2026 dal collaudo della 2.28.0-dev.49 sul TC620 (test 15).
**Quando si comincia questo lavoro, il primo passo è una sessione di plan approfondita per sviscerarne tutti i
dettagli.**

## Cosa si è visto

CasaDomotica, pagina Garage, le tre luci `garage_luce_1_stato`, `garage_luce_2_stato`, `garage_luce_3_stato`
(`state_lamp`). Il confronto fra il viewer web e l'istantanea LVGL, con i dati veri del pannello:

- i tag `garage.light_1/2/3` vengono dalla sorgente MQTT della casa e mandano il **testo** «ON» o «OFF»
  (`/api/tags/garage.light_1` → `{"value":"ON","quality":"Good"}`);
- le voci dell'oggetto hanno `value: true` («ACCESA», `#facc15`) e `value: false` («SPENTA», `#475569`);
- quindi nessuna voce corrisponde, né per la luce accesa né per quella spenta;
- sul web i tre pallini sono **bianchi**, su LVGL sono **scuri**, anche quello della luce spenta (`light_3` = «OFF»).

Il maintainer, 13-12-2026, alla domanda «nel prodotto, in CasaDomotica o in un seme?»: in un seme, per dopo.

## Cosa c'è nel codice (13-12-2026)

- Il confronto è lo stesso sui due motori: `matchTextListEntry` in `sws-editor/src/canvas/textList.ts` e
  `match_text_list_entry` in `sws-runtime/crates/sws-lvgl-viewer/src/lvgl_render.rs:2901`. Una voce senza
  `value_min`/`value_max` corrisponde quando `String(e.value) === String(liveVal)`: «true» non è «ON».
- Sul web, senza voce il pallino è `var(--brand-surface-2, #334155)` (`SvgCanvas.tsx`, ramo `state_lamp`), cioè scuro.
  Il bianco visto sul web quindi **non** viene da questo ramo: la causa va trovata prima di tutto (un valore che il
  viewer web riceve diverso da quello dell'API? un altro oggetto sopra?).
- Il testo «ON»/«OFF» è il formato comune di MQTT, Tasmota e Home Assistant.

## Le opzioni che si vedono

1. **Nel prodotto**: una voce `true`/`false` accetta anche «ON»/«OFF» (e forse «1»/«0», «true»/«false»), sui due
   motori, con un caso nel fixture condiviso. Tocca anche `text_list` e i simboli con stato, che usano lo stesso
   confronto. CasaDomotica non cambia.
2. **Nel progetto**: le voci delle tre luci diventano «ON»/«OFF». Il prodotto resta com'è.
3. In tutti e due i casi: senza voce, i due motori devono disegnare lo stesso colore di ripiego.

Prima di scegliere: contare nei template e in CasaDomotica quanti oggetti hanno voci booleane su tag di testo.
