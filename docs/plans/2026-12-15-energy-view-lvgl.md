# `energy_view` su LVGL (piano breve, 15-12-2026)

> **Piano approvato dal maintainer il 15-12-2026**, sessione sul portatile. Stato: **verifica** (codice fatto il 15-12-2026, manca il collaudo sul dispositivo), ramo
> `feat/energy-view-lvgl`, dopo il piano [trend: marker e menù delle tracce](2026-12-15-trend-marker-e-menu-tracce.md).
> È la parte LVGL della fase 3 del [piano energia](2026-11-01-gestione-energia.md), e il punto 3 della sessione A nel
> piano [lavoro in due sessioni](2026-12-13-lavoro-in-due-sessioni.md).

## Le decisioni del maintainer (15-12-2026)

| Domanda | Decisione |
|---|---|
| `energy_view` LVGL, parti | testata, riquadri, barre, ripartizione; il flusso no (aspetta il suo seme) |
| `energy_view` LVGL, parità | modello comune con fixture, disegno separato |
| `energy_view` LVGL, tocco | come sul web; il tocco su una barra fissa il suo valore fino al tocco dopo |

## Le misure e le scelte

Le misure: `EnergyView.tsx` 322 righe, geometria solo CSS flex; `energyViewModel.ts` 174 righe; nessun fixture comune;
4 rotte `GET /api/energy/*` leggibili senza token come `/api/history/*`; su LVGL il modello legge i 5 campi e non
disegna (`model.rs:357-370`). Stima: 1.100-1.400 righe coi test.

Le scelte di default della sessione (si scrivono nel piano, il maintainer le può cambiare):

- **Un canvas solo** (tiny-skia più etichette `trend::Testo`), come trend e barre. File nuovo `energia.rs`; `barre.rs`
  e `bar_layout.rs` non si toccano (area di A).
- **La configurazione** (nomi, gruppi) viene da `GET /api/project` → `sws_core::project::EnergyConfig`, come
  `fetch_definizioni` (`client.rs:1081`).
- **Il polling**: 4 richieste ogni 60 s solo sul periodo corrente, più la sveglia a ogni tocco; modello `TrendFeed`
  con `Notify` e stop su `strong_count` (`client.rs:1498-1637`).
- **I numeri** seguono la regola LVGL (punto, senza separatore): divergenza già dichiarata (`lvgl_render.rs:2582`).
- **Sotto 560 px** le barre stanno sopra e la ripartizione sotto, come sul web. La ripartizione scorre col dito
  (modello `tabella.rs`).
- **Niente** flusso, tutto schermo, torta. La discesa nei gruppi passa dalle righe della ripartizione e dal percorso;
  il tocco su una barra fissa il valore.

Le fasi:

- **E1 — modello comune.** `sws-core/src/energy_view_model.rs`, gemello di `energyViewModel.ts`: periodi con
  `chrono::Local`, `bars_of`, `scale_max`, `breakdown_rows`, `kwh_text`, `power_text`, `pct_text`. Fixture
  `tests/fixtures/energy-view-model.json`, letto da vitest e da `cargo test`, con i giorni di 23 e 25 ore
  (`TZ=Europe/Rome`). I nomi dei mesi da `sws_core::data_ora::formatta`.
- **E2 — dati.** `spawn_energy_poller` in `client.rs` e la lettura della configurazione.
- **E3 — disegno fermo.** `energia.rs`: testata, riquadri, barre impilate col contorno tratteggiato del periodo
  precedente, ripartizione. `render_energy_view` e `LiveKind::Energia` in `lvgl_render.rs`, sul modello di
  `render_bar_chart` (`lvgl_render.rs:7551-7792`). Istantanee web e LVGL in `sws/tmp/energy-lvgl/`.
- **E4 — tocco.** Giorno/Mese/Anno, ◀ ▶ (triangoli disegnati, come `trend.rs:2507-2600`), «Oggi», percorso, righe,
  valore fissato sulla barra, scorrimento della ripartizione. Pulsanti con `gesture::button_side`.
- **E5 — guardie e prove.** `WEB_ONLY = set()` in `check_demo_templates.sh`; `energy_view` in `SUPPORTED_TYPES`
  (`lvgl_render.rs:70`) e `LVGL_SUPPORTED_TYPES` (`LeftPanel.tsx:1190`); `o_energy` nel gemello `demo-items-lvgl`; il
  passo 9 della sezione «Energy ▸ The object «Energy»» del README del validatore e il commento di `v_p11`;
  `docs/manual/05_widget_reference.md`; voci EL-1…EL-n in `COLLAUDI_IN_SOSPESO.md`; `CHANGELOG.md`, `NOVITA.yaml`;
  il piano energia dice la fase 3 LVGL fatta. CasaDomotica: niente da adeguare (la pagina Energy compare anche su LVGL).

## Verifica

1. La definition of done: `cargo check`, `pnpm build`, `./scripts/check_static.sh`, `cargo test`,
   `pnpm exec vitest run`.
2. Il fixture del modello verde su web e Rust; istantanee affiancate di `v_p11` (820×590 e 400×544).
3. `check_demo_templates.sh`, `check_lvgl_types.sh`, `check_lvgl_parity.sh` verdi.
4. La conferma del maintainer sul dispositivo: voci EL in `docs/COLLAUDI_IN_SOSPESO.md`, con `/test-changes`.

## Come è andata (15-12-2026)

Le cinque fasi sono fatte nello stesso giorno. Le differenze dal piano:

- **I periodi senza `chrono` in `sws-core`.** Il modello comune lavora su date civili (`Civil`: anno, mese, giorno).
  Il passaggio a millisecondi lo fa il viewer con `mktime` (`energia::ms_di`), che conosce l'ora legale. Il fixture
  non ha quindi i giorni di 23 e 25 ore: quelli li copre il calendario del runtime (`energy/calendar.rs`).
- **Nessuno sfondo e nessuna cornice**, come sul web: la pagina traspare. I riquadri hanno il bordo `#334155`.
- **I pulsanti sono alti 36 px** (`energia::LATO`), non `gesture::button_side`: è l'altezza delle righe della
  ripartizione, e la testata sta in due righe anche nell'oggetto stretto.
- **Il tocco su una barra** fissa il valore e non scende di periodo (decisione del maintainer). Il manuale e il
  README del validatore lo dicono.
- **A ogni cambio di periodo o di nodo i dati vecchi spariscono** fino alla risposta nuova: un
  titolo nuovo sopra barre vecchie sarebbe un dato sbagliato mostrato come buono.
- **Le istantanee** sono quattro, solo LVGL, in `sws/tmp/energy-lvgl/` (pagina, barra fissata, gruppo Room, mese
  prima). Il confronto affiancato col web non è stato fatto: resta al collaudo (EL-1).

Restano: il collaudo sul dispositivo (EL-1…EL-7), e il flusso, che aspetta il seme
`2026-12-06-flusso-energia-stili-e-simbolo`.
