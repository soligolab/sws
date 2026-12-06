# Impostazioni del progetto in una pagina, preferenze dell'IDE nell'account, il pannello nella finestra del deploy

> **Stato: fatto, da collaudare** (04-12-2026, ramo `feat/project-settings-page`, annidato su
> `feat/validator-dev23`). Sessione di plan dello stesso giorno, quattro decisioni del maintainer.

## Contesto

Richieste del maintainer del 04-12-2026, mentre preparava il validatore per il WP630:

1. Le impostazioni del progetto stanno in tre posti: la finestra «Project settings…» (motore, formato, cornice,
   visualizzazione), la scheda «Device › Screen and access» (schermo intero, fps, luce, beep, pannello di controllo) e
   la scheda «Project › ⚙ Settings», che è solo un riepilogo. «Full-screen viewer» non si raggiunge dal bottone
   «Project settings».
2. Le preferenze dell'IDE stanno nel `localStorage` del browser: cambiano a ogni PC e a ogni progetto del cloud (ogni
   progetto ha il suo prefisso). Devono seguire l'account.
3. La finestra «Before the deploy» non dice a quale pannello si sta per mandare il progetto.

Decisioni del maintainer (04-12-2026): la pagina unica è **Project › Project settings**; la finestra si toglie; nella
finestra del deploy nome, indirizzo e i dati letti dal pannello; il lavoro si annida su `feat/validator-dev23`.

Ramo: `feat/project-settings-page`, da `feat/validator-dev23`. Tre commit, uno per parte.

## Parte 1 — La pagina unica «Project settings»

**Cosa cambia**
- La scheda `impostazioni` (ramo `progetto`) diventa la pagina vera. Etichetta `config.tabs.impostazioni`:
  «Project settings» / «Impostazioni progetto».
- La scheda `screen` si toglie da `SCHEDE` (`config/schede.ts:118`), da `COMPONENTI` (`config/ConfigView.tsx`) e da
  `VOCI_SINISTRA` (`editor/LeftPanel.tsx:2452`). Il file `config/schede/DeviceScreenTab.tsx` si elimina. Un hash
  vecchio `#config/screen` porta a `impostazioni` (in `App.tsx:506-536`, prima di `eSchedaValida`).
- `ImpostazioniProgettoTab.tsx` perde il riepilogo `<dl>` e mostra, in sezioni con titolo, i componenti che esistono
  già (nessun campo nuovo, nessun duplicato):
  1. Motore: `ProjectTargetSettings`;
  2. Formato predefinito: `FormatoPredefinitoProgetto` (con «Cambia risoluzione…»);
  3. Cornice predefinita: `CampoCornice`;
  4. Visualizzazione e pagina iniziale: `ProjectPageLayoutSettings`;
  5. Viewer a schermo intero, fps, luce e cicalino, pannello di controllo: `DeviceScreenSettings`
     (`editor/DeviceScreenSettings.tsx`), intero.
- I quattro componenti del punto 1-4 oggi sono dentro `editor/EditorShell.tsx` (righe 596, 2954, 3004): si spostano
  in un file nuovo `editor/ProjectSettingsSections.tsx`, così la scheda non importa `EditorShell`.
- La finestra si toglie: `ImpostazioniProgetto` e `apriImpostazioniProgetto` (`EditorShell.tsx:3133-3211`) spariscono.
  I tre bottoni «Project settings…» (`RiepilogoProgetto` in `EditorShell.tsx:3085`, `ProprietaCornice.tsx:103`) e
  `useImpostazioneIniziale` (progetto nuovo vuoto) chiamano `navigateToConfig("impostazioni")`.
  `chiudiImpostazioneIniziale` si chiama alla prima apertura della pagina.
- Ruoli: la pagina resta visibile a tutti (come oggi `impostazioni`); per chi non è Admin i campi sono spenti
  (`<fieldset disabled>`) con il testo `shell.soloAdminProgetto`. Le rotte sono già solo Admin.
- Salvataggio: resta immediato, campo per campo, come oggi (`portaBozza: false`). Il Save della testata non entra.

**Da adeguare**
- Test: `pannelloPagina.test.tsx` (blocco «la finestra Impostazioni progetto» → la pagina), `applicaATutte.test.tsx`,
  `pannelloSinistro.test.tsx` (elenco delle schede, visibilità nel cloud di `screen`), `ricercaGlobale.test.ts`,
  `icona.test.tsx`. Test nuovo: la scheda mostra il checkbox dello schermo intero e il motore; il bottone del pannello
  proprietà apre la scheda.
- Documenti: `docs/manual/04_editor_guide.md` (righe 264-271, 585), `docs/manual/17_sicurezza.md:162`,
  `docs/manual/T02_progetto_vuoto.md:76`, `docs/HOWTO.md:599, 723`: «Istanza → Device → Schermo e accesso» diventa
  «Progetto → Impostazioni progetto».
- CasaDomotica: nessuna chiave di `project.yaml` cambia. Niente da adeguare.

## Parte 2 — Le preferenze dell'IDE nell'account

Nessun problema di logica: il magazzino per account esiste già (`identita.db`, usato da «My AI keys»). Quindi le
preferenze restano in «Preferences › 🎛 IDE Preferences», e si salvano nell'account.

**Quali**: tema (`sws.theme`), lingua (`sws.uiLang`), stile e colori sobri (`sws.ide.style`, `sws.ide.soberColors`),
disposizione (`sws.ide.disposizione`), misura delle icone (`sws.ide.misuraIcone`), scorciatoie (`sws.scorciatoie`).

**Server** (sul modello di `ai-preferences`)
- `sws-identita/src/lib.rs`: tabella `ide_preferences (user_id PRIMARY KEY, json TEXT, updated_ms)`; due funzioni
  leggi/scrivi accanto a quelle di `ai_keys.rs`.
- `sws-web`: `GET /api/identity/ide-preferences` → `{prefs: {...} | null}` e `PUT` con `{prefs}`, nel gruppo
  `self_service` (`router.rs:1463-1480`), utente da `user_of` come in `sws-web/src/ai_keys.rs`. Il corpo è un oggetto
  JSON opaco con limite di 32 KB; il server non interpreta le chiavi.

**IDE**
- `api/client.ts`: le due chiamate, e il percorso aggiunto a `sulGateway()` (righe 1012-1029), così dal progetto del
  cloud vanno al gateway.
- File nuovo `auth/accountPreferences.ts`:
  1. dopo il login (dove `profiloUtente.ts` chiama `whoami`) legge le preferenze dell'account;
  2. se ci sono, le applica con i setter che esistono (`setThemeMode`, `setUiLang`, `setIdeStyle`, `setSoberColors`,
     `setDisposizioneIde`, `setMisuraIcone`, registro delle scorciatoie): **l'account vince sul browser**;
  3. se l'account è vuoto, carica una volta quelle del browser;
  4. a ogni cambio di una preferenza, un PUT ritardato di 1 s con tutto l'oggetto.
- Il `localStorage` resta: è la copia che dà il tema giusto prima del login, ed è l'unico posto quando l'account non
  c'è (IDE locale senza utenti: il server risponde 404 e l'IDE resta in locale, in silenzio).
- `IdePreferencesTab.tsx`: una riga in cima dice dove si salvano («nel tuo account» / «in questo browser»). Il testo
  vecchio `cfgUi.notaPreferenze`, che parla di un assistente che non c'è più, si riscrive.
- Lingua e tema del menù utente (`UserMenu.tsx`) usano gli stessi setter: seguono l'account senza altre modifiche.

**Test**: Rust, lettura/scrittura e limite del corpo (accanto ai test di `ai_preferences`); vitest
`accountPreferences.test.ts` (l'account vince, primo caricamento dal browser, 404 → locale, PUT al cambio).

## Parte 3 — Il pannello nella finestra «Before the deploy»

- `store/DomandeDeploy.tsx`, `FinestraDomandeDeploy`: un riquadro in cima, prima dell'introduzione
  (`data-testid="deploy-pannello"`), ben visibile:
  - subito: **nome** con `etichettaDispositivo(remoteUrl, registrati)` (`ws/remoteLogStream.ts:37`, con le etichette
    di `api.listDevices()`) e **indirizzo** (`remoteUrl` dallo store);
  - appena arriva `api.remoteGetSystemStatus()` (`client.ts:2719`): **hostname**, **versione del runtime**,
    **progetto attivo**. Se la lettura fallisce restano nome e indirizzo.
- Modello e seriale non si mostrano come campi: nessuna rotta li dà. L'hostname (`wp630-…`) porta il modello.
- i18n nuovi in `cfg`: `deployPannelloTitolo` («You are sending to» / «Stai inviando a»), e le tre etichette.
- Test: `tests/domandeDeploy.test.tsx`, due casi (nome e indirizzo subito; i dati letti; lettura fallita).

## Chiusura

- `CHANGELOG.md` sotto `[Unreleased]`; `NOVITA.yaml`, tre voci in italiano e inglese.
- Validatore (`examples/templates/sws-validator/README.md`): le voci che dicono «Screen and access» cambiano posto.
- Controllo delle voci di `docs/COLLAUDI_IN_SOSPESO.md` che nominano le due schede (625, 1017, 1019).

## Verifica

1. `cargo check`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
2. `pnpm build`, `pnpm lint`, `pnpm type-check`, `pnpm exec vitest run`.
3. `./scripts/check_static.sh`.
4. A mano con `./scripts/start_editor_develop.sh`: il bottone del pannello proprietà apre «Project settings»; lo
   schermo intero si spunta lì; un progetto nuovo vuoto apre la pagina; `#config/screen` porta alla pagina.
5. Nel cloud (dopo una dev): cambio tema e disposizione in un progetto, apro un altro progetto e un altro browser: le
   preferenze sono le stesse.
6. Deploy di un progetto con un altro nome verso il WP630: la finestra mostra nome, indirizzo, hostname, versione e
   progetto attivo.
7. Collaudo del maintainer con `/test-changes`, poi squash nel ramo padre.

## Com'è andata (04-12-2026)

- **Parte 1**: come da piano, con due differenze.
  1. Il primo avvio di un progetto nuovo vuoto: il piano diceva di chiudere l'impostazione iniziale alla prima
     apertura della pagina. Così il formato andava sulle pagine prima della scelta. Ora la pagina mostra un riquadro
     con il testo del primo avvio e il bottone «Fatto», che fa quello che faceva la chiusura della finestra.
  2. `SceltaMisura`, `INPUT` e `LABEL` restano in `EditorShell.tsx` (li usa anche il pannello della pagina) e
     `ProjectSettingsSections.tsx` li importa da lì: una dipendenza in un verso solo.
- **Parte 2**: come da piano. Il magazzino controlla solo misura e forma dell'oggetto; il JSON lo legge `sws-web`
  (`sws-identita` non ha `serde_json` fra le dipendenze).
- **Parte 3**: come da piano. **Limite**: il riquadro è nella finestra delle domande. Un deploy con una sola domanda
  semplice usa ancora la finestra di conferma breve, senza riquadro; un deploy senza domande non apre finestre.
- **Da collaudare** (su una dev, nel cloud):
  1. il bottone «Impostazioni progetto…» del pannello della pagina apre la scheda; lì si spunta lo schermo intero;
  2. un progetto nuovo vuoto apre la scheda col riquadro del primo avvio; «Fatto» porta all'editor;
  3. un utente non Admin vede i campi spenti;
  4. tema e disposizione cambiati in un progetto si ritrovano in un altro progetto e in un altro browser;
  5. il deploy di un progetto con un altro nome verso il WP630 mostra nome, indirizzo, nome host, versione e progetto.
