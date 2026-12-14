# Il «⬇ CSV» del trend e quattro semi in una sessione (piano, 13-12-2026, sessione B)

> Piano approvato dal maintainer il 13-12-2026 (sessione B, `ut1-HP-EliteBook-850-G6`). I quattro semi sono in
> `docs/archive/` con la riga «diventato il piano …». B scrive le righe dei due indici (`docs/plans/README.md`,
> `semi/README.md`, `docs/archive/README.md`): il maintainer lo ha deciso il 13-12-2026.

## Context

Il maintainer, 13-12-2026, alla sessione B: «poi passa al pulsante CSV del trend, se riesci successivamente vorrei
chiudere da qua» quattro semi. Vuole **un piano unico che arriva in fondo senza altri interventi**, con tutte le domande
fatte subito. Le risposte sono nelle «Decisioni». I semi:
- [unità di misura a tendina](../archive/2026-12-12-unita-di-misura-a-tendina.md);
- [ordinamento salvato dei Progetti](../archive/2026-12-12-progetti-ordinamento-salvato.md);
- [navigatore a riga singola](../archive/2026-12-12-navigatore-a-riga-singola.md);
- [deploy senza riavvio e uscite](../archive/2026-12-11-deploy-senza-riavvio-e-uscite.md).

Altri piani collegati: il «⬇ CSV» è la voce 2 della coda di B nel
[lavoro in due sessioni](2026-12-13-lavoro-in-due-sessioni.md) e l'osservazione in coda del
[pannello lento](2026-12-12-pannello-lento-sui-grafici.md); il deploy tocca il
[banco cicli PLX800](2026-12-09-banco-cicli-alimentazione-plx800.md) (il motivo del seme). Nessun altro piano
vivo tocca unità, Progetti o navigatore.

Una misura cambia il seme del deploy: **con l'IDE collegato a un pannello, ogni Save fa già un deploy completo**
(`autoDeployIfConnected`, `store/index.ts:1030`, acceso di default). Sul PLX800 ogni Save spegne le uscite.

## Protocollo e ordine

Ogni parte: un ramo da `main`, la definition of done intera (`cargo check`, `cargo fmt --check`,
`cargo clippy -- -D warnings`, `cargo test`, `pnpm build`, `pnpm lint`, `pnpm type-check`, `pnpm exec vitest run`,
`./scripts/check_static.sh`), `session_start.sh` e `git rebase main`, squash, alberi uguali, ramo eliminato,
`git push origin main`, una riga nello «Stato di B». Ultracode spento: le parti sono in sequenza.

0. **T5 in `main`**: lo squash `d40046e3` è pronto e la DoD dopo il rebase è verde. Push, riga nello «Stato di B».
1. Il «⬇ CSV» (`fix/trend-csv-button`).
2. Ordinamento dei Progetti (`feat/project-sort`).
3. Unità a tendina (`feat/unit-picker`).
4. Navigatore a riga singola (`feat/nav-drill`).
5. Deploy a caldo (`feat/hot-deploy`).

**Se la sessione non basta**: le parti finite sono già in `main`. Quella in corso va su un ramo `wip/…` pushato, con lo
stato scritto qui e nello «Stato di B». Mai mezza parte in `main`.

## Decisioni del maintainer (13-12-2026)

- CSV: fascia in alto. Ordine: dal più piccolo al più rischioso.
- Deploy: due comandi come CODESYS («online change» / «download») con la domanda; il caldo non possibile chiede il
  riavvio; script uguali restano vivi; tag con tipo o valore iniziale cambiati ripartono dal nuovo iniziale; notifiche,
  Telegram ed energia ripartono solo se cambiati; utenti a caldo; riepilogo delle differenze nella finestra;
  `on_stop: safe_state | hold` per la sorgente PLX800; una sorgente cambiata riparte intera; correggere la coda dello
  storico e `project_changed` sul web; prova con due runtime locali.
- Navigatore: la riga singola diventa **il default anche per gli esistenti** senza `nav_source`; tocco su un gruppo =
  apre la pagina e scende; «indietro» apre il gruppo di sopra; testo di sistema; link su ogni livello; un tocco sul
  gruppo acceso apre la sua pagina sui due motori; una foglia mostra le sorelle; i template passano tutti alla riga
  singola esplicita.
- Unità: testo semplice per le voci dell'elenco, la personalizzata resta tradotta; SI + impianto per grandezza, con
  ricerca; tutti i 12 campi; un file comune letto anche dal runtime; correggere `unit: ""` e « W»; un campo unità
  dell'asse sul trend.
- Progetti: un ordinamento solo, nelle preferenze dell'account (senza account nel browser), con il filtro motore; colonna
  «Aperto», default «Aperto» più recente in cima; via «Raggruppa» e i titoli per azienda, l'azienda è una colonna;
  resta lo stacco «Altre aziende»; l'apertura nel cloud si registra, per istanza.

## Parte 1 — il «⬇ CSV» non copre l'asse

- Web `canvas/TrendCanvas.tsx`: quando c'è la riga dei pulsanti (`hasSeries || onExpand`, riga 1565), il grafico parte
  sotto di lei: `PAD_TOP = max(PAD_TOP, btnSide + 8)` (riga 707). La legenda resta nella stessa riga dei pulsanti, a
  sinistra. Il «⬇ CSV» della barra del popup (`TrendExpanded.tsx:358`) resta.
- LVGL `trend.rs`: lo stesso per ⟲ e ⤢ (`alto = max(alto, lato + 8)`).
- Test: il numero più alto dell'asse sta sotto i pulsanti (vitest e Rust). Istantanee prima e dopo, web e LVGL, in
  `sws/tmp/trend-csv/`. Il maintainer le guarda nel resoconto: lo squash non le aspetta.

## Parte 2 — Progetti: un ordinamento, salvato

- `components/benvenuto/projectTable.ts`: `SortKey` guadagna `opened` (`last_opened_ms`) e `company`. Il primo clic:
  date e numeri dal più grande, testi dalla A.
- `components/WelcomeScreen.tsx`: uno stato `{key, dir}` per i due aspetti. Il menu «Ordine» della finestra stretta lo
  scrive (nome → `name`, modifica → `saved`, apertura → `opened`). Il default è `opened`, decrescente. Colonna «Aperto»
  con `formatDate`. Colonna «Azienda» solo se l'utente vede più di un'azienda.
- Via `raggruppa`, la casella «Raggruppa», `perAzienda` e i titoli per azienda. Resta `senzaRaggruppare`, lo stacco
  «Altre aziende» per l'amministratore di piattaforma (07-10-2026): l'ordinamento vale dentro ogni blocco.
- Si salvano ordinamento e filtro motore in `IdePrefs` (`auth/accountPreferences.ts`, chiavi nuove `projectSort`,
  `projectEngine`, nell'oggetto di `raccogli`). Senza account (404) in `localStorage`. Le chiavi vecchie
  `sws.welcome.ordine` e `sws.welcome.raggruppa` si leggono una volta e si tolgono.
- Gateway: l'apertura di `/p/<progetto>/` chiama `known_projects.touch` (in `gateway/progetti.rs` o `rotte.rs`). Il
  rinomina tiene la data di prima (`projects.rs:2906`); il duplicato nasce senza apertura (`:3061`).
- Test: `elencoProgetti`, `raggruppaProgetti` (via i casi tolti), `projectTable` (`opened`, `company`, verso del primo
  clic), le preferenze; un test Rust del gateway. Il manuale `04_editor_guide.md:709-725` si aggiorna, con la riga 724
  vecchia.

## Parte 3 — unità di misura a tendina

- **L'elenco**: `tests/fixtures/units.json`. Gruppi con chiave inglese e nome it/en; ogni unità ha il simbolo, la base
  e il fattore (`kW` → `W` × 1000). Circa 80 voci: potenza, energia, tensione, corrente, frequenza, temperatura,
  pressione, portata, volume, massa, lunghezza, velocità, tempo, percentuale (% ‰), dati, irraggiamento, altro.
- **Runtime**: `sws-core/src/units.rs` legge il file con `include_str!` in produzione (come `font.json`,
  `lvgl_font.rs:282`). `trend_measures.rs` (`split_prefix`, `integral_unit`, `format_scaled`) usa l'elenco: il milli è
  giusto («mA» → «mAh»), un prefisso sconosciuto non si raddoppia. L'energia (`energy/mod.rs:99-113`,
  `power_factor`, `counter_factor`) usa l'elenco senza minuscole: mW ≠ MW. Casi nuovi nel fixture delle misure, gemelli
  in `trendMeasures.ts`.
- **IDE**: copia TS `src/units/units.ts`, che un test confronta col file (Vite non serve file fuori da `src/`). Un
  componente nuovo `components/UnitField.tsx`: un pulsante col valore e una tendina in `TendinaFluttuante`, con la
  ricerca, i gruppi, la voce «dal tag: kW» in cima quando l'oggetto eredita dal tag, e «Personalizzata…» in fondo. Una
  voce dell'elenco si salva come testo semplice; la personalizzata usa `CampoTestoTradotto` sugli oggetti e un campo
  semplice nelle schede di configurazione. Un `{{tNNNN}}` esistente si apre come personalizzata.
- **I 12 posti**: in `EditorShell.tsx` gauge, slider, setpoint, progress_bar, bar_chart, pie_chart, kpi_tile, righe
  della tabella; `tag/TagMetaPanel.tsx` (anche i membri dei registri Modbus); `config/schede/TipiTab.tsx`;
  `symbols/editor/SymbolSheetCard.tsx`; `components/QuickCreateTagModal.tsx`. Più il campo nuovo «Unità dell'asse» del
  trend (`obj.unit`, che web e LVGL leggono già).
- **Le correzioni**: «dal tag» toglie il campo, così `unit: ""` non blocca più l'unità del tag (prima un test che lo
  prova). Gli spazi in testa e in coda si tolgono; il template con `' W'` (`sws-validator/synoptics/21 Bar chart
  legend.yaml:50`) si sistema.
- Test: il componente (ricerca, «dal tag», personalizzata, `{{t…}}`), il file comune sui due lati, `unitaDalTag`,
  `deviceTagProperties`, `symbolSheet`; l'inventario del pannello si rigenera (`SWS_RIGENERA_INVENTARIO=1`). Lo schema
  dell'assistente dice «un'unità dell'elenco o un testo».

## Parte 4 — il navigatore a riga singola

- **Il modello**: `nav_source` ha il valore nuovo `drill`. **Assente o sconosciuto vuol dire `drill`** (oggi `all`).
  Cambia `NavSource::da_testo` (`page_tree.rs`), il tipo TS, lo schema (`synoptic_schema.rs:523`), il pannello
  (`NavigatorProperties.tsx`, «Riga singola» per prima), il manuale (`05_widget_reference.md:253`).
- **Le voci** (`vociNavigatore` / `voci_navigatore`), sempre dalla pagina corrente, senza stato:
  - una pagina con figlie mostra le figlie; una foglia mostra le sorelle, lei accesa;
  - in radice, le pagine radice; fuori dalla radice, prima «indietro» (verso il genitore del livello mostrato);
  - `nav_links` su ogni livello, a destra; `nav_items` su ogni livello; niente percorso; `nav_lines` non vale.
  - Casi nuovi nel fixture `navigatore-pagine.json` e nel fixture della geometria (una riga).
- **«Indietro»**: una voce nuova dei testi di sistema `NavIndietro` (5 lingue, fixture `testi-sistema.json`,
  `testiSistema.ts`, guardia `check_testi_sistema.sh`), con «‹» davanti se i due font lo disegnano, altrimenti solo il
  testo. Il campo `nav_back_label` lo rinomina.
- **Il tocco**: un gruppo acceso come antenato apre la sua pagina **sui due motori**. Oggi LVGL non fa niente
  (`lvgl_render.rs:5864-5877`). Il pulsante della pagina corrente non fa niente. Vale per tutte le modalità.
- **La palette e le cornici** (`oggettiNuovi.ts:51`, `cornici/modello.ts:186`): senza `nav_source`, quindi `drill`.
- **Template**: i navigatori senza `nav_source` o con `all` passano a `nav_source: drill` esplicito. Restano come sono
  `levels`, `children_of*`, `roots`, e un `all` di prova nella pagina «8 Navigators» del validatore, che prova ogni
  modalità. La riga singola si prova nella stessa pagina.
- Il controllo «pagina senza uscita» (`validate.rs:517`) e le orfane (`pageLayout.ts:452`) conoscono `drill`.
- **Compatibilità**: voce `compatibilita` in `NOVITA.yaml`; l'elenco per CasaDomotica nello «Stato di B» (lo propone A).
- **Come è andata (13-12-2026, B)**. Fatta come sopra, con due scelte che il piano non diceva:
  - «indietro» apre il **genitore della pagina corrente**. Un gruppo in cima non ha genitore: lì «indietro» apre la
    pagina iniziale, se è in cima e senza sottopagine, altrimenti la prima pagina in cima senza sottopagine. Se non ce
    n'è nessuna (il validatore: in cima ci sono solo gruppi), su un gruppo in cima «indietro» non c'è;
  - il fixture della geometria non ha un caso nuovo: la riga singola usa `nav_lines` 1, già provato. La regola «una
    riga» sta in chi chiama (`nav_impostazioni`, `PageNavigatorView`), con un test Rust.
  Istantanee e tocchi LVGL in `tmp/nav-drill/` su `ut1-HP-EliteBook-850-G6`: la prova F di `v_p8`, «‹ Back» → `v_nav`,
  il gruppo acceso del piede → `v_nav`, il bottone della pagina corrente non naviga.

## Parte 5 — il deploy a caldo

**Due comandi, come CODESYS.** «Deploy a caldo» (online change) applica le differenze e non ferma niente che non sia
cambiato. «Deploy con riavvio» (download) è il chiudi → riapri di oggi. Il pulsante Deploy chiede quale, con «a caldo»
per primo. Il deploy al Save usa sempre «a caldo».

- **Sul pannello**, due rotte nuove nelle due tabelle (`router.rs`, anche `deploy_only_app`):
  - `POST /api/projects/<n>/hot-deploy/preview`: riceve lo zip come l'upload, lo apre in una cartella temporanea,
    confronta col progetto aperto e risponde col riepilogo. Non applica niente;
  - `POST /api/projects/<n>/hot-deploy`: scrive i file (`upload_project_zip` con `deploy=true`) e chiama
    `hot_reload_project` (nuova, in `projects.rs`).
- **`hot_reload_project`** carica il progetto dal disco (uno invalido non cambia niente) e applica le differenze:
  - sorgenti: `SourceSupervisor::reload` (confronto per id e configurazione, già così);
  - tag: `apply_tags`; un tag con tipo o valore iniziale cambiati riparte dal nuovo iniziale; un persistent riprende
    il valore salvato se il tipo regge;
  - allarmi: `AlarmDb::load` (tiene lo stato per firma);
  - script globali: confronto per script, con il JSON della definizione. Uguale → resta vivo e tiene `state`; cambiato
    o nuovo → riparte; tolto → si ferma. `GlobalScriptSupervisor` (`global_scripts.rs`) passa da un token unico a un
    token per script. Gli script «Startup» uguali non ripartono;
  - notifiche, Telegram, energia: ripartono solo se la loro sezione è cambiata;
  - funzioni e lingue: si ricaricano sempre;
  - utenti: se «Sostituisci anche gli utenti», `auth.swap_store`; le sessioni degli utenti tolti si chiudono;
  - poi `signal_project_changed("hot")`.
- **Non possibile a caldo**: progetto aperto con un altro nome, risoluzione o rotazione cambiate, configurazione dello
  storico cambiata, nessun progetto aperto, pannello senza la rotta (404). La finestra dice il motivo e propone «Deploy
  con riavvio» o Annulla. Il deploy al Save in quel caso non parte e lo dice nella barra.
- **IDE**: `remote.rs` (`remote_deploy`) ha la modalità `hot`; `store/DomandeDeploy.tsx` mostra la scelta e il
  riepilogo: sorgenti che ripartono (⚠ con le uscite), tag nuovi, tolti e ripartiti, script che ripartono. Il deploy al
  Save scrive il riepilogo nel registro del deploy.
- **PLX800** `on_stop: safe_state | hold` (assente = `safe_state`): in `sws-core/src/project.rs` e nella scheda della
  sorgente, «Alla fermata: stato sicuro / tieni le uscite», con l'avvertenza che `hold` lascia il teleruttore acceso
  anche con SWS fermo. `impl Drop for Commander` (`sws-plugin-plx800/src/lib.rs:139`) lo rispetta, tranne allo
  spegnimento del runtime e quando l'immagine non si aggiorna da più di 5 s: lì resta lo stato sicuro.
- **Le due correzioni**: lo storico svuota la coda prima di `registry.chiudi()` (`projects.rs:2084`; prima un test che
  perde i campioni); il viewer web gestisce `project_changed` (`ws/tagStream.ts`) e ricarica la pagina, come LVGL.
- **Prova**: una guardia con stack `scripts/check_deploy_caldo.sh`, sul modello di `check_deploy_preserve.sh`: IDE →
  runtime locale. Un deploy a caldo con un solo tag cambiato non riavvia le sorgenti (conto delle righe «source
  started» nel log), lo `state` di uno script uguale continua, un tag uguale tiene il valore. Un deploy con riavvio fa
  il contrario. Test Rust per il confronto degli script, il riseme dei tag, `on_stop`.
- **Come è andata (13-12-2026, B)**. Fatta come sopra, con quattro scelte che il piano non diceva:
  - il viewer web aveva già il sorvegliante dell'impronta (ogni 3 s): `project_changed` sul socket dei tag ora lo fa
    controllare subito, solo nel viewer del pannello (nell'IDE arriva anche dai propri salvataggi);
  - le rotte prendono il nome con un segmento (`/api/projects/:nome/hot-deploy`), come le altre rotte del deploy;
  - un cambio di notifiche, Telegram o lingue fa ripartire anche tutti gli script: il canale Telegram nuovo arriva
    agli script solo così, e il riepilogo lo dice;
  - il deploy al salvataggio verso un pannello senza la rotta (404) non parte e lo dice nella barra: va aggiornato il
    pannello, o si usa «Deploy con riavvio». È nella voce di compatibilità.
  La guardia `check_deploy_caldo.sh` è fra quelle con stack di `check_static.sh`, ed è verde.

## Per ogni parte: documenti e validatore

- `CHANGELOG.md` e `NOVITA.yaml` (it/en). Voci di compatibilità per il navigatore e per il deploy al Save che diventa a
  caldo.
- Le voci di collaudo in `docs/COLLAUDI_IN_SOSPESO.md`: CSV, Progetti e unità nell'IDE; navigatore sui due motori;
  deploy a caldo sul PLX800 col teleruttore, che fa il maintainer.
- Il validatore (area di A, scritto da B come per il gauge): una prova per funzione visibile nel `README.md`, con le
  pagine che servono (navigatore in «8 Navigators», unità in una pagina esistente, trend in «15 Trend»).
- Lo «Stato di B» dopo ogni push: il commit, cosa collaudare, cosa tocca CasaDomotica.

## Verifica

1. La definition of done intera su ogni ramo, prima dello squash.
2. Le istantanee LVGL con `--istantanea` e `--tocca` su un'istanza 2 del runtime (`tmp/<parte>/`), come per T5:
   trend senza sovrapposizioni, navigatore a riga singola (un tocco su un gruppo, «indietro»).
3. `scripts/check_deploy_caldo.sh` verde con due runtime locali.
4. Il collaudo del maintainer sulla dev che A costruisce, con `/test-changes`.
