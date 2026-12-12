# Il pannello lento sui grafici (piano, 12-12-2026)

## Origine

Il maintainer, 12-12-2026: «Ieri sera il tc620 era particolarmente lento, in particolare sui grafici, prima di
aggiornare fai una verifica di cosa succede». Poi: «Credo sia il pop up del grafico a partire dalla pagina Energy».
Il browser del pannello era sulla vista estesa (il popup ⤢) di un trend di 24 ore della pagina Energy di
CasaDomotica.

È un'anomalia che rovina l'uso (regola di `CLAUDE.md`): piano e correzione subito, prima della fase B4 del
[piano dei grafici](2026-12-10-grafici-trend-e-barre.md).

## Le misure sul pannello (TC620, dev.44, sola lettura)

- Il thread principale del processo GPU di Chromium sta al **100 % di un core**, col popup aperto e nessuno che tocca.
- La GPU (Mali T860, driver panfrost) resta a 800 MHz, la frequenza più alta.
- Il renderer usa circa 0,8 core (thread principale 35 %, compositor 20 %). `sws-runtime` usa 0,13 core.
- RAM libera 55-83 MB. Chromium è acceso da 7,6 giorni: il processo GPU ha 215 MB in RAM e 237 MB nello swap.
- Nei log del runtime ci sono solo gli errori dei dispositivi Modbus e MQTT.

La pagina Energy ha 17 gauge, 6 kpi_tile con sparkline di un'ora, 4 tubi con `pipe_flow`, un grafico a barre con 17
serie e due trend di 24 ore con 4 tracce `smooth` ciascuno.

## Il banco locale

Una pagina come Energy (stessi oggetti, stesse misure) in un runtime di prova, e Chromium di Playwright che la apre a
1280×800. Il banco sta in `sws/tmp/bench-trend/` (fuori da git): `bench.cjs` misura la CPU per tipo di processo, le
metriche di Chromium e le chiamate al canvas; `trace.cjs` conta i Paint e i raster dal trace di Chromium.

Lo storico è prima sintetico (un campione ogni 5 s), poi una **copia dello storico di CasaDomotica** (184 MB, circa
6000 campioni per tag nelle ultime 24 ore), copiata dal pannello col sì del maintainer. Le misure sono uguali sulla
dev.44 (quella del pannello) e sulla dev.46.

Le misure sono su un PC x86: il pannello è molte volte più lento, ma i rapporti valgono.

| Caso (storico vero, dev.44) | Paint al secondo | Area dipinta | Raster al secondo | Renderer | Chiamate al canvas |
|---|---|---|---|---|---|
| Pagina | 120 | 123 Mpx/s (1280×800 ogni volta) | 360 | 37 % | 0 in 20 s |
| Popup aperto, fermo | 120 | 123 Mpx/s | 360 | 42 % | 0 in 20 s |
| Pagina, animazioni spente | 26 | 26 Mpx/s | 134 | 24 % | 0 |
| Popup, animazioni ferme sotto il popup | 26 | 26 Mpx/s | 134 | — | 0 |
| Pagina, flusso a scatti (`steps(8)`, tubi non in fase) | 46 | 47 Mpx/s | 175 | — | 0 |
| Popup, il mouse passa sul grafico (18 mosse/s) | — | — | — | **105 %** | **8300 `lineTo` e 4160 `quadraticCurveTo` a mossa** |

## Le cause

1. **Il flusso nei tubi ridisegna tutta la pagina 60 volte al secondo.** L'animazione `sws-flow`
   (`SvgCanvas.tsx:2130`, applicata a `SvgCanvas.tsx:4988`) cambia `stroke-dashoffset`. Questa proprietà non si
   compone sulla GPU: a ogni fotogramma Chromium ridipinge il livello del sinottico, cioè tutta la pagina di 1280×800,
   e il raster va al processo GPU. L'animazione continua anche sotto il popup, che la copre con un nero al 75 %.
   È la causa del 100 % a pannello fermo.
2. **Ogni mossa sul trend ridisegna tutto il grafico.** L'effetto di disegno di `TrendCanvas.tsx` (838-1379) ha fra le
   dipendenze `hoverX`, `pinTs`, `dragStartX` e `dragCurX`. Una mossa del dito o del mouse ridisegna quindi assi,
   griglia, le 4 tracce e le 4 fasce min/max dei secchi: nel popup largo 1100 px sono circa 1040 secchi per traccia.
   Sul pannello il canvas è sulla GPU, e queste migliaia di segmenti vanno al processo GPU a ogni mossa. È la causa
   della lentezza «sui grafici» quando si legge col dito.

Il resto non cambia fra pagina e popup: i dati arrivano 13-20 volte al secondo e ognuno fa un layout e un Paint. Non è
in questo piano.

## La correzione (ramo `fix/pannello-lento-grafici`, da `main`)

### C1 — Il trend disegna lo sfondo una volta

- Lo sfondo sta in un canvas fuori schermo (un `ref`, stesse misure e stesso DPR): assi, griglia, soglie, tracce,
  fasce min/max, eventi d'allarme, legenda e pulsanti disegnati. Si ridisegna solo quando cambia una sua dipendenza
  (dati, misure, stili, vista, tracce nascoste, lingua…).
- Il canvas visibile fa `drawImage` dello sfondo e sopra disegna solo quello che segue il dito: la linea e il riquadro
  della lettura, la finestra fissa, il riquadro di zoom, i marker della vista estesa.
- Durante lo spostamento (`panPreviewMs`) il canvas visibile sposta lo sfondo di `dx` dentro l'area del grafico. Al
  rilascio arrivano i dati nuovi e lo sfondo si ridisegna. Le etichette del tempo restano ferme fino al rilascio. È
  lo stesso modo di LVGL (fase T2 del piano dei grafici).
- Le mosse del puntatore non si uniscono a mano: Chromium consegna già `pointermove` una volta per fotogramma.
- Atteso: a ogni mossa, un `drawImage` e una ventina di comandi, contro circa 12 500 segmenti e 8 riempimenti di oggi.
- Test: un caso in `tests/trendTouch.test.tsx` (o un file nuovo) che conta le chiamate al canvas: una mossa non
  ridisegna le tracce, un dato nuovo sì.

### C2 — Le animazioni della pagina (decisione del maintainer, 12-12-2026: «Pausa + scatti»)

- **Pausa sotto il popup**: con la vista estesa del trend aperta, la radice del sinottico prende un attributo
  (per esempio `data-sws-paused`) e una regola CSS mette `animation-play-state: paused` su `[data-anim]` e
  `[data-blink]`. Misurato: da 120 a 26 Paint al secondo. Gli altri overlay che coprono tutta la pagina si guardano
  nell'implementazione, e prendono la stessa pausa solo se la coprono tutta.
- **Il flusso a scatti, 12 al secondo, tutti i tubi insieme**: `steps(10)` sull'animazione di ogni tubo (un giro di
  0,8 s), e la fase di ogni tubo allineata all'orologio della pagina quando parte o cambia verso (`syncFlowPhase`,
  un `animation-delay` negativo). Senza l'allineamento, i tubi che cambiano verso ripartono fuori fase, e ognuno fa i
  suoi Paint.
- **Scartato: un orologio solo sulla radice** (una proprietà registrata con `@property`, animata a scatti e letta da
  ogni tubo). Dava gli stessi fotogrammi, ma ogni oggetto del sinottico eredita la proprietà: a ogni scatto il
  ricalcolo dello stile di tutta la pagina, da 16 a 56 ms/s nel banco.
- `prefers-reduced-motion` continua a spegnere tutto (`SvgCanvas.tsx:2132`).
- Atteso sulla pagina Energy: da 120 a circa 25-40 Paint al secondo; sotto il popup circa 26.

### Fatto il 12-12-2026 — le misure del banco dopo la correzione

Storico vero, editor del ramo, tracce di 15 s ripetute tre volte per lo scatto (5 s per il resto). La base del banco
di adesso, con tutte le animazioni spente, è di 20 fotogrammi al secondo (40 Paint, 169 raster): i dati arrivano
circa 20 volte al secondo.

| Caso | Prima | Dopo |
|---|---|---|
| Pagina: Paint al secondo (2 per fotogramma) | 120 | 55-60 (scatti allineati); 74-100 senza allineamento |
| Pagina: raster al secondo | 360 | 206-217 |
| Popup fermo: Paint / raster al secondo | 120 / 360 | 40 / 169, come senza animazioni |
| Popup, lettura col mouse: chiamate al canvas | 146 900 `lineTo` e 73 200 `quadraticCurveTo` al secondo | 213 e 90 al secondo |
| Popup, lettura col mouse: renderer | 105 % | 41 % |
| Popup, lettura col mouse: mosse servite | 17,6 al secondo | 29,6 al secondo |

### Il resto della lista di una correzione

- Il manuale (`pipe_flow` in `05_widget_reference.md`) e la pagina dei tubi del validatore, se dicono «fluido»; la
  sezione «Correct if» del flusso dice «a scatti, tutti i tubi insieme».
- `CHANGELOG.md`, `NOVITA.yaml` it/en, `docs/COLLAUDI_IN_SOSPESO.md`.
- La definition of done; il banco rifatto con le stesse misure (le righe nuove accanto a quelle di questo piano).
- La dev.47 con `scripts/build_dev.sh --arm64 --push`, dopo il sì del maintainer.

## La prova sul pannello

1. Il maintainer aggiorna il TC620 alla dev.47 («Aggiorna ora» è suo).
2. La sessione misura in sola lettura, come il 12-12: il thread principale del processo GPU e il renderer.
   - la pagina Energy;
   - il popup del trend di 24 ore, fermo;
   - il popup, col dito che legge da un lato all'altro.
3. Corretto se: col popup fermo il thread principale del processo GPU sta sotto il 50 %; la lettura col dito segue il
   dito senza ritardo visibile.
4. Dopo qualche giorno, la memoria del processo GPU (RAM e swap). Se cresce ancora, un seme a parte.

### Il collaudo della dev.47 (12-12-2026)

Letture via ssh: i tempi di CPU dei thread da `/proc`, 2 misure di 10 s. Il viewer del pannello è aperto anche in
Chrome sul PC.

| Caso sul TC620 | Processo GPU (thread principale) | Renderer (thread principale) |
|---|---|---|
| Popup fermo, prima (dev.44) | 100 %, GPU a 800 MHz | 35 % |
| Popup fermo (dev.47) | 2,4 %, GPU a 200 MHz | 4 % |
| Pagina Energy senza popup | 28 % | 40 % |
| Popup, lettura col dito | 32-35 % | 39-43 % |
| Popup, spostamento col dito dopo uno zoom | 29 % | 34 % |

- L1-L5 passate: la lettura e lo spostamento seguono il dito, e il tocco risponde subito.
- La pagina senza popup costa ancora il 40 % del renderer, per i dati che arrivano 13-20 volte al secondo. Questo è
  fuori dal piano.
- **L5a, corretto nel ramo `fix/trend-pan-margins`**. Durante uno spostamento restava fermo un pezzo di traccia ai
  bordi, soprattutto a destra. La causa: il web non tagliava le tracce al riquadro del grafico, e LVGL sì. Ora soglie,
  fasce, tracce e marker degli allarmi si tagliano al riquadro.
- **Nello stesso ramo, la fase dei tubi**: un tubo che parte dopo una pausa prende la fase di un flusso che scorre già.
  Prima prendeva la fase dell'orologio della pagina.
- Restano due voci da provare:
  - L5a sulla dev.48;
  - L6, la memoria del processo GPU dopo qualche giorno. Il 12-12, con Chromium acceso da 7 giorni e 18 ore: 132 MB in
    RAM e 325 MB nello swap.

## Compatibilità

- Nessun file di progetto cambia. CasaDomotica non ha niente da adeguare.
- Cambia l'aspetto: il flusso nei tubi avanza a scatti (12 al secondo) invece che fluido; sotto il popup del trend le
  animazioni si fermano; durante uno spostamento del trend le etichette del tempo restano ferme fino al rilascio.
- LVGL non c'entra: il trend LVGL tiene già lo sfondo in cache, e il pannello web è un altro motore.

## Un'osservazione in coda (non in questo ramo)

Nella vista estesa il pulsante «⬇ CSV» disegnato nel canvas resta in alto a destra, sopra il numero più alto
dell'asse Y, e c'è già un «⬇ CSV» nella barra del popup. Da guardare dopo, con il piano dei grafici.
