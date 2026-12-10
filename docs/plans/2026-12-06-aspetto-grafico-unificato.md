# Aspetto grafico unificato: pagina dei progetti, pagina iniziale, menù amministrativi e stile degli oggetti — piano

> **Stato: in corso** (06-12-2026). Richiesta del maintainer: unire i semi sull aspetto in un piano unico e rifare la pagina dei progetti, «esteticamente brutta e poco funzionale». Il design lo fa Claude Design, dal pacchetto della fase 0.

## Context

Il maintainer giudica la pagina dei progetti «esteticamente brutta e poco funzionale». Vuole rifarla, e con lei la
pagina iniziale di sws.soligo.net e i menù amministrativi. Vuole anche unire in un solo piano i semi sull'aspetto
sparsi in `docs/plans/semi/`. Per la parte di design userà **Claude Design**: serve un pacchetto di istruzioni e
file che gli si possa dare.

Nessun seme o piano esistente descrive questo pacchetto (cercato in docs, STATUS, tmp, git log il 06-12-2026).
Si crea qui.

Il piano nasce in `docs/plans/2026-12-06-aspetto-grafico-unificato.md` (regola «i piani stanno in docs/plans»).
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
| `2026-11-14-ide-stile-vscode-residui` (barra di stato, altre disposizioni) | 3 | archiviato quando la fase 3 è fatta |
| `2026-10-30-stile-grafico-di-progetto` | 4 | archiviato a fase 4 fatta |
| `2026-11-03-libreria-simboli-piu-ricca` | 5 | archiviato a fase 5 fatta |
| `2026-12-02-dissolvenza-fra-le-foto-del-simbolo` | 5 | archiviato a fase 5 fatta |
| `2026-11-11-oggetti-agganciati-all-area-della-cornice` | 5 | archiviato a fase 5 fatta |
| `2026-11-12-report-con-grafici-e-aspetto` | 6 | archiviato a fase 6 fatta |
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

**Fase 2c — Il secondo giro con Claude Design: canvas fatto il 10-12-2026, da rivedere.** Dal pacchetto del 10-12 (`sws/tmp/pacchetto-claude-design/`), un canvas nuovo nell'account Claude della sessione: https://claude.ai/artifact/QAmbPtRqm7feJhpzDorW4o (il canvas del 07-12 sta in un altro account). Quattro pagine: editor e Configurazione (1440 e 1024, chiaro e scuro, menù, specifiche), operatore sul telefono (cinque tavole `op-*` diventate specifiche, con le funzioni nuove che chiedono), pagina iniziale (1440 e 390), note file per file. I sorgenti delle tavole sono in `sws/tmp/canvas-2c/`. Il prossimo passo: la revisione del maintainer sul canvas, poi un piano breve per ciascuna area prima del codice.

**Fase 3 — FATTA in parte il 07-12-2026 (ramo `feat/admin-menus`, annidato su `feat/landing-page`): console a gruppi e adattabile, pagina nell'indirizzo, menù utente con intestazione. L'albero di Configurazione non è stato toccato (nessun difetto noto). Restano la barra di stato e le altre disposizioni dell'IDE (seme `ide-stile-vscode-residui`) e il disegno di Claude Design.** Fase 3 — Menù e console amministrativi.** Raggruppare e ripulire `MainMenu`, `UserMenu`, `BarraIdentita`, la
console e le schede di Configurazione. Dentro: barra di stato in basso e disposizioni oltre a «Classica» e «VS Code»
(`DISPOSIZIONI_IDE` in `store/index.ts`, `IdePreferencesTab.tsx`).

**Fase 4 — Stile grafico di progetto per tutti gli oggetti.** Un default di stile per tipo con sovrascrittura per
oggetto; decisione sul rapporto con `project.symbol_style`. Si cambia in web **e** LVGL insieme (WYSIWYG).

**Fase 5 — Simboli e sinottici.** Libreria più ricca (195 disegni, vincoli LVGL e leggibilità a 60–120 px),
dissolvenza fra foto, oggetti agganciati all'area della cornice.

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

