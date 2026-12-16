# Aspetto grafico unificato: pagina dei progetti, pagina iniziale, menù amministrativi e stile degli oggetti — piano

> **Stato: archiviato il 16-12-2026.** Le fasi 0-3 e 6 sono fatte; le fasi 4 e 5 sono passate a tre piani loro e a un seme (vedi «Le fasi»). Stato di prima: in corso (06-12-2026). Richiesta del maintainer: unire i semi sull aspetto in un piano unico e rifare la pagina dei progetti, «esteticamente brutta e poco funzionale». Il design lo fa Claude Design, dal pacchetto della fase 0.

## Context

Il maintainer giudica la pagina dei progetti «esteticamente brutta e poco funzionale». Vuole rifarla, e con lei la
pagina iniziale di sws.soligo.net e i menù amministrativi. Vuole anche unire in un solo piano i semi sull'aspetto
sparsi in `docs/plans/semi/`. Per la parte di design userà **Claude Design**: serve un pacchetto di istruzioni e
file che gli si possa dare.

Nessun seme o piano esistente descrive questo pacchetto (cercato in docs, STATUS, tmp, git log il 06-12-2026).
Si crea qui.

Il piano nasce in `docs/archive/2026-12-06-aspetto-grafico-unificato.md` (regola «i piani stanno in docs/plans»).
I semi assorbiti si spostano in `docs/archive/` con una riga nel README di archivio, oppure restano in `semi/`
con un rimando, a seconda della fase (vedi tabella).

## Misure di oggi (06-12-2026)

- **Pagina dei progetti e accesso**: `sws-editor/src/components/WelcomeScreen.tsx` (895 righe), con
  `components/benvenuto/` (`AnteprimaProgetto`, `NuovoProgetto`, `InstallaRuntime`, `SfogliaCartelle`),
  `components/accesso/` (`Registrazione`, `AccessoPin`, `ChiudiAccount`), `LoginScreen.tsx` (277 righe),
  `PrimoAmministratoreScreen.tsx`, `AbbinamentoScreen.tsx`.
- **Menù e barre**: `components/MainMenu.tsx` (391), `UserMenu.tsx` (95), `BarraIdentita.tsx` (235),
  `headerStyles.ts`, `ThemeToggle.tsx`, `BrandLogo.tsx`, `branding/`.
- **Menù amministrativi**: console `sws-editor/src/console/` (`Console.tsx`, `Aziende`, `Persone`, `Pannelli`,
  `Marchi`, `Posta`, `Risorse`, `Installazione`, `AiPrices`, `TwoFactorConsole`), pagine `index-console.html`,
  `index-admin.html`; Configurazione in `config/ConfigView.tsx` + `config/schede.ts` + `config/schede/*Tab.tsx`
  (UsersTab, DevicesTab, SystemTab, UpdateTab, IaTab…).
- **Tema**: `sws-editor/src/theme.ts` (665 righe), `public/avvio-tema.js`. Il tema chiaro/scuro veste solo l'IDE:
  i sinottici non hanno temi.
- **Pagina iniziale pubblica**: **non esiste una landing statica**. Alla radice il gateway serve `index-admin.html`,
  cioè la SPA dell'IDE (`gateway/rotte.rs`, `guscio_di()`; `router.rs` con fallback su `index-admin.html`). Il login e
  la scelta del progetto sono schermate React montate da `App.tsx` (1304 righe). Una vera pagina di presentazione
  oggi non c'è: va creata, e dove vive è una decisione (gateway o sito statico, seme hmify).
- **Console di piattaforma**: app a sé su `/index-console.html` (`console/Console.tsx`, schede risorse, aziende,
  marchi, persone, posta, pannelli, prezzi IA, installazione). API in `/api/amministrazione/*`.
- **Stile**: **nessun file `.css`**. Gli stili sono inline in TypeScript con `var(--brand-x, #fallback)`; il punto
  di leva è `sws-editor/src/ui/base.ts` (190 righe: schede, pulsanti, campi). I 10 token `--brand-*` stanno in
  **tre posti da tenere sincronizzati**: `index*.html`, `theme.ts` (`SWS_FALLBACK`), `branding/`.
- **Dati dell'elenco progetti**: `api.listProjects()` (`api/client.ts:2559`) → `ProjectListEntry` (`types/index.ts`);
  lato Rust `sws-web/src/projects.rs`, `project_registry.rs`, `trash.rs`, `archivio.rs`. Vista griglia/lista in
  `localStorage["sws.welcome.vista"]`, cestino di 30 giorni, archiviati, raggruppamento per azienda.
- **Schermate esistenti** in `docs/manual/screenshots/` (`01_login.png`, `tutorial/T02-02-benvenuto.png`): vecchie.
  Mancano la console e gli elenchi utenti/dispositivi.
- **Lingue**: `sws-editor/src/i18n/it.json`, `en.json`. Le regole dell'editor (CLAUDE.md): WYSIWYG, una sezione per
  dato, il Save in alto a destra con barra verde.

## Semi assorbiti e dove vanno

| Seme | Fase | Destino del seme |
|---|---|---|
| `2026-11-22-modello-di-business` (parte «pagina iniziale», profili, contatti) | 1 | resta in `semi/`, la parte pagina iniziale passa qui |
| `2026-11-01-hmify` (parte sito, bottone login) | 1 | resta in `semi/`, rimando |
| `2026-11-14-ide-stile-vscode-residui` (barra di stato, altre disposizioni) | 3 | [archiviato](2026-11-14-ide-stile-vscode-residui.md) il 16-12-2026 |
| `2026-10-30-stile-grafico-di-progetto` | 4 | diventato [piano](../plans/2026-10-30-stile-grafico-di-progetto.md) il 16-12-2026 |
| `2026-11-03-libreria-simboli-piu-ricca` | 5 | resta [seme](../plans/semi/2026-11-03-libreria-simboli-piu-ricca.md): vuole le misure sul pannello |
| `2026-12-02-dissolvenza-fra-le-foto-del-simbolo` | 5 | diventato [piano](../plans/2026-12-02-dissolvenza-fra-le-foto-del-simbolo.md) il 16-12-2026 |
| `2026-11-11-oggetti-agganciati-all-area-della-cornice` | 5 | diventato [piano](../plans/2026-11-11-oggetti-agganciati-all-area-della-cornice.md) il 16-12-2026 |
| `2026-11-12-report-con-grafici-e-aspetto` | 6 | resta in `semi/` per il designer visuale, KPI, grafici nativi di Excel e riassunto dell'IA; il resto è fatto |
| `2026-11-13-sfondi-pesanti-e-precarico` | 6 | resta seme (avviso e precarico: funzione, non estetica) |
| `2026-11-12-planimetrie-3d-complete`, `2026-11-20-3d-viva-nel-viewer-web` | fuori | restano semi: strumento 3D, non aspetto |
| `2026-11-18-viewer-grafico-variabili-e-trend`, `…ricette-fasi-e-grafico` | fuori | restano semi: funzioni |

Fuori dal piano di proposito: i tre semi 3D/trend/ricette (sono funzioni), `sfondi-pesanti` (prestazioni).

## Le fasi

**Fase 0 — Pacchetto per Claude Design (prima di tutto).**
1. `LEGGIMI.md` di incarico: cosa si chiede, il pubblico (integratori e tecnici di impianto), i vincoli
   (it/en, i principi HMI/ISA-101, le quattro regole UI dell'editor, nessuna modifica alle API), cosa non toccare.
2. Schermate delle pagine attuali, fatte con Chrome sulla build locale: pagina iniziale, accesso, elenco progetti,
   nuovo progetto, console, Configurazione (una schermata per scheda principale), tema chiaro e scuro.
3. I sorgenti delle tre aree (elenco della sezione «Misure»), i file di lingua e `theme.ts`, ciascuno con una riga
   di spiegazione in un `INDICE.md`. Aggiunta: i dati che le pagine mostrano (forma JSON di elenco progetti,
   utenti, istanze).
4. Un elenco dei difetti noti, dalla viva voce del maintainer (domanda nella sessione).
5. Output: `sws/tmp/pacchetto-claude-design/` e lo zip accanto. Niente va in `docs/` tranne il piano.

Nel pacchetto va scritto un vincolo tecnico: niente CSS, gli stili sono inline TypeScript sui token `--brand-*`.
Claude Design deve quindi consegnare **token e specifiche**, non fogli di stile; l'integrazione passa da `ui/base.ts`.

**Fase 1 — FATTA il 07-12-2026 (ramo `feat/landing-page`), da collaudare nel cloud.** La radice `/` del gateway serve `public/presentazione.html`, il login sta su `/accedi`; solo fatti del prodotto. **Profili aggiunti il 07-12-2026**: quattro, valori indicativi, «prossimamente», «Avvisami» e «Contattaci» come `mailto:` (nessun dato salvato), supporto non presentato. Decisioni del maintainer: radice = sito, `/accedi` = login. Non provata su un gateway vero (serve podman): va vista alla prima dev nel cloud. Fase 1 — Pagina iniziale di sws.soligo.net e accesso.** Oggi la radice mostra il login dell'IDE. Si aggiunge una
pagina di presentazione davanti al login. Cosa fa SWS, i profili a confronto, la licenza in due
righe, registrazione, accesso, «avvisami». Prima la decisione su dove vive (gateway o sito statico, seme hmify) e
sul nome: da prendere con AskUserQuestion nella sessione di plan approfondita.

**Fase 2 — Pagina dei progetti. FATTA il 07-12-2026, da collaudare** (direzione A «Banco», scelta sul canvas https://claude.ai/artifact/8UstcZc64iBcGYiMXow9Y7; il canvas ha anche i token, la pagina iniziale e il viewer sul telefono, non ancora nel codice). Rifare `WelcomeScreen.tsx` col risultato di Claude Design: schede o tabella con
anteprima, ricerca e filtri, stato (versione, ultimo salvataggio; il pannello abbinato è escluso per decisione del 07-12-2026: quel legame non è registrato), azioni (apri, duplica ⧉,
nuovo, elimina), vuoto utile per il primo accesso. Si riusano le API di oggi; niente rotte nuove salvo necessità.

**Fase 2c — Il secondo giro con Claude Design: canvas fatto il 10-12-2026, da rivedere.** Dal pacchetto del 10-12 (`sws/tmp/pacchetto-claude-design/`), un canvas nuovo nell'account Claude della sessione: https://claude.ai/artifact/QAmbPtRqm7feJhpzDorW4o (il canvas del 07-12 sta in un altro account). Quattro pagine: editor e Configurazione (1440 e 1024, chiaro e scuro, menù, specifiche), operatore sul telefono (cinque tavole `op-*` diventate specifiche, con le funzioni nuove che chiedono), pagina iniziale (1440 e 390), note file per file. I sorgenti delle tavole sono in `sws/tmp/canvas-2c/`. Il prossimo passo: la revisione del maintainer sul canvas, poi un piano breve per ciascuna area prima del codice. **Aggiornamento 10-12-2026, sera**: canvas approvato dal maintainer, implementato in [`2026-12-10-fase-2c-implementazione.md`](2026-12-10-fase-2c-implementazione.md). **10-12-2026, notte**: 2b e 2c collaudate e in `main`.

**Fase 3 — CHIUSA il 16-12-2026.** La misura nel codice del 16-12-2026 dice che i residui sono già in `main` dalla
fase 2c (`494c9b41`, 10-12-2026): la barra di stato (`components/StatusBar.tsx`, voce «Barra di stato» del menù), la
terza disposizione «Concentrata» (`DISPOSIZIONI_IDE`), il log dal segmento «≡ N» della barra di stato, l'assistente
nella testata di ogni finestra (`AssistantButton.tsx`). Chat e log non sono voci della barra di attività: restano
cassetti. Il seme dei residui è in [archivio](2026-11-14-ide-stile-vscode-residui.md). Il testo di prima:

**Fase 3 — FATTA in parte il 07-12-2026 (ramo `feat/admin-menus`, annidato su `feat/landing-page`): console a gruppi e adattabile, pagina nell'indirizzo, menù utente con intestazione. L'albero di Configurazione non è stato toccato (nessun difetto noto). Restano la barra di stato e le altre disposizioni dell'IDE (seme `ide-stile-vscode-residui`) e il disegno di Claude Design.** Fase 3 — Menù e console amministrativi.** Raggruppare e ripulire `MainMenu`, `UserMenu`, `BarraIdentita`, la
console e le schede di Configurazione. Dentro: barra di stato in basso e disposizioni oltre a «Classica» e «VS Code»
(`DISPOSIZIONI_IDE` in `store/index.ts`, `IdePreferencesTab.tsx`).

**Fase 2b — I token del canvas nell'IDE (piano breve del 10-12-2026, decisioni del maintainer dello stesso giorno).**
Il canvas di Claude Design (pagina «A · stati e token») ha dei token che il codice non ha ancora. Questa fase li porta
nell'IDE.

*Misure (10-12-2026).*
- **Font**: l'IDE usa `system-ui` (radice in `App.tsx:998`, `WelcomeScreen.tsx:570`, `schermataAccesso.ts:20`,
  `index-console.html:35`, `public/presentazione.html`); il monospazio è `monospace` in 111 stili. IBM Plex non c'è
  sulla macchina. `public/fonts/font.css` è l'elenco dei font **dei sinottici** (DejaVu, DSEG…), uguale al pannello
  LVGL e controllato da `check_font.sh`: non si tocca.
- **Neutri** (`theme.ts`, `DARK_NEUTRALS`/`LIGHT_NEUTRALS`, stile «colorful»): scuro `bg #0f172a`, `surface #1e293b`,
  `border #475569`; chiaro `bg #f8fafc`, `border #cbd5e1`, `textMuted #576475`. Il canvas: scuro `surface #1b2639`,
  linea `#334155`; chiaro `bg #f5f7fa`, linea `#d8dee8`, `muted #475569`. I colori di stato sono quasi uguali; il verde
  `#4ade80` del canvas era già stato scartato il 06-09 (4,09 sul fondo verde, sotto AA).
- **Primario**: il marchio SWS (`SWS_FALLBACK` in `branding/index.ts`, `public/branding/sws/brand.json`) è `#DD5D21`:
  col bianco fa circa 3,6:1. Il canvas: `#c2500f` (col bianco 4,5:1). `index.html` ha ancora il blu `#3b82f6` di prima.
- **Ombre**: `--brand-ombra-card` in 2 punti (la card di `config/comuni.tsx:164`, il riquadro che si apre dalla barra
  di attività in `BarraAttivita.tsx:140`); altri 43 `boxShadow` su menù, finestre e popup.
- **Raggi**: `ui/base.ts` ha 4 su campi, pulsanti e avvisi, 6 sui pulsanti grandi, 8 sulle schede. 584 `borderRadius`
  nel codice.
- **Pagine della direzione A**: progetti (`WelcomeScreen.tsx`, `benvenuto/`), accesso (`LoginScreen.tsx`,
  `schermataAccesso.ts`, `accesso/`, `PrimoAmministratoreScreen.tsx`), console (`console/`), presentazione
  (`public/presentazione.html`, servita dal gateway alla radice). Circa 5500 righe.

*Le decisioni del maintainer (10-12-2026).*
1. Il font IBM Plex Sans e Mono arriva dai pacchetti npm `@fontsource/ibm-plex-sans` e `@fontsource/ibm-plex-mono`
   (OFL-1.1), dentro il bundle: mai da Google, perché pannelli e IDE in rete chiusa non lo raggiungono.
2. I bersagli da 44 px e la scala del testo 28/20/16/14/12 valgono **solo per le pagine della direzione A**. Editor e
   Configurazione restano densi e prendono font, colori e raggi.
3. Le card perdono l'ombra e si separano con la linea. Menù, finestre e popup che stanno sopra il contenuto tengono
   la loro ombra.
4. Il primario SWS passa a `#c2500f`, con `#b34708` per il passaggio del mouse. I marchi delle aziende non cambiano.

*La prova sulla pagina vera (10-12-2026).* Due IDE di prova affiancati, `main` e il ramo, con copie di tre progetti;
le foto con Playwright in `sws/tmp/token-canvas/`. Il maintainer: «non vedo grandi differenze ma 8468 [`main`] mi piace
di più». Poi ha scelto cosa tenere: **il font IBM Plex, l'arancio `#c2500f`, i 44 px e il titolo 28**. **I neutri del
canvas non entrano** (scuro `surface #1b2639` e linea `#334155`, chiaro `bg #f5f7fa`, linea `#d8dee8`, `textMuted
#475569`): restano quelli di oggi, perché erano l'unica differenza rimasta fra le due pagine. Il punto 3 qui sotto è
quindi superato.

*Il lavoro, in ordine (un ramo `feat/canvas-tokens` da `main`).*
1. **Font**: `pnpm add` dei due pacchetti. Un modulo `ui/fontIde.ts` importa solo i file latini dei pesi usati (Sans
   400, 500, 600, 700; Mono 400, 500). Lo importano `admin-main.tsx` e `console-main.tsx`, **non** `main.tsx` (il viewer
   del pannello resta com'è). Una costante `FONT_IDE` (`'IBM Plex Sans', system-ui, sans-serif, 'SWS Emoji'`) e
   `FONT_IDE_MONO` sostituiscono le radici dell'IDE e i `monospace` delle viste dell'IDE. **Mai** nei sinottici
   (`SvgCanvas`, `rasterizza.ts`, `font/famiglie.ts`, `TrendCanvas`) né nel viewer: lì vale la regola WYSIWYG con LVGL.
2. **Presentazione**: `presentazione.html` passa da `public/` a una entry di Vite, così prende il font dal bundle. Il
   gateway la cerca dove la cerca oggi (`dist/presentazione.html`); il test `presentazione.test.ts` segue il file.
3. **Neutri dello stile «colorful»**: scuro `surface #1b2639`; chiaro `bg #f5f7fa`, `textMuted #475569`. La linea
   (`border`) del canvas solo se il prima/dopo la fa vedere bene sui campi: altrimenti resta quella di oggi. I colori di
   stato restano (sono già quelli del canvas entro AA). Stessi valori in `index*.html`, `SWS_FALLBACK` e `brand.json`. I
   test di contrasto di `theme.ts` restano verdi.
4. **Primario**: `#c2500f` e `#b34708` in `SWS_FALLBACK`, `brand.json` e `index*.html` (via anche il blu `#3b82f6`).
5. **Ombre**: `--brand-ombra-card` diventa `none` nei due temi; un token nuovo `--brand-ombra-livello` per ciò che
   galleggia, usato dal riquadro della barra di attività. Gli altri 43 `boxShadow` non cambiano.
6. **Raggi** in `ui/base.ts`: 4 i campi, 6 i pulsanti, 8 i riquadri (avvisi ed errori passano da 4 a 8). Gli altri
   `borderRadius` non si toccano in questa fase.
7. **Direzione A**: 44 px di altezza minima per pulsanti, campi e righe toccabili; la scala del testo 28/20/16/14/12 e
   il mono 13 per versioni e misure. Due costanti in `ui/base.ts` (`TOUCH_MIN`, `TEXT_SCALE`, in inglese per la regola
   del codice) e le pagine che le usano.
8. **Prima/dopo** in `sws/tmp/token-canvas/`: progetti, accesso, console, presentazione, una scheda di Configurazione e
   l'editor, tema scuro e chiaro, fatti con Chrome sull'IDE di sviluppo. Il maintainer li guarda prima dello squash.
9. **Documenti**: questo piano, `CHANGELOG.md`, `NOVITA.yaml` (it/en), il manuale dove descrive l'aspetto.

*Stato a fine giornata (10-12-2026).* Fatti, sul ramo `feat/canvas-tokens`: i punti 1, 2, 4, 5, 6, 7 (il 3 è
superato). Il passaggio dall'arancio `#DD5D21` al `#c2500f` cambia anche il testo sopra il primario: da scuro a
chiaro. `pnpm build`, `check_static.sh`, type-check, lint e `vitest` sono verdi (un test aspettava l'inchiostro scuro:
aggiornato). Restano il punto 8 (le foto prima/dopo delle altre pagine, che il maintainer guarda prima dello squash) e la
revisione del maintainer. Le schermate del pacchetto nuovo per Claude Design (sotto) sono già fatte con questo ramo.

**Fase 2c — Il secondo giro con Claude Design (pacchetto del 10-12-2026).** Il maintainer ha Claude Design anche in un
altro posto, che non vede il canvas del 07-12. Il pacchetto nuovo è in `sws/tmp/pacchetto-claude-design/` (zip accanto;
quello del 07-12 è `pacchetto-claude-design-vecchio-0712`). Dentro: il canvas precedente (`canvas-precedente/`, con la
direzione A scelta e i token), le schermate di oggi col ramo dei token, i sorgenti aggiornati, e un `LEGGIMI.md` che dice
cosa è fatto, cosa è deciso, cosa è stato respinto (i neutri) e cosa si chiede ora: (1) testata dell'editor, barra di
stato, menù e Configurazione; (2) l'operatore sul telefono, dalle tavole `op-*` a specifiche costruibili; (3) la pagina
iniziale allineata al canvas. **Da qui riprende il lavoro**: il maintainer porta il pacchetto a Claude Design, e la
sessione dopo parte dal risultato.

*Compatibilità CasaDomotica*: nessuna. Il lavoro tocca solo l'IDE: nessuna chiave di `project.yaml`, nessun sinottico,
nessun pannello.

*Fuori da questa fase*: il viewer sul telefono (pagina «Operatore» del canvas), i 584 raggi sparsi nel codice, lo stile
«sober» (prende font e raggi, non i colori: sono quelli della persona).

**Fasi 4 e 5 — passate a piani loro il 16-12-2026**, dopo la sessione di plan: lo
[stile di progetto](../plans/2026-10-30-stile-grafico-di-progetto.md) (uno stile con nome per tutti i 40 tipi),
l'[aggancio all'area della cornice](../plans/2026-11-11-oggetti-agganciati-all-area-della-cornice.md) e la
[dissolvenza fra le foto](../plans/2026-12-02-dissolvenza-fra-le-foto-del-simbolo.md) (subito solo sul web). La
[libreria più ricca](../plans/semi/2026-11-03-libreria-simboli-piu-ricca.md) resta seme. Il testo di prima:

**Fase 4 — Stile grafico di progetto per tutti gli oggetti.** Un default di stile per tipo con sovrascrittura per
oggetto; decisione sul rapporto con `project.symbol_style`. Si cambia in web **e** LVGL insieme (WYSIWYG).

**Fase 5 — Simboli e sinottici.** Libreria più ricca (195 disegni, vincoli LVGL e leggibilità a 60–120 px),
dissolvenza fra foto, oggetti agganciati all'area della cornice.

**Fase 6 — CHIUSA il 15-12-2026** col piano [il report a sezioni](2026-12-15-report-a-sezioni.md) (fasi
R1-R5 in `main`, nella dev.51): grafici, riepiloghi, aspetto per report, anteprima PDF. Resta il collaudo RS-1…RS-12.
Il testo di prima:

**Fase 6 — Report.** Grafici, riepiloghi, aspetto configurabile (`ReportDef`, `sws-web/src/report/`).

Le fasi 1-3 sono la parte che il maintainer vuole vedere subito (fase 0 è il prerequisito). Le fasi 4-6 sono
lavoro grosso e vanno ciascuna in una sessione di plan dedicata, come dice il seme.

## Regole del repo da rispettare

- Un ramo alla volta, da `main`, uno per fase; squash e ramo eliminato.
- Compatibilità con CasaDomotica: nessuna chiave di `project.yaml` cambia nelle fasi 1-3; le fasi 4-6 portano
  l'elenco di cosa adeguare e si chiede il sì prima di toccarla.
- Ogni funzione visibile porta la prova in `examples/templates/sws-validator` (fasi 4-6) con it/en.
- Testi nuovi nei file di lingua, scritti con STE100 (80%); codice nuovo in inglese.
- File di lavoro in `sws/tmp/`, mai `/tmp`.

## Verifica

- Fase 0: aprire lo zip, controllare che `INDICE.md` elenchi ogni file e che le schermate mostrino le pagine vere.
- Fasi 1-3: `pnpm build`, `pnpm exec vitest run`, `./scripts/check_static.sh`, `cargo check`, `cargo test`;
  poi prova con `./scripts/start_editor_develop.sh` e Chrome, tema chiaro e scuro, it/en. Collaudo con `/test-changes`.
- Fasi 4-6: in più `check_demo_templates.sh` e la prova sul pannello LVGL.

## Prossimo passo

Scrivere il file in `docs/plans/`, aggiungere la riga a `docs/plans/README.md`, poi eseguire la fase 0 (il pacchetto)
e fermarsi per consegnarlo al maintainer.

