# Il lavoro in due sessioni: il codice di là, i collaudi e i piani di qua (piano, 13-12-2026)

> **Piano approvato dal maintainer il 13-12-2026**, sessione A su `ufficio`. Stato: **in corso**. La sessione B parte
> con il messaggio di avvio qui sotto.

## Context

Il maintainer, 13-12-2026: «Ho a disposizione un'altra sessione Claude che lavora già su questo codice, la mia idea è
di fare un piano che divide il lavoro e affida a lei la parte di codice restante per la prossima build mentre qua
facciamo i test e organizziamo i plan». Oggi c'è una sessione sola. Fa codice, build, collaudi e piani uno dopo
l'altro, e quindi il collaudo ferma il codice. Il risultato atteso è questo: il codice che resta nei piani vivi va
avanti su un'altra macchina; qui si fanno collaudi, piani, build e allineamento del cloud. Le due sessioni non si
pestano i piedi su `main`.

Lo stato di partenza:
- `main` e origin sono a `a24ccf9b`, la `2.28.0-dev.49`, pushata col tag;
- la build della dev.49 è riuscita (amd64 e arm64, 38 min, tutte e due su ghcr.io);
- il gateway del cloud era sulla dev.48 (`96e6aba1-amd64`); alle 07:40 è passato alla dev.49 (punto 1 di A).

## Le decisioni del maintainer (13-12-2026)

1. **La sessione B sta su un'altra macchina** (elitedesk o il portatile). Questa è la sessione A, su `ufficio`.
2. **A B va il codice che resta**, in quest'ordine: T5, il pulsante «⬇ CSV» del trend, `energy_view` su LVGL, il codice
   del portale di sviluppo. T5 è il primo lavoro fatto così («poi chiudiamo questo plan»: il piano trend e barre).
3. **Ogni sessione finisce il suo lavoro, fa lo squash in `main` e il push.** Il maintainer controlla tutte e due le
   sessioni e fa da tramite.
4. **Le dev le costruisce solo A**, su `ufficio`: versione, tag, immagini, gateway del cloud e TC620.
5. **Il «⬇ CSV» si sposta nel canvas**, in un posto dove non copre l'asse Y. Non si toglie.

## Chi fa cosa

### Sessione A — `ufficio` (questa)

1. **Subito, il gateway del cloud sulla dev.49** (memoria «fine task: pubblica e allinea»):
   1. `podman pull` dell'immagine amd64 del commit `a24ccf9b`; il tag esatto si legge in `tmp/build-2.28.0-dev.49-amd64.log`.
   2. Copia di sicurezza `~/sws-vps/sws-gateway.container.prima-2.28dev49`.
   3. `sed` del commit in `Image=` e `--gateway-immagine`, poi `daemon-reload` e `restart`.
   4. La verifica: gateway `healthy`, `SWS_VERSION` 2.28.0-dev.49, `/health` 200.
   5. L'immagine della dev.47 (`1a2fd292`) esce dal VPS; la dev.48 resta come ripiego.
   6. Si aggiornano la copia del quadlet in `deploy/vps/quadlet/` e `deploy/vps/STATO.md`, con un commit meta.
   - **Fatto il 13-12-2026** (`82853276`): `a24ccf9b-amd64`, gateway `healthy`; tolte dal VPS le 46 immagini più vecchie
     del ripiego (da 22 a 17 GB usati).
2. **Questo piano nel repo**, la riga nell'indice e l'eccezione in `CLAUDE.md` (vedi sotto). Nello stesso commit meta,
   la pulizia dell'indice:
   - archiviare i piani già chiusi: i template tradotti (in `main` dal 10-12, `b0b4e6a0`) e la prima fascia (P2, P3,
     P4 e P6 fatti; C5, C7 e C8 sono già nel piano delle sessioni CRA);
   - aggiornare le righe vecchie: trend e barre, pannello lento, valori live.
   - Push di `main`.
   - **Fatto il 13-12-2026**, con una differenza: **la prima fascia resta in `docs/plans/`**. È citata da 20 file, anche
     da un commento del codice (`sws-web/src/security_txt.rs`), e spostarla vorrebbe un commit che tocca il codice. La
     sua riga ora dice che le funzioni sono fatte e che resta la sola parte CRA, parcheggiata.
3. **Il piano breve di `energy_view` su LVGL** (fase 3 del [piano energia](2026-11-01-gestione-energia.md)), prima che B
   ci arrivi:
   - le misure da fare: `components/EnergyView.tsx`, `canvas/energyViewModel.ts`, `GET /api/energy/summary`, il canvas
     delle barre LVGL (`barre.rs`) come modello, il polling in `client.rs`;
   - le decisioni chieste al maintainer a risposta multipla;
   - poi un commit meta e il push.
4. **Il collaudo della dev.49** con `/test-changes`: sul TC620 (l'aggiornamento «Aggiorna ora» lo fa il maintainer) e
   nell'IDE del cloud. Prima le voci nuove: GA1…GA5 del gauge, B5, B6, G1, il riepilogo. Poi le vecchie che la dev
   porta: T1-T4, console aziende, valori live fase 4, template tradotti.
   **Le voci nuove sono fatte, 13-12-2026** (STATUS.md): 15 test passati, CasaDomotica di nuovo sul TC620.
   - passati: CasaDomotica sul TC620 e nel cloud (GA1-8 web e LVGL, GA2-7, GA3-7, G1-6, PS-1, B6-6); sul validatore
     GA1…GA5, G1-1…5, B5-1…5, B6-1…5, web e LVGL uguali. Il piano del gauge è in archivio;
   - un'anomalia, corretta in `main` con `d45b92b8`: il cambio pagina LVGL scaricava tutte le pagine (3-5 s col
     validatore). Voci PG-1…PG-3, sulla prossima dev;
   - le voci vecchie, fino al test 18: template tradotti, azioni sulla riga, pagina adattata, console «Aziende».
     Il maintainer ha fermato il collaudo lì: il cestino della console, le due aziende, i valori live fase 4, il trend
     T1-T4 e le sonde li prova più avanti;
   - sette correzioni in un ramo `fix/collaudo-dev49` di A: l'ordine delle barre sulla lunghezza vera, il numero di
     4 cifre su LVGL, il campo «max», il falso «Stale page», la console a larghezza intermedia, l'elenco «Pannelli»
     della console che non si aggiorna da solo, il selettore della lingua anche nella pagina dei progetti.
5. **Le anomalie del collaudo**:
   - gauge, barre e riepilogo: si correggono qui, su un ramo `fix/…`, poi squash e push;
   - trend: vanno nella coda di B (la sezione «Coda di B» di questo piano), perché B tiene i file del trend per T5.
6. **Le dev**: A costruisce quando il maintainer lo dice, dopo che A o B hanno messo lavoro in `main`. Prima
   `./scripts/session_start.sh`, per avere in `main` il lavoro di B. Poi `versione.sh`, il commit `chore(dev)`, il tag e
   `build_dev.sh --push`. La gamba arm64 c'è quando il lavoro tocca il pannello. Poi il gateway del cloud.
7. **La parte VPS del portale** (quadlet `sws-gateway-dev`, Traefik), dopo il codice di B. Il DNS su Cloudflare lo fa
   il maintainer, prima del router.
8. **CasaDomotica**: la legenda della pagina Energy, solo col sì del maintainer e con la copia di sicurezza.
9. I piani si archiviano dopo i loro collaudi.

### Sessione B — l'altra macchina

La coda, in ordine. Un ramo alla volta; ogni voce finisce in `main`, prima di aprire la voce dopo.

1. **T5 — marker e misure su LVGL** (`feat/trend-markers-lvgl`): la fase T5 del
   [piano trend e barre](2026-12-10-grafici-trend-e-barre.md), come è scritta lì. Il collaudo sul pannello lo fa A.
   Dopo, A archivia il piano trend e barre.
2. **Il «⬇ CSV» della vista estesa** (`fix/trend-csv-button`): il pulsante disegnato nel canvas
   (`TrendCanvas.tsx:1602`) copre il numero più alto dell'asse Y. Si sposta fuori dall'area del grafico, accanto agli
   altri pulsanti disegnati, e non tocca più l'asse. Il «⬇ CSV» della barra del popup (`TrendExpanded.tsx:358`)
   resta. Un'istantanea prima e dopo va al maintainer prima dello squash.
3. **`energy_view` su LVGL** (`feat/energy-view-lvgl`), seguendo il piano breve di A. Se quel piano non c'è ancora,
   B passa alla voce 4 e torna qui dopo.
4. **Il codice del portale di sviluppo** (`feat/dev-portal-prefix`), la parte 3 del
   [piano dev, rc e release](2026-11-22-dev-rc-release-e-portale-di-sviluppo.md), solo il codice:
   - `--gateway-prefisso`: il default è `sws-p-`, il gateway dev usa `sws-d-`. Oggi c'è la costante `NOME_PREFISSO` in
     `sws-web/src/gateway/podman.rs:42`;
   - il prefisso vale per i nomi, gli alias DNS e la pulizia all'avvio, che tocca solo i propri container;
   - un test.
   Niente VPS, niente quadlet, niente `--deploy` negli script di build: sono di A.
5. **Il gauge: anteprime nei menù e preset pronti** (aggiunto dal maintainer il 13-12-2026: «Ho detto a B di prendersi
   in carico anche il seme appena committato»), il seme
   [`2026-12-13-gauge-anteprime-e-preset.md`](2026-12-13-gauge-anteprime-e-preset.md) (era il seme):
   1. prima la sessione di plan approfondita col maintainer, come dice il seme;
   2. il seme diventa piano con `git mv` in `docs/plans/`; per questo file B scrive anche le righe dei due indici
      (`semi/README.md` la toglie, `docs/plans/README.md` la aggiunge);
   3. poi il ramo e il lavoro, col protocollo di `main`.
   Questa voce tocca i file del gauge, che sono di A finché il collaudo della dev.49 non è chiuso: vedi «Le aree».

## Il protocollo di `main` (due macchine che pushano)

1. **All'inizio di ogni voce**: `./scripts/session_start.sh` (mai `git pull` o `git fetch` a mano), poi il ramo dal
   `main` appena allineato.
2. **Prima dello squash**:
   1. di nuovo `./scripts/session_start.sh`;
   2. `git rebase main` del ramo (i conflitti dei file comuni: vedi sotto);
   3. gli schemi e i fixture generati si rigenerano, non si uniscono a mano (`gen_synoptic_schema.py`, i fixture con
      la loro variabile di rigenerazione);
   4. la definition of done sul ramo: `cargo check`, la build web, `check_static.sh`, `cargo test`, vitest; per un ramo
      con Rust anche `cargo fmt --check` e `cargo clippy -- -D warnings`.
3. **Lo squash**:
   1. `git merge --squash`, il commit con `-s`;
   2. il controllo degli alberi `main^{tree}` = `<ramo>^{tree}`, poi `git branch -D`;
   3. **subito** `git push origin main`, nominando il ramo prima. Il push è autorizzato dal maintainer per il lavoro di
      questo piano (risposta del 13-12-2026).
4. **Se il push è rifiutato** (l'altra sessione ha pushato prima):
   1. `./scripts/session_start.sh`;
   2. il solo commit di squash locale sopra `origin/main`, con il rimedio che lo script propone;
   3. i controlli veloci, poi di nuovo il push.
   Mai `--force`, mai un merge su `main`.
5. **Solo A** scrive `VERSION`, crea i tag di versione, costruisce, tocca il VPS, i pannelli e CasaDomotica.

## Le aree: chi tocca quali file

- **B**:
  - il trend: `TrendCanvas.tsx`, `TrendExpanded.tsx`, `trendMarkers.ts`, `trendMeasures.ts`,
    `sws-lvgl-viewer/src/trend.rs`, `TrendFeed` in `client.rs`;
  - l'energia su LVGL: i file nuovi in `sws-lvgl-viewer/src/`, e l'aggancio in `lvgl_render.rs`;
  - il gateway: `sws-web/src/gateway/`.
- **A**:
  - gauge e grafico a barre (`canvas/gauge/`, `canvas/barChart/`, `gauge.rs`, `barre.rs`, `gauge_*.rs`,
    `bar_layout.rs`), il riepilogo del progetto. **I file del gauge sono passati a B il 13-12-2026** (decisione del
    maintainer, nello «Stato di B»); il collaudo GA1…GA5 della dev.49 è chiuso lo stesso giorno senza anomalie del
    gauge, e il piano del gauge è in archivio;
  - le pagine e il README del validatore;
  - `deploy/vps/`, `VERSION`, CasaDomotica.
- **I file caldi di tutte e due**: `lvgl_render.rs`, `SvgCanvas.tsx`, `types/index.ts`, `synoptic.rs`, `model.rs`, i file
  di lingua. Lì si fanno modifiche piccole e si fa il rebase spesso.

## I file comuni

| File | Regola |
|---|---|
| `STATUS.md` | ogni sessione scrive il suo blocco «▶ Riprendere da qui — … (data, host)»; in un conflitto si tengono tutti e due, il più nuovo in cima |
| `CHANGELOG.md`, `NOVITA.yaml` | ogni sessione aggiunge le sue voci sotto `[Unreleased]` e nel blocco 2.28.0; in un conflitto si tengono tutte |
| `docs/COLLAUDI_IN_SOSPESO.md` | B aggiunge la sezione delle sue voci; A spunta gli esiti |
| `docs/plans/README.md`, `docs/archive/` | solo A; B scrive «Fatto» nella sezione del suo piano, A aggiorna la riga |
| questo piano | B scrive solo nella sua sezione «Stato di B»: una riga per voce, con il commit; A il resto, compresa la «Coda di B» e il passaggio dei file del gauge |

## L'eccezione a «Un ramo alla volta»

La regola di `CLAUDE.md` vuole un ramo aperto alla volta. Con due sessioni ci sono due rami, uno per sessione. Il
rischio che la regola ferma è il conflitto di significato fra rami paralleli. Qui lo limitano tre cose: le aree
divise, il rebase su `main` prima di ogni squash, la definition of done dopo il rebase. Un paragrafo breve in `CLAUDE.md`,
sotto la regola, dice l'eccezione e rimanda a questo piano. Esce quando il piano si chiude, se il maintainer non decide
altro.

## Il messaggio di avvio per la sessione B

Il maintainer lo incolla nella sessione B, dopo il push del commit meta del punto 2 di A:

> Sei la sessione B del piano `docs/plans/2026-12-13-lavoro-in-due-sessioni.md`. La sessione A è su `ufficio`, e fa
> collaudi, piani, build e cloud.
> 1. Lancia `./scripts/session_start.sh`. Leggi `CLAUDE.md`, poi quel piano, e la tua coda nella sezione «Sessione B».
> 2. Fai le voci in ordine, un ramo alla volta, col protocollo di `main` del piano. Il push di `main` dopo ogni squash
>    è autorizzato per questo lavoro.
> 3. Non toccare `VERSION`, i tag di versione, le build, il VPS, i pannelli, CasaDomotica, `docs/plans/README.md`.
>    Non correggere i file di A (gauge, barre, validatore): un difetto che trovi lì scrivilo nella tua sezione del piano.
> 4. Dopo ogni push scrivi una riga nella sezione «Stato di B» del piano (stessa push), e dimmi cosa va collaudato.
> 5. Prima di ogni decisione che non è nel piano chiedi al maintainer, a risposta multipla.

## Coda di B (la scrive A)

Le anomalie del collaudo che toccano i file di B, in ordine di arrivo. B le fa dopo la voce che ha in corso, prima
della voce dopo. Un'anomalia che rovina l'uso passa davanti, come dice `CLAUDE.md`.

- (vuota)

## Stato di B (la scrive B)

Una riga per voce: la voce, il commit di squash in `main`, cosa va collaudato.

- Voce 5, il gauge: sessione di plan fatta il 13-12-2026, piano
  [`2026-12-13-gauge-anteprime-e-preset.md`](2026-12-13-gauge-anteprime-e-preset.md). Il maintainer la mette **prima
  di T5**, e decide che le anomalie di GA1…GA5 vanno nella «Coda di B»: i file del gauge sono di B da adesso. Ramo
  `feat/gauge-presets` aperto.
- Voce 5, il gauge: **in `main` con `28302f32`** (13-12-2026, pushato). Il ramo è eliminato. Da collaudare sulla prossima
  dev: GP1…GP7 di `docs/COLLAUDI_IN_SOSPESO.md` (18 forme, accento, font, Ctrl+Z, colore dei numeri, il centro che segue
  gli angoli) e il controllo 7 di «Gauge basics» del validatore (`o_p24_half`). Per A:
  - B ha scritto la pagina `v_p31` «Gauge presets» del validatore e la sua sezione nel `README.md` (area di A);
  - **CasaDomotica**: un gauge con `gauge_start_angle` / `gauge_end_angle` diversi da quelli del suo stile ora riempie
    la casella, quindi cambia posto e misura. A controlla i gauge a semicerchio della casa (voce di compatibilità in
    `NOVITA.yaml`).
  - Campo nuovo `gauge_number_color` (assente = come prima).
- Voce 1, T5: **in `main` con `f56a2cdd`** (13-12-2026, pushato). Il ramo è eliminato. Da collaudare sulla prossima
  dev: T5-1…T5-5 di `docs/COLLAUDI_IN_SOSPESO.md` e i controlli 8-11 di «Charts ▸ Trend markers» del validatore
  (`v_p16`, LVGL a schermo intero). Per A:
  - B ha scritto i controlli 8-11 nel `README.md` del validatore (area di A); il piano trend e barre ha T5 «Fatto»,
    l'archivio resta ad A dopo il collaudo;
  - **difetto che c'era già**: a schermo intero su LVGL le etichette dell'ora toccano i pulsanti della riga in basso.
    Per questo il suggerimento dei marker sta in alto sul grafico, non in basso;
  - CasaDomotica: niente da adeguare (campo `trend_max_markers` già letto dal web, assente = come prima).
- Voce 2 e i quattro semi: il maintainer affida a B il piano
  [quattro semi in una sessione](2026-12-13-quattro-semi-in-una-sessione.md) (13-12-2026): il «⬇ CSV», poi
  l'ordinamento dei Progetti, le unità a tendina, il navigatore a riga singola, il deploy a caldo. B ha scritto le righe
  degli indici (decisione del maintainer). **Attenzione per A**: la parte 2 tocca `WelcomeScreen.tsx`, come la
  correzione 7 di `fix/collaudo-dev49` (il selettore della lingua nella pagina dei progetti). Chi arriva secondo fa il
  rebase.
- Voce 2, il «⬇ CSV»: **in `main` con `487be49c`** (13-12-2026, pushato). Il ramo è eliminato. Da collaudare sulla
  prossima dev: CSV-1…CSV-3 di `docs/COLLAUDI_IN_SOSPESO.md` e il controllo 16 di «Charts ▸ Trend» del validatore.
  Istantanee prima e dopo, web e LVGL, in `tmp/trend-csv/` su `ut1-HP-EliteBook-850-G6`. Per A:
  - **CasaDomotica**: i trend hanno una fascia in alto alta quanto i pulsanti (28-48 px), quindi il grafico è più basso.
    Niente da adeguare nel progetto; da guardare sulla pagina Energy (CSV-3);
  - B ha scritto il controllo 16 nel `README.md` del validatore.
- Parte 2 dei quattro semi, l'ordinamento dei Progetti: **in `main` con `70620949`** (13-12-2026, pushato). Il ramo è
  eliminato. Da collaudare sulla prossima dev: PS2-1…PS2-6 di `docs/COLLAUDI_IN_SOSPESO.md` (IDE locale e cloud). Per
  A: la correzione 7 di `fix/collaudo-dev49` (la lingua nella pagina dei progetti) tocca `WelcomeScreen.tsx`: il
  rebase la trova cambiata (via `raggruppa`, `perAzienda`, `filtraEOrdina`; nuovi `filtraProgetti` e
  `projectListPrefs.ts`). Il gateway registra l'apertura: nel cloud la colonna «Aperto» si riempie dalla dev che lo
  porta. CasaDomotica: niente.
- Seme nuovo, chiesto dal maintainer: [i cloni da un backup dBUS](semi/2026-12-13-cloni-da-backup-dbus.md) (`3b595f11`).
- Parte 3 dei quattro semi, le unità a tendina: **in `main` con `15f4b577`** (13-12-2026, pushato). Il ramo è
  eliminato. Da collaudare sulla prossima dev: UM-1…UM-7 di `docs/COLLAUDI_IN_SOSPESO.md` e la sezione «IDE ▸ Units of
  measure» del validatore. Per A:
  - B ha scritto la sezione nel `README.md` del validatore e ha tolto lo spazio in testa alle unità dei sei sinottici
    delle barre (`' W'` → `'W'`, `v_p17`…`v_p22`);
  - **CasaDomotica, da controllare** (voce di compatibilità in `NOVITA.yaml`): un grafico a barre con un'unità senza
    spazio ora mostra «50 W» invece di «50W»; l'energia legge le unità con le maiuscole, quindi un tag di potenza con
    `unit: mw` (minuscolo) ora vale W, non più MW. Un `unit: ""` su un oggetto nasconde ancora l'unità del tag: si
    toglie con «dal tag» nell'IDE.
- Parte 4 dei quattro semi, il navigatore a riga singola: **in `main` con `427840f1`** (13-12-2026, pushato). Il ramo
  è eliminato. Da collaudare sulla prossima dev: ND-1…ND-5 di `docs/COLLAUDI_IN_SOSPESO.md` e i controlli 9-11 di
  «Navigation and time ▸ Navigators» del validatore. Per A:
  - B ha scritto la prova F (`o_p8_drill`, chiave `t0806`) e i controlli 9-11 del validatore, e ha messo
    `nav_source: drill` nei 12 navigatori dei template che non lo scrivevano;
  - **CasaDomotica, da adeguare** (voce di compatibilità in `NOVITA.yaml`): ogni navigatore **senza** `nav_source` ora
    è la riga singola, non più «tutte le pagine». Se la casa deve restare com'è, ci va `nav_source: all`; se va bene la
    riga singola, `nav_source: drill` esplicito. Sul pannello LVGL un gruppo acceso ora apre la sua pagina;
  - la regola di «indietro» su un gruppo in cima è nel piano dei quattro semi, parte 4 («Come è andata»).
- Parte 5 dei quattro semi, il deploy a caldo: **in `main` con `e32b38cb`** (13-12-2026, pushato). Il ramo è
  eliminato. Il piano dei quattro semi ha tutte le parti fatte. Da collaudare sulla prossima dev: HD-1…HD-7 di
  `docs/COLLAUDI_IN_SOSPESO.md` (HD sul PLX800 col teleruttore lo fa il maintainer) e la sezione «IDE ▸ Hot deploy» del
  validatore. Guardia nuova con stack: `scripts/check_deploy_caldo.sh` (due runtime locali), verde. Per A:
  - **CasaDomotica, da sapere** (voce di compatibilità in `NOVITA.yaml`): con l'IDE collegato, il deploy al Save ora è
    **a caldo**. Un pannello con una versione senza la rotta (fino alla dev.49) lo rifiuta e lo dice nel registro: si
    aggiorna il pannello o si usa «Deploy con riavvio». Niente da cambiare nel `project.yaml`;
  - campo nuovo `on_stop` della sorgente PLX800 (assente = `safe_state`, come prima).
- Build della 2.28.0-dev.50 (tutte e tre le gambe) e gateway: **fatti da B** il 13/14-12-2026, su richiesta esplicita
  del maintainer («al termine procedi con la build per tutte le architetture e aggiornamento del gateway»). È una deroga
  alla regola «le dev le costruisce solo A»: A aveva finito per la giornata. Tag `2.28.0-dev.50` su `00e29bf5`; immagini
  `00e29bf5-amd64` e `-arm64` su ghcr.io (`dev-amd64`, `dev-arm64` spostati); il gateway gira la dev.50 (vedi
  `deploy/vps/STATO.md`). Il pacchetto Tiny TY `dist/sws-2.28.0-dev.50-tiny-ty-armv7.tar.gz` sta su
  `ut1-HP-EliteBook-850-G6`: al primo giro è fallito perché qui manca `pip` (`python3 -m pip download` della ruota di
  RestrictedPython); rifatto con un venv in `tmp/venv-pip` davanti al `PATH`. Il suo file `VERSIONE` dice `c157347a`
  (il commit di STATO.md dopo il tag): i binari sono quelli di `00e29bf5`.

## Verifica

1. Dopo ogni push di una sessione, `session_start.sh` dell'altra trova `main` in pari, senza divergenze.
2. A ogni squash il controllo degli alberi passa; la CI di `main` resta verde.
3. Ogni dev di A contiene il lavoro di B fino al suo ultimo push: `git log <dev precedente>..<dev nuova>`.
4. Il collaudo di ogni voce di B si fa qui, sulla dev che la contiene, con `/test-changes`.

## Chiusura

Il piano si chiude quando la coda di B è vuota e i collaudi delle sue voci sono passati. Allora il piano va in
archivio, e l'eccezione esce da `CLAUDE.md`. Se il maintainer vuole tenere il modo di lavoro, l'eccezione diventa una
regola sua.
