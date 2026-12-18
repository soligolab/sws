# scripts/

Helper locali per il PoC SWS. Non necessari in produzione o CI.

## Architettura dei due script

```
DISPOSITIVO (panel, server):         PC SVILUPPATORE:
  ./scripts/start_runtime.sh           ./scripts/start_editor.sh
  ├─ 8080  HTTP cert-acceptance         ├─ 8090  HTTP cert-acceptance
  ├─ 7443  viewer operatori             └─ 8460  IDE locale
  └─ 7444  IDE/admin remoto                  ↕ "Connetti runtime"
        (sui dispositivi spediti: solo
         gestione remota, nessun IDE —
         `--no-admin`, vedi sotto)

  progetto in .run/projects/           progetto in .run-editor/projects/
  ── quello in servizio ──             ── una copia, separata ──
```

I due script usano range di porte separati per poter girare sulla **stessa
macchina** senza conflitti (es. dev locale con runtime + editor in parallelo).

### Su quale progetto si scrive, che non è la stessa cosa nei due casi

È lo **stesso binario** in entrambi i casi: l'unica differenza è che
`start_editor.sh` non passa `--viewer-port` (vedi
`docs/adr/0003-editor-runtime-same-binary.md`). Ne segue una cosa che vale la pena
sapere prima di premere Salva:

- **IDE sulla 7444 di un dispositivo** → si modifica il progetto **dell'impianto in
  servizio**, sul filesystem del dispositivo, e il salvataggio ne ricarica sorgenti
  e allarmi *senza riavvio e senza conferma*. L'IDE lo segnala con un marcatore in
  testata.
- **IDE sulla 8460 del PC** → si modifica una cartella locale. Il dispositivo ne ha
  una copia, che si aggiorna solo col **Deploy** (bundle intero); nessun endpoint
  scrive un singolo file di progetto sul dispositivo.

In entrambi i casi il motore gira per intero: anche l'editor sul PC apre le
sorgenti del progetto che carica, valuta gli allarmi e manda le notifiche. Non è un
«editor spento» — vedi `OPEN_QUESTIONS.md` Q8.

## Dove stanno i progetti (Q46)

Il runtime legge `--projects-root`, oppure la variabile `SWS_PROJECTS_ROOT`; senza né
l'uno né l'altra usa **`~/sws_projects`** — fuori dal repo, così un clone pulito non porta
con sé i progetti di qualcuno e un `git clean` non li cancella. Il selettore di cartelle
della WelcomeScreen, «nuova cartella» e `parent_path` non escono da lì.

I due script di sviluppo qui sotto passano `.run/projects` e `.run-editor/projects`
(gitignored) come sempre; se imposti `SWS_PROJECTS_ROOT` nell'ambiente la usano.

## `start_runtime.sh` — runtime sul dispositivo

Avvia il binario Rust con **tutte e tre** le porte:
- `8080` — HTTP (no TLS): pagina di aiuto per accettare il certificato self-signed
- `7443` — viewer per operatori e kiosk (accesso anonimo)
- `7444` — IDE/admin remoto (accesso autenticato, Supervisor/Admin)

**Attenzione a una differenza fra questo script e i dispositivi.** Dal 2026-09-02
i deploy (yocto, generic-linux, container) partono con **`--no-admin`**: la porta
7444 resta e serve solo la gestione remota che l'editor chiama — deploy, pull,
backup, utenti, datastore, tutto autenticato — e **non serve nessun IDE**. Qui il
default resta l'IDE completo, perché lo stack di sviluppo serve anche a lavorare
su quello; per provare la postura vera:

```sh
./scripts/start_runtime.sh --no-admin
```

La guardia `./scripts/check_no_admin.sh` confronta le due modalità sullo stesso
binario e verifica entrambi i versi: che l'IDE non ci sia, e che il deploy ci sia
ancora.

Auto-apre il progetto `default` se esiste in `.run/projects/default/`.

```sh
./scripts/start_runtime.sh                # instance 1: 7443/7444, dati .run/
./scripts/start_runtime.sh --instance 2   # instance 2: 7445/7446, dati .run-2/
```

### Dove vive lo stato

```
.run/
├── config/    # tls.crt + tls.key (solo se il TLS è stato attivato dall'IDE)
├── projects/  # progetti (uno per sottodirectory)
│   └── default/
│       ├── project.yaml
│       ├── synoptics/
│       └── users.yaml
└── logs/      # file JSONL ruotati per data
```

L'albero `.run/` è in `.gitignore`. Per ripartire da zero:

```sh
rm -rf .run && ./scripts/start_runtime.sh
```

### Certificato TLS (opzionale)

Il runtime parte in **HTTP plain** di default: nessun certificato, nessuna pagina di
accettazione, primo accesso diretto su `http://localhost:7444`. `localhost` è sempre un
"secure context" nei browser moderni, quindi l'IDE funziona senza TLS.

Il TLS si attiva **su richiesta** dall'IDE: **Configurazione → Istanza → Device → Stato → Certificato TLS**:
- **Genera self-signed** — crea `config/tls.crt`+`tls.key` e riavvia in HTTPS.
- **Carica cert+key** — carica un certificato firmato (es. CA aziendale), validato lato server.
- **Disabilita TLS** — rimuove i file e torna in HTTP.

La modalità è determinata dalla **presenza** di `config/tls.crt` all'avvio (gli script passano
`--http-port` solo quando il cert esiste). Quando il TLS è attivo, accetta il self-signed così:

```sh
curl -k https://localhost:7443/cert -o sws.crt   # scarica il cert per i trusted del browser
curl -k https://<ip>:7443/cert -o sws.crt         # da un altro PC sulla LAN
```

### Verifica che sia vivo

```sh
curl -k https://localhost:7443/health   # → "ok"
curl -k https://localhost:7444/health   # → "ok"
curl -k https://localhost:7443/api/tags
```

### End-to-end tests (Playwright)

Il suite Playwright si trova in `sws-editor/e2e/`. Avviare il runtime prima:

```sh
# Terminal A
./scripts/start_runtime.sh

# Terminal B (prima volta — scarica Chromium ~150 MB)
cd sws-editor && npx playwright install chromium

# Terminal B (ogni run)
cd sws-editor && pnpm test:e2e        # headless
cd sws-editor && pnpm test:e2e:ui     # debug UI
```

### `banco_tubi.sh` — l'assistente sul banco fisso dei tubi d'acciaio

Il banco di G1 (piano `docs/archive/2026-11-10-assistente-secondo-giro.md`): copia il progetto vuoto
`tests/fixtures/ai-bench/tubi-acciaio/` in `sws/tmp/banco-tubi/<ora>/`, avvia un IDE usa e getta sulla
8680 (`APORT=` per cambiarla), crea l'amministratore, lancia `e2e/chat-tubi.spec.ts` e spegne l'IDE.

```sh
./scripts/banco_tubi.sh          # agente finto (sinottico-tubi.json): gratis, ~15 s
./scripts/banco_tubi.sh --vero   # modello vero, A PAGAMENTO: chiavi e modello di .run-editor/config
```

Con `--vero` il test fa la persona (dopo le bozze risponde «procedi») e nella cartella della prova restano
il resoconto del runtime (`misure/`), la foto della pagina (`pagina.png`) e i conteggi (`conteggi.json`):
il materiale per il giudizio da 1 a 5. Vuole `cargo build -p sws-runtime` e `pnpm --dir sws-editor build`
aggiornati.

### `check_viewer_layout.sh` — barre di scorrimento sul pannello

Verifica che il viewer non produca barre di scorrimento su un pannello 1280×800
(il WP620), con e senza la barra superiore. Si avvia da solo: crea un runtime
temporaneo, un progetto da template con le pagine portate a 1280×800, e misura
col browser di Playwright.

```sh
pnpm --dir sws-editor build     # serve la dist compilata
cargo build -p sws-runtime
./scripts/check_viewer_layout.sh
```

Esce 0 solo se non c'è nessuna barra in **nessuna** delle quattro configurazioni
(chrome visibile, chrome nascosto, finestra più piccola della pagina, finestra
più grande). Esiste perché le tre barre che si vedevano sul dispositivo avevano
tre cause indipendenti e "pochi pixel di troppo" non si notano a occhio:
misurare è l'unico modo di sapere se sono tornate.

### `check_spa_autoreload.sh` — il pannello prende la SPA nuova?

Verifica che il viewer si ricarichi da solo quando sul dispositivo arriva un
frontend aggiornato (cioè dopo un `install-container.sh --pull` che porta
un'immagine con la SPA nuova; fino al 2026-07-30 era `--www-only`, quando la
SPA viaggiava a parte). Simula il deploy rinominando il chunk di entry con un
hash diverso — lo stesso segnale che Vite produce a ogni build — e controlla
che la pagina si ricarichi servendo il bundle nuovo.

```sh
pnpm --dir sws-editor build
cargo build -p sws-runtime
./scripts/check_spa_autoreload.sh     # dura ~45 s: l'intervallo del watcher è 30 s
```

Esiste perché sul WP620 il pannello ha continuato a mostrare la versione vecchia
dopo un aggiornamento, e lì non c'è nessuno che possa premere ricarica: "il
deploy è andato" non significa "il pannello sta mostrando la versione nuova".

### `check_discover.sh` — "Cerca runtime" dice la verità?

Avvia due runtime in sequenza, uno dichiarato in container e uno nativo, e
controlla su `GET /api/discover` tre cose: che la proprietà `container` valga
quello che deve, che il runtime compaia **una volta sola**, e che l'indirizzo
offerto non sia `127.0.0.1`.

```sh
cargo build -p sws-runtime
./scripts/check_discover.sh          # 3 giri, ~30 s
GIRI=10 ./scripts/check_discover.sh  # più giri quando si tocca discover.rs
```

I giri multipli non sono zelo: il difetto dell'indirizzo era intermittente e con
una sola esecuzione passava comunque due volte su tre. In sequenza e non in
parallelo perché l'istanza mDNS prende il nome dall'hostname — due runtime sulla
stessa macchina si annuncerebbero con lo stesso nome.

---

## `session_start.sh` — la prima cosa, prima di riprendere il lavoro

```bash
./scripts/session_start.sh        # riporta, e chiede una conferma per caso
./scripts/session_start.sh -y     # accetta tutto ciò che avrebbe proposto
./scripts/session_start.sh --no-fetch   # senza rete
```

Confronta la macchina con origin e propone il rimedio giusto per ciascun caso
comune, poi chiude dicendo da dove si riprende (la prima sezione di `STATUS.md`
sotto «Da fare nella prossima sessione»). Nato dal 2026-09-02, quando la ripresa
è andata storta due volte nella stessa sessione in due modi che `git pull` non sa
raccontare — vedi la nota sulla riscrittura della storia in `STATUS.md`:

- **`main` divergente con un commit locale che non aggiunge niente**: la versione
  pre-riscrittura di lavoro già su origin. `git pull` si ferma e chiede come
  riconciliare, e nessuna delle tre risposte che suggerisce è quella giusta —
  merge e rebase porterebbero dentro il doppione.
- **tag rifiutati**: `git fetch --tags` senza `--force` li lascia puntati alla
  storia vecchia, quindi `git describe` mente. Si vede solo sui tag vecchi:
  quelli nuovi passano, ed è facile crederlo risolto.

**Cosa non fa, e sono garanzie non omissioni:** non pusha (la regola 1 di
`CLAUDE.md` vuole un'istruzione esplicita, e una conferma in un `[y/N]` non è
un'istruzione), non cancella rami, non tocca l'albero se è sporco, e **non fa
`reset --hard` se i commit locali portano contenuto che origin non ha** — in quel
caso offre solo un ramo di salvataggio e dice perché. `-y` non allarga cosa
propone: la prova sull'albero resta condizione necessaria.

La distinzione fra i due casi divergenti è `git diff --quiet <upstream> <ramo>`:
alberi identici significa che quei commit non aggiungono contenuto. È la sola
cosa che autorizza il reset, e `check_session_start.sh` la difende fabbricando
sette stati in un repo temporaneo — il caso che conta è il quinto, che verifica
che del lavoro vero **non** venga resettato.

> Le guardie che vogliono uno stack acceso non le lancia nessuno, ed è così che tre di loro sono
> rimaste rotte per mesi senza che si sapesse. **`./scripts/verifica_completa.sh`** le lancia tutte
> (`--solo-stack` per le sole con stack): dura minuti, non secondi, e gli elenchi li legge da
> `check_static.sh` invece di copiarli.

**Come entra una guardia nel runtime che alza.** Dal 06-10-2026 l'IDE chiede le credenziali,
dall'11-10-2026 un pannello senza utenti è «da abbinare» e risponde 401 a tutto. Il 14-10-2026
erano rosse per questo 31 guardie su 33. Le regole da allora:

- una guardia che **non** prova l'autenticazione passa `--senza-autenticazione` al runtime;
- una che la prova non può (il flag spegne anche gli utenti che vuole vedere al lavoro): include
  `scripts/accesso_guardie.sh` ed entra come una persona, con `primo_amministratore_ide` (il
  codice di primo accesso dal log) o `abbina_pannello` (il codice di `abbinamento.json`).

## `check_static.sh` — le guardie che girano su file fermi

Una parte gira su file fermi (YAML, sorgenti, tabelle, unit systemd, e un repo
git in una directory temporanea) e finisce in pochi secondi; le altre vogliono un
runtime in ascolto, podman o un dispositivo.

> I numeri in questa pagina invecchiano a ogni guardia nuova, e sono già stati
> sbagliati **due** volte — la seconda proprio qui, dove il titolo diceva nove e
> l'elenco ne portava otto. Per questo non ce ne sono più: il conto vero lo fa
> lo script: i suoi due elenchi devono
> coprire **tutti** i `check_*.sh` presenti, e se ne compare uno non classificato
> `check_static.sh` **fallisce**. Se questa riga e lo script non concordano,
> ha ragione lo script.

```bash
./scripts/check_static.sh     # esce != 0 se una qualsiasi fallisce
```

Da lanciare a ogni fine sessione, insieme a `cargo test` e `pnpm build`. Nessuno
le lanciava tutte: a fine giornata se ne ricordavano sei, per nome, a memoria —
e una guardia che non viene lanciata è codice morto che dà l'illusione di una
rete di sicurezza.

Quelle che girano su file fermi:

| Guardia | Cosa impedisce |
|---|---|
| `check_libreria_simboli.sh` | la libreria di simboli SCADA non è quella del generatore: SVG ritoccati a mano, materiali fuori tabella, parti non dichiarate, un builtin storico senza sostituto, etichette mancanti |
| `check_lvgl_types.sh` | il badge «L» della palette mente sui tipi che il pannello disegna |
| `check_lvgl_parity.sh` | campi dichiarati nel modello e mai disegnati dal motore |
| `check_vendor_patches.sh` | le patch al sorgente C vendored spariscono a un aggiornamento |
| `check_licenze.sh` | una dipendenza con una licenza non ammessa entra senza che nessuno lo veda (GPL, AGPL e LGPL passano solo dentro un OR con una licenza ammessa; OFL, CC0 e CC-BY solo per font e immagini), oppure `THIRD-PARTY-NOTICES.txt` resta indietro rispetto a `Cargo.lock`, `pnpm-lock.yaml` o `third-party/`. Rigenera il fascicolo e lo confronta byte per byte, in circa 7 s e senza rete. Lancia anche i test dello script (`tests/python/`) e i suoi (`tests/shell/licenze.sh`). Controlla anche che immagine, Tiny TY e `build_deploy.sh` copino il fascicolo e che `build_dev.sh` e `build_rc.sh` lancino la guardia. Le regole sono in `third-party/README.md` (17-12-2026) |
| `check_templates.sh` | i template restano indietro rispetto al runtime |
| `check_demo_templates.sh` | i due gemelli "Demo Items" divergono fra loro |
| `check_fixture_template.sh` | la guardia `tests/dipendenzeComplete.test.tsx` gira su oggetti che i template non hanno più. La guardia monta ogni oggetto di `demo-items-web`, `demo-items-lvgl`, `grid-playground` e `montagna-rinnovabile` e controlla che legga solo i tag dichiarati da `dipendenzeOggetto` (un tag non dichiarato il filtro di pagina non lo chiede, e l'oggetto resta fermo). Gli oggetti arrivano da `sws-editor/tests/fixtures/oggettiTemplate.json`, scritta da PyYAML perché in `node_modules` un parser YAML non c'è; questa guardia la confronta coi template. `--aggiorna` la riscrive (piano «viewer leggero», 09-11-2026) |
| `check_systemd_units.sh` | trappole note nelle unit che spediamo: condizioni di livello che fanno ciclare una unit, `.path` verso unit inesistenti, `ExecStart=` relativi |
| `check_synoptic_schema.sh` | `synoptic_schema.rs` resta indietro rispetto alle sue quattro fonti, e l'assistente IA riceve un vocabolario che non è più quello vero |
| `check_session_start.sh` | `session_start.sh` perde lavoro o tace su una release a metà: reset su commit locali che origin non ha, tag lasciati sulla storia vecchia, **tag di versione che origin non ha** (prova anche che non li pushi da sé), avanzamenti ad albero sporco |
| `check_novita.sh` | le **Novità** che viaggiano nell'immagine e che il pannello e l'IDE mostrano prima di aggiornare (`NOVITA.yaml` → etichette `net.soligo.sws.novita.{it,en}` e `.compat.{it,en}`): ogni voce ha italiano e inglese, sta in 220 caratteri, e la versione dichiarata ha le sue voci; su un file finto, una `-rc` legge la release a cui porta e gli avvisi di compatibilità escono da soli. Nata il 28-09-2026 al posto di `check_changelog_etichetta.sh`, quando il maintainer ha trovato illeggibile il CHANGELOG mostrato sul pannello (63 000 caratteri). Provata rossa togliendo l'inglese a una voce |
| `check_documenti.sh` | una scheda delle domande aperte sparisce in uno spostamento fra file vivo e archivio, un numero viene riusato o bucato, un rimando «Qn» di STATUS/TESTING_GUIDE/codice smette di risolvere, o una scheda entra in archivio senza il timbro di verifica |
| `check_off_page.sh` | «fuori pagina» diventa due definizioni diverse: la tabella di casi di `sws-core/src/geometry.rs` e quella di `sws-editor/src/pageLayout.ts` devono coincidere, e i due crate devono chiamare `is_off_page` invece di riscriverlo |
| `check_contrasto.sh` | una scritta dell'IDE diventa illeggibile in uno dei due temi. Nasce da una segnalazione del maintainer: col tema chiaro sparivano **63 testi**, alcuni con contrasto 1,0 — dello stesso identico colore dello sfondo. Provoca anche la banda d'avviso, che in un caricamento normale non compare e quindi non verrebbe mai misurata |
| `check_simboli_lvgl.sh` | un simbolo della libreria **blocca** il viewer LVGL o non disegna niente. Nasce dal `boiler`, che da solo su una pagina piantava il viewer per sempre — schermo nero sul pannello, nessun errore — perché la sua fiamma era un poligono concavo e `lv_canvas_draw_polygon` di LVGL 8 su un concavo non termina. Un blocco non fallisce: **aspetta**, quindi serve un limite di tempo, e nessun test normale poteva vederlo |
| `check_sonda.sh` | la sonda del dispositivo (Q52, `deploy/container/sonda-dispositivo.sh`) smette di girare con `sh -s` — bashismi, un comando che legge stdin, righe che non sono `SONDA chiave=valore`; la si esegue su questo PC come file e da stdin |
| `check_password_browser.sh` | una password torna in `localStorage`/`sessionStorage` (chiave o valore che nomini pass/pwd), `SavedDevice` riacquista il campo `pass`, o la pulizia delle password vecchie sparisce dall'avvio — fino al 2026-09-09 l'IDE ne salvava tre famiglie in chiaro |
| `check_barra_allarmi.sh` | `alarm_banner` torna a comportarsi in due modi: la funzione `nellaBarra` (web, `AlarmBanner.tsx`) e `nella_barra` (LVGL, `lvgl_render.rs`) smettono di nominare gli stessi stati ISA, o `alarm_bell`/`alarm_viewer` lasciano il filtro su `active` — fino all'11-09-2026 il web mostrava i non confermati e il pannello gli attivi |
| `check_target_progetto.sh` | **(con stack)** cambiare il motore di rendering dall'IDE smette di arrivare al pannello: la rotta `PUT /api/project/target` risponde 204 e scrive `project.yaml`, ma il runtime (in modalità dispositivo) non cambia il motore voluto in `/api/system` → `display` — e lo schermo del pannello non commuta. Prova anche che «web» si scriva come **assenza** del campo e che un motore sconosciuto sia rifiutato senza toccare il progetto. Dal 29-09-2026 legge lo stato del runtime invece del file `display-target`, che non si scrive più |
| `check_i18n_parita.sh` | il web e il viewer LVGL traducono due insiemi DIVERSI di campi, e il difetto si vede solo in campo: un progetto tradotto bene mostra `{{chiave}}` sul pannello e il testo giusto nell'IDE. Estrae le due liste dal codice (`projectI18n.ts` e `lvgl_render.rs`) e le confronta; tiene anche il conto dichiarato del testo visibile che non traduce nessuno dei due. Il 15-09-2026 le liste divergevano di dieci campi, sette dei quali il pannello disegna davvero |
| `check_testi_sistema.sh` | il testo di sistema — «Ora», «sì», «N/D», il titolo di una notifica — torna a divergere fra il pannello LVGL, le notifiche e il viewer web. La fonte è `tests/fixtures/testi-sistema.json`; la guardia verifica che ogni nome di voce e ogni parola tradotta compaiano tali e quali in `sws-core/src/testi_sistema.rs` e in `sws-editor/src/i18n/testiSistema.ts`, e che `viewerChrome.*` non sia tornato nei cataloghi dell'IDE. Fino al 18-09-2026 il web aveva otto di queste parole in due lingue e seguiva la lingua dell'IDE: un tedesco leggeva «Zeit» sul vetro e «Time» nel browser |
| `check_colori.sh` | i colori predefiniti tornano a vivere in quattro posti. La fonte è `tests/fixtures/colori-predefiniti.json` (specchiata in `sws-editor/src/coloriPredefiniti.ts` e in `lvgl_render.rs`, confrontate dai test); la guardia verifica che la creazione (`oggettiNuovi.ts`) e i template non contengano `var(--`, che nessuna chiamata `colorInput` del pannello porti un ripiego proprio, che ogni `<input type="color">` di `EditorShell.tsx` riceva sei cifre hex via `estraiHex()`/`CampoColore`, e che ogni voce della fixture compaia nel modulo TS. Fino al 21-09-2026 un Testo nasceva bianco sul canvas e nero nel pannello |
| `check_tipi_scalari.sh` | i tipi scalari delle variabili (D5: bool, i8…i64, u8…u64, f32/f64, string(N), datetime, con `int`/`float` alias) tornano a vivere in elenchi separati. La fonte è `tests/fixtures/tipi-scalari.json`; la guardia verifica che ogni nome compaia in `sws-core/src/tipo.rs` e in `sws-editor/src/tag/tipiScalari.ts` nello stesso ordine, che nessuna `<select>` rielenchi i tipi a mano (passano da `<OpzioniTipo />`) e che `validate.rs` non abbia più la costante `TIPI_DATO` |
| `check_tag_refs.sh` | `CAMPI_TAG` (`validate.rs`) e `TAG_FIELDS` (`collectTagIds.ts`) sono due elenchi a mano degli stessi campi-tag scalari di un oggetto sinottico; il 21-09-2026 divergevano di quattro campi (`motion_tag`, `pipe_flow_tag`, `symbol_spin_tag`, `gauge_sp_tag`), validati lato server ma non sottoscritti lato client — l'oggetto riceveva lo snapshot iniziale del tag e poi si congelava, senza nessun errore. La guardia confronta i due elenchi e verifica che ogni collezione di `CAMPI_TAG_COLLEZIONE` (trend_tags, xy_series, table_rows, bar_series, pie_slices) sia citata anche in `collectTagIds.ts` |
| `check_segreti.sh` | un segreto di progetto torna fuori dal recinto di `secrets.yaml`. Quattro classi, tutte viste davvero: (1) un **campo segreto nuovo dimenticato** — ogni campo di `project.rs` il cui nome somiglia a `pass|token|secret|key|pwd|connection_string` dev'essere in `CAMPI_COPERTI` di `segreti.rs` o in un'eccezione motivata (`*_env` è il nome di una variabile d'ambiente, non il suo valore); (2) i punti che nominano `project.yaml` fuori dai test sono un **elenco chiuso con un tetto per file**, così chi ne aggiunge uno deve dire come ci passano i segreti; (3) nessuna macro di log interpola una variabile che si chiama token/password/secret, e chi compone l'URL di Telegram (`/bot{…}`) deve nominare `redigi` nello stesso file — fino al 2f bastava un DNS che non risolveva per stampare il bot token nei log, perché `reqwest::Error` si porta dietro l'URL; (4) nessun template porta credenziali, che si copierebbero in ogni progetto nuovo |
| `check_segreti_e2e.sh` | **(con stack)** i segreti provati invece che letti: due runtime veri, un token salvato dall'API, e poi dieci domande a cui il codice non può rispondere da solo — il token è in `secrets.yaml` e non in `project.yaml`, il file è 0600 di qua e di là, la GET lo maschera, l'export normale non lo porta (e **nessun file** dello zip lo contiene, non solo `secrets.yaml`), `?segreti=1` sì, il deploy lo consegna, un deploy senza segreti non svuota il dispositivo, un progetto vecchio si migra col backup prima e non rimigra alla seconda apertura, i log non lo nominano. Provata rossa il 23-09-2026 con due falsificazioni sul codice vero; la prima ha mostrato che i permessi sul dispositivo li scrive `upload_project_zip` e non `scrivi_atomico_0600`, due strade che possono divergere — per questo si controllano entrambe |
| `check_git_progetto.sh` | **(con stack)** la prova di un commit vecchio blocca **ogni** salvataggio: un runtime vero (porta 8674, modalità IDE) su un repository di due commit — in prova i PUT di allarmi, tag e sinottici, il commit e il deploy rispondono 409, validazione e «applica ricetta» no; il fork (anche durante la prova) ha la storia fino al commit e nessun `origin`; «Riparti da qui» aggiunge un commit senza riscrivere la storia; dopo si salva di nuovo. Controlla anche che `blocca_in_prova` sia montato una volta sola sul router: è un filtro unico perché i file del progetto si scrivono da una dozzina di handler. Provata rossa il 26-09-2026 con due falsificazioni (sinottici tolti dalle rotte bloccate; filtro smontato) |
| `check_manuale_sito.sh` | **(con podman)** il sito del manuale (`sws.soligo.net/manuale/`) si genera da `docs/manual/` senza link rotti: `scripts/manuale/genera_sito.sh` con mkdocs-material 9.5.39 in podman e `--strict`. I link verso i capitoli non pubblicati (03, 13, 14, elenco in `scripts/manuale/capitoli_pubblici.txt`) e verso il repo li riscrive prima `prepara.py`. Piano manuale pubblico, M1 (12-11-2026). Dal 18-12-2026 `genera_sito.sh` controlla anche il sito costruito con `scripts/manuale/controlla_sito.py` (nessun host esterno, piè di pagina, hash della CSP): vedi `scripts/manuale/README.md` |
| `check_luce_lvgl.sh` | **(con stack)** luminosità e opacità legata a un tag sul motore LVGL vero: fotografia (`--istantanea`) di quattro rettangoli grigi — luminosità −50 e +50 statiche, opacità legata a un tag a 0,25, luminosità legata a un tag a −100 — e controllo del colore del pixel al centro. Fino al 26-09-2026 su LVGL i binding valevano solo alla creazione e solo per la geometria. Provata rossa lo stesso giorno ignorando il legame (i due oggetti legati restano grigi pieni) |
| `check_fade_raster.sh` | **(con stack)** il lampeggio **sfumato** sugli oggetti disegnati come immagine (polilinee, poligoni, simboli, path): cinque istantanee lungo un periodo di respiro e confronto dell'escursione del colore — una polilinea col fade, un rect col fade e un rect senza effetti. Il respiro segue l'orologio comune, quindi la fase di uno scatto non si sceglie: si misura che l'oggetto **si muova**, non dove si trovi. Nato il 29-09-2026, quando sul WP630 una polilinea col fade è risultata accesa fissa: LVGL ha due strade per i colori (`color_filter_cb` per ciò che disegna lui, `img_recolor` per i pixel di un'immagine) e il viewer percorreva solo la prima. Il blink **a scatti** funzionava, perché passa dall'opacità — ed è per questo che il difetto è rimasto invisibile a lungo. Provata rossa lo stesso giorno togliendo il recolor: la polilinea torna piatta, il rect continua a respirare |
| `check_pezzi_lvgl.sh` | **(con stack)** i pezzi animati di un simbolo del progetto sul viewer LVGL (piano `docs/archive/2026-11-19-animazioni-dei-simboli.md`): tre copie di `tests/fixtures/simboli-prj/animated-pieces.json` con valori fissi e cinque istantanee in un secondo. Il segnale prende il colore della sua voce, lampeggia e si nasconde; il movimento sale; il livello cresce da sinistra al 30 e al 70 %; la vibrazione sposta il motore e il respiro cambia l'intensità, solo dove l'ingresso è vero. Nata il 19-11-2026 con la sessione 2c |
| `check_forme_lvgl.sh` | **(con stack)** polilinea e poligono sul motore LVGL vero: esagono, stella, polilinea chiusa concava a freccia e zigzag aperto, fotografati con un tempo limite di 30 s — `lv_canvas_draw_polygon` su un concavo non ritorna mai, ed è il motivo per cui le due forme si disegnano come SVG rasterizzato. Controlla il pieno al centro e il fondo negli incavi (fra le punte della stella, nella tacca della freccia, dentro lo zigzag aperto). Dal 26-09-2026 (Fase D) fotografa anche un rettangolo ruotato di 90°: la rotazione statica, che prima su LVGL non c'era. Provata rossa lo stesso giorno togliendo la stella dai vertici, e poi togliendo la rotazione |
| `check_tubo_segue_lvgl.sh` | **(con stack)** un tubo agganciato a un oggetto che una variabile sposta lo segue **a pagina già aperta**, sul motore LVGL vero. Due disegni, perché dentro `render_pipe` sono due strade diverse: `flat` è una `lv_line` che si ridisegna coi punti, `metallo` è un canvas rasterizzato con resvg il cui pixmap ha la misura della creazione e va riallocato quando un capo esce dal riquadro. Il valore cambia a metà fotografia con `--cambia-tag`, perché il tempo di `--istantanea` è simulato e un `curl` da fuori arriverebbe sempre tardi. Provata rossa il 22-10-2026 disattivando il ricalcolo: la premessa (il blocco si sposta) resta verde e solo i tubi restano indietro |
| `check_accesso_lvgl.sh` | **(con stack)** l'accesso dal pannello: la tastiera a schermo si vede, scrive, e se ne va. Nasce dal 23-10-2026, quando sul WP630 premere «Aggiorna ora» senza essere amministratore lasciava il pannello **inservibile** — tre difetti sommati, e nessuno visibile leggendo il codice: il velo dell'avviso all'86 % riduceva i tasti a uno stacco di 17 su 765, la radice dell'avviso nasceva cliccabile e si mangiava i tocchi diretti ai tasti, e chiudendo l'accesso la tastiera non veniva distrutta ma solo dimenticata. Il pulsante non è cablato: si cerca per colore, così se la fila cambia la guardia lo dice invece di toccare il vuoto. Provata rossa rimettendo il velo |
| `check_mcp.sh` | **(con stack)** `sws-runtime --mcp`: il progetto come server MCP in sola lettura su stdio. Una sessione vera — `initialize`, `tools/list`, due `tools/call`, un metodo non implementato — contro un progetto copiato da `demo-items-web`. La prova che conta è la prima: **su stdout c'è solo il protocollo**. Su stdio il protocollo *è* stdout, e qualunque altra cosa stampata lì stacca il client senza lasciare traccia nei log, perché è il client a chiudere. Il 22-10-2026, al primo avvio vero, il banner del primo accesso ci ha messo sei righe davanti alla prima risposta |
| `check_etichette_container.sh` | **(statica)** le etichette di contenuto dell'immagine non entrano nei container. Podman scrive **tutte** le etichette di un container dentro **ogni** evento che manda al journal, e il controllo di salute ne produce due ogni 30 secondi contro i 5 872 byte di etichette dell'immagine — dove viaggiano le Novità di ogni versione. Misurato su una finestra vera: 71 % di journal in meno azzerandole. La guardia tiene allineati i **quattro** posti che devono dire la stessa cosa (i due quadlet del pannello, quello del gateway sul VPS, e l'elenco in Rust da cui nascono i container di progetto), verifica che `net.soligo.sws.progetto` **non** sia fra quelle azzerate — è l'unica che si legge davvero da un container — e che il runtime tenga il suo controllo di salute mentre il viewer non ce l'abbia. Provata rossa il 22-10-2026 togliendo una riga da un quadlet |
| `check_unita_scelte.sh` | **(statica)** installer e runtime nominano le stesse unità. Dal 23-10-2026 la versione dei quadlet installati è il minimo fra le unità **che contano**, e a dire quali contano è `unita-scelte.json`, scritto dall'installer: serviva perché un'unità **opzionale** (OpenPLC) altrimenti varrebbe 0 per sempre, e il pannello chiederebbe un aggiornamento dei quadlet a ogni giro. I due lati devono nominare le stesse unità e nessuno li tiene insieme: un'unità che il runtime conta ma l'installer non scrive mai non la controlla più nessuno, e un nome di file cambiato fa tornare al conto vecchio **in silenzio**. Provata rossa aggiungendo una terza unità al solo lato Rust |
| `check_ide_quieto.sh` | **(con stack)** lo storico ha una strada sola e l'IDE non scrive né manda niente: lo stesso progetto in modalità dispositivo (su disco solo il tag `history: true`, filtrato dalla banda morta; lo scatto d'allarme nello storico; notifiche avviate) e in modalità IDE (zero campioni, zero eventi, notifiche non avviate, nessun Telegram). Nata il 26-09-2026 dallo storico di CasaDomotica, 93 % ripetizioni scritte da un secondo registratore, e da un Telegram vero partito aprendo il progetto nell'editor. Provata rossa due volte: rimettendo la scrittura del buffer su disco, e togliendo la guardia IDE delle notifiche |
| `check_allarmi_ricarica.sh` | **(con stack)** un allarme attivo e riconosciuto resta così quando il progetto si ricarica: salvando la scheda Allarmi e chiudendo/riaprendo il progetto (quello che fa un deploy) né riscatta — quindi niente Telegram — né lascia nello storico una riga interrotta; un allarme con la definizione cambiata invece riparte. Nata il 27-09-2026 da un Telegram per allarme a ogni «Invia ora». Provata rossa rimettendo l'azzeramento degli allarmi alla chiusura del progetto |
| `check_i18n_ui.sh` | l'interfaccia dell'IDE torna a parlare italiano cablato invece che dal catalogo. `it.json`/`en.json` erano in parità perfetta e protetta da un test, e nonostante questo il 18-09-2026 c'erano **~640 stringhe italiane fuori da `t()`** (394 in `ConfigView.tsx`) e 35 `confirm/alert/prompt` con testo letterale: la parità era guardata, la copertura no. Euristica dichiarata (accenti, parole forti, due deboli distinte), esclusioni motivate una per una — fra cui il **contenuto predefinito degli oggetti** letto da `TEXT_FIELDS` di `projectI18n.ts`, che è asse (b) e non va in `t()` — tetti per file che possono solo scendere, `--elenca <file>` per pagare il debito, `--autotest` che inchioda l'euristica |
| `check_release_coerente.sh` | una release resta a metà: la versione dichiarata nei quattro file non coincide, il `CHANGELOG.md` non racconta la versione che il codice dice di essere, una sezione rilasciata non ha un tag, o **un tag di versione esiste solo in questo checkout**. Nasce dalla notte fra il 16 e il 17-09-2026: due macchine sullo stesso progetto, `chore(release): 2.8.0` pushato dall'una e il tag `2.8.0` rimasto nell'altra, con la sessione di casa che chiudeva dicendo «niente da pushare» — vero nel suo checkout, falso nel repo. Scrivendola è saltato fuori che anche la `2.7.3`, rilasciata il 12-09, non è mai stata taggata: è nel debito dichiarato dentro la guardia, in attesa di una decisione |
| `check_primo_utente.sh` | definire il primo utente chiude fuori chi lo sta definendo: sull'IDE scrivere `users.yaml` accende l'autenticazione nello stesso runtime che serve l'editor, e con un solo Operator il progetto diventa irraggiungibile (guasto vero del 14-09-2026). Prova la catena su due runtime veri — un IDE, che deve restare aperto, e un dispositivo, dove il primo account dev'essere un Admin. Li avvia da sé |
| `check_via_di_fuga.sh` | qualcuno ruba lo schermo al launcher Pixsys in modalità configurazione: la commutazione nel runtime (`display_target.rs`, dal 29-09-2026; prima `sws-display-apply.sh`) tocca lo schermo prima di guardare la modalità, perde il ciclo d'attesa, commuta «nel dubbio», comanda `chromium@wp-control`, abilita `weston`, sposta il backend fuori da `default.target`, perde lo stop del browser o il riavvio del viewer, imposta l'URL dopo lo start o perde il ripiego su LVGL — i vincoli 1-7 del piano del 2026-09-03. Provata rossa mettendo un `SetEnabled` prima del controllo di modalità |
| `check_manuale_widget.sh` | il capitolo dei widget del manuale smette di nominare un tipo che la palette offre — si presenta come «elenco completo», e quando ha trovato la lacuna ne mancavano undici su trentacinque |
| `check_manuale_privacy.sh` | il manuale pubblico (`sws.soligo.net/manuale/`) torna a caricare qualcosa da un altro host: Google Fonts (manca `font: false`), Mermaid da unpkg (manca il tema `scripts/manuale/tema/`), una risorsa esterna in un capitolo; oppure perde il piè di pagina con `/privacy` e `/condizioni`, o la CSP di `deploy/vps/manuale/nginx.conf` ammette `'unsafe-inline'` o un altro host in `script-src`. Senza podman: i test di `scripts/manuale/controlla_sito.py`, l'uscita di `prepara.py`, la CSP, la versione fissa di Mermaid; il sito costruito solo se è più recente di `scripts/manuale/`. Fase S1 (18-12-2026), dopo il controllo legale del 17-12-2026: ogni visitatore mandava il suo IP a Google e a unpkg |
| `check_tipo_scrittura.sh` | una scrittura col tipo sbagliato torna a passare: fino a Q27 una stringa su un tag `bool` prendeva 204 e arrivava al plugin, cioè al PLC. Prova end-to-end i rifiuti (400 col motivo) e che la coercizione senza perdita scriva **il tipo dichiarato** — il GET deve restituire `true`, non la stringa `"true"` |
| `check_ricette.sh` | un Operator torna a scrivere tag protetti Admin via ricetta, l'all-or-nothing si rompe (ricetta applicata a metà), o l'apply smette di firmare l'audit. Si porta il suo progetto con ricette e `write_min_role`, perché nessun template li ha e nessun'altra guardia vedrebbe la regressione |
| `check_mqtt_topic_vuoto.sh` | una riga MQTT senza topic torna a raggiungere il disco o il broker. Nasce da Sandokan (2026-09-07): una riga vuota lasciata dallo sfoglia-broker faceva mandare una sottoscrizione con filtro a lunghezza zero, mosquitto chiudeva la connessione 2 ms dopo e morivano **tutti** e 28 i topic della sorgente — in loop ogni 5 s, con «Broken pipe» come unico indizio. Prova la potatura al salvataggio (quindi prima del deploy) e i rilievi del validatore |
| `check_chiave_host.sh` | il deploy torna a fermarsi senza spiegazioni quando un dispositivo cambia identità (factory reset), o l'endpoint che dimentica la vecchia chiave accetta un host che non dovrebbe — finisce in `ssh-keygen -R`, e un nome che comincia per `-` diventerebbe un'opzione. Gira con una `HOME` finta: non tocca il `known_hosts` di chi la lancia |
| `check_connessione_remota.sh` | connettersi a un dispositivo **senza utenti** torna a chiudere fuori chi lavora. Il 401 del pannello risaliva fino al client, che lo legge come «la TUA sessione è scaduta»: comparivano insieme «unauthorized» e il modale di riautenticazione, su una sessione viva e per un utente la cui password non poteva funzionare. Gira con due runtime veri, uno con utenti e uno senza |
| `check_versione_progetto.sh` | client e server non sono d'accordo su chi riscrive `project.yaml`: una sezione senza `If-Match` (due schede si cancellano a vicenda), o una rotta che riscrive senza che il client incassi la versione nuova — e allora il salvataggio dopo prende un 409 «qualcun altro ha modificato il progetto» dove il qualcun altro è lui stesso |

`check_static.sh` **fallisce anche** se in `scripts/` compare un `check_*.sh` che
non è in nessuno dei suoi due elenchi: una guardia nuova non può restare fuori in
silenzio, chi la scrive deve dire se serve o no uno stack. (Ha funzionato: il
2026-08-31, aggiungendo `check_synoptic_schema.sh`, la prima cosa che è successa
è stato `check_static.sh` che si rifiutava di partire.)

### `gen_synoptic_schema.py` — il vocabolario dell'assistente

Genera `sws-web/src/synoptic_schema.rs` da quattro fonti: i 238 campi di
`sws-web/src/synoptic.rs` con la loro documentazione, i tipi di oggetto dalla
union TypeScript, il modello delle sorgenti in `sws-core/src/project.rs`, e —
per ogni tipo — i campi visti nei template più un esempio YAML reale.

L'ultimo pezzo merita una parola: «quali campi valgono per un `button`» non è
scritto da nessuna parte (il modello dati è piatto), ma «quali campi ha un button
nei progetti che funzionano» si misura, e si mantiene da sé.

    ./scripts/gen_synoptic_schema.py            riscrive il file
    ./scripts/gen_synoptic_schema.py --stdout   lo stampa (lo usa la guardia)

### `licenze_terze_parti.py` — il fascicolo degli avvisi

Genera `sws-editor/public/THIRD-PARTY-NOTICES.txt`: le licenze di tutto quello che SWS spedisce da altri autori. Le
fonti sono quattro:

- i crate Rust di `cargo tree -e normal --workspace` sui 3 target spediti (x86_64, aarch64, armv7), con i sorgenti
  letti da `cargo metadata --offline --locked`;
- i pacchetti npm di `pnpm licenses list --prod --json`, più gli aiuti di Vite che entrano nel bundle;
- le icone di `third-party/*.md` e i font di `third-party/fonts.md`;
- il firmware Realtek del pacchetto Tiny TY.

I crate di SWS restano fuori. I crate di `[patch.crates-io]` (lvgl, lvgl-sys, s7) puntano al repository di SWS e a
`patches/`. Il file sta in `public/`: Vite lo copia in `dist/`, e ogni installazione lo serve a
`/THIRD-PARTY-NOTICES.txt`, senza login. Il file comincia con un BOM UTF-8: così il browser legge bene gli accenti.

Il file viaggia anche accanto a `LICENSE` (17-12-2026): in `/usr/share/sws/licenza/` dell'immagine
(`build_container.sh`, `build_container_x86_64.sh`), nella radice del pacchetto Tiny TY (`pacchetto_tiny_ty.sh`) e
nella radice dei pacchetti di `build_deploy.sh`. `build_dev.sh` e `build_rc.sh` lanciano `check_licenze.sh` prima delle
gambe: se la guardia è rossa, la build si ferma (log in `tmp/build-<versione>-licenze.log`). Lo leggi dal menu
dell'account («Licenze di terze parti») e dalla home page.

Il file non ha data né versione: con gli stessi `Cargo.lock` e `pnpm-lock.yaml` i byte sono uguali su ogni macchina.
**Rigeneralo dopo ogni `cargo update`, `pnpm update` o modifica in `third-party/`.** Se manca il sorgente di un crate,
lo script si ferma: lancia prima `cargo fetch --locked` in `sws-runtime/` (scarica i crate di tutti i target).

Lo stesso script è la guardia delle licenze (`check_licenze.sh`, in `check_static.sh`). `--controlla` esce con 1 se
una licenza non è ammessa o se il file è vecchio. Gli elenchi delle licenze ammesse sono nello script; le regole sono in
`third-party/README.md`.

    python3 -I scripts/licenze_terze_parti.py --scrivi      riscrive il file
    python3 -I scripts/licenze_terze_parti.py --controlla   esce con 1: licenza non ammessa o file vecchio
    python3 -I scripts/licenze_terze_parti.py --stdout      lo stampa
    python3 -I scripts/licenze_terze_parti.py --valuta 'MIT OR GPL-3.0-only' [--tipo asset]
                                                            prova una licenza, senza leggere i lock
    python3 -I tests/python/test_licenze_terze_parti.py     i test dello script

## `start_editor.sh` — l'IDE come lo vedrebbe un cliente

Avvia il binario Rust con **solo** la porta IDE (nessun viewer).
Permette di creare e modificare progetti localmente, anche senza un runtime attivo.

- `8090` — HTTP (no TLS): pagina di aiuto per accettare il certificato self-signed
- `8460` — IDE/admin locale

```sh
./scripts/start_editor.sh                 # IDE su 8460, progetti in ~/sws_projects
./scripts/start_editor.sh --instance 2    # IDE su 8462, configurazione in .run-editor-2/
./scripts/start_editor.sh --brand pixsys  # con il branding Pixsys invece di SWS
```

`--brand` (o `SWS_BRAND`, che `--brand` sopravanza) sceglie il branding senza toccare un file
versionato: scrive `dist/branding/active.json`, mentre `public/branding/active.json` resta `sws`
per tutti. Serve perché il brand va **provato mentre si lavora** — il maintainer tiene l'IDE in
modalità Pixsys sulle macchine d'ufficio e in SWS standard a casa (02-10-2026) — e prima l'unica
strada era modificare il file del repo, che poi viaggia con git e cambia il brand anche all'altra
macchina. Un brand inesistente ferma l'avvio ed elenca quelli che ci sono, invece di partire in
silenzio con quello sbagliato.

**Questa è la corsa di produzione**, e dal 18-09-2026 lo è davvero: i progetti finiscono dove li
mette il runtime — `~/sws_projects`, fuori dal repo — oppure dove dice `SWS_PROJECTS_ROOT`. Lo
script passa `--projects-root` **solo** se la variabile c'è, così la radice ha un posto solo da
cui venire.

Prima imponeva `.run-editor/projects`, dentro il checkout, e il default del runtime non entrava
mai in gioco: il maintainer se n'è accorto vedendosi proporre `/home/ut1/sws/.run-editor/projects`
alla creazione di un progetto, ricordando di aver deciso il contrario — e aveva ragione, la
decisione c'era (Q46, 09-09) ma nessuno su questa macchina la vedeva mai. Il banner d'avvio ora
stampa la radice **e da dove viene**, perché un percorso implicito era metà del problema.

## `start_editor_develop.sh` — lo stesso IDE, con i progetti nel checkout

Per sviluppare: imposta `SWS_PROJECTS_ROOT` a `.run-editor/projects` e passa la mano a
`start_editor.sh`, al quale **inoltra tutti gli argomenti** — `--instance`, `--no-spa`, `--brand`. I progetti di prova stanno accanto al codice e se ne vanno con la cartella
`.run-*`.

```sh
./scripts/start_editor_develop.sh                    # come sopra, progetti nel repo
./scripts/start_editor_develop.sh --instance 2       # gli stessi argomenti dell'altro
```

Non duplica niente: una variabile e un `exec`. Due copie che differiscono per una riga divergono
in un mese. Se `SWS_PROJECTS_ROOT` è già impostata vince quella — lo script completa una scelta
mancante, non ne scavalca una esplicita.

Per connettere un runtime remoto: apri l'IDE → **Configurazione → Istanza → Device → Connessione →
"Connetti"** → inserisci URL, utente e password del runtime (es. `https://192.168.1.50:7444`).
La connessione abilita sia il **deploy del progetto** sia la **visualizzazione live di tag e allarmi**
in real-time tramite relay WebSocket (il token remoto rimane nel processo locale, mai nel browser).

### Primo accesso (accettazione certificato)

Apri `http://localhost:8090/` nel browser. La pagina guida all'accettazione
del certificato self-signed senza uscire dall'applicazione.

### La SPA la costruiscono gli script

Non serve ricordarsene: `start_runtime.sh` e `start_editor.sh` chiamano
`scripts/build_spa_if_needed.sh` prima di avviare il binario, e ricostruiscono
`sws-editor/dist/` **solo se serve**. Con `--no-spa` non la toccano, per quando
si lavora solo sul Rust e i dieci secondi di vite danno fastidio.

Quando «serve»: manca uno degli entry point in `dist/`, oppure è più recente
della dist qualcosa fra `src/`, gli `index*.html`, `vite.config.ts`,
`tsconfig*.json`, `package.json`, `pnpm-lock.yaml` e `public/` (escluso
`public/branding`, che gli script sincronizzano senza ricostruire). Gli entry
point si scoprono con un glob invece di essere elencati, così aggiungerne uno
non richiede di ricordarsi di quello script.

Prima esisteva `ensure_frontend_built`, duplicata nei due script start_*, con
due buchi che si vedevano: guardava **solo** `src/`, quindi un `index*.html`
nuovo o un `vite.config.ts` toccato non facevano scattare niente e un entry
point poteva mancare dalla dist senza che nessuno lo dicesse; e se `pnpm build`
falliva lo script tirava avanti e stampava «Costruisci con: cd sws-editor &&
pnpm build», cioè suggeriva il rimedio appena fallito. Ora il fallimento si
dichiara e il motivo della ricostruzione si stampa.

```sh
./scripts/build_spa_if_needed.sh           # anche a mano
./scripts/build_spa_if_needed.sh --check   # dice solo se servirebbe (esce 1 se sì)
./scripts/build_spa_if_needed.sh --force
```

## `check_project_write_safety.sh` — un salvataggio non deve peggiorare il file su disco

Sei casi, e vuole uno stack (lo avvia da sé sulla 8581). Dal 2026-09-04 il caso **6** è la prova
di Q30 al livello HTTP: venti giri di due salvataggi paralleli — variabili e sorgenti — e alla fine
sul disco devono esserci i valori dell'**ultimo** giro in entrambe le sezioni.

Due cose imparate scrivendolo, che valgono per chiunque tocchi questa guardia:

- **Guarda il numero d'ordine, non «le sezioni non sono vuote».** La prima stesura controllava che
  `tags` e `sources` fossero popolate, e passava anche col lock disattivato: le sezioni restano
  piene per via dei giri precedenti. Col numero si vede che era sopravvissuto `conc.tag16` mentre
  le sorgenti erano al giro 20 — la corsa c'era, era l'asserzione a non vederla.
- **Il runtime di prova ora si controlla vivo.** Su pyenv partiva senza `LD_LIBRARY_PATH` e moriva
  su `libpython3.11.so.1.0`; la guardia proseguiva e ogni `curl` tornava `000`, quindi il caso 4
  diceva «creazione bloccata: il rifiuto è troppo largo» e il caso 5 dichiarava «salvataggio
  rifiutato (000)» come un **successo**. Cinque verdetti sul comportamento di un runtime mai
  partito. Ora la libreria la trova da sé, e se non risponde si ferma dicendo perché.

Provata nei due versi: 10/10 col lock, e disattivando il lock in `patch_project` il caso 6 diventa
rosso con «SALVATAGGIO PERSO».

## `check_istantanea.sh` — «gli occhi» funzionano?

Prova la catena intera dell'istantanea LVGL: copia del progetto, runtime usa e getta, viewer,
PPM, PNG — e verifica che dentro l'immagine ci sia davvero il rettangolo scritto nel progetto
(18784 pixel su 20000 teorici, il resto è antialiasing dei bordi).

Vuole uno stack solo nel senso che deve **compilare due binari**: `sws-lvgl-viewer` non lo
costruisce `cargo test`, ed è per questo che il test end-to-end è marcato `#[ignore]` e lo lancia
questa guardia. Un test che si salta da sé quando un prerequisito manca è verde e cieco, e in
questo progetto è già capitato.

Provata nei due versi: verde, e rossa alzando la soglia dei pixel a un valore impossibile — con il
motivo vero stampato («il rettangolo non c'è nell'immagine: solo N pixel del suo colore»).

## `riepilogo_immagini.sh` — quali immagini ci sono, quanto pesano, a cosa servono

Gira da sé in coda a `build_containers_all.sh`, e si può richiamare quando si vuole senza
ricostruire niente: legge e stampa.

```bash
./scripts/riepilogo_immagini.sh              # la versione dichiarata in Cargo.toml
./scripts/riepilogo_immagini.sh 2.4.0        # una versione precedente
./scripts/riepilogo_immagini.sh --pubblicate # le tag ghcr sono state pushate davvero
```

Serve perché l'uscita delle tre build è lunga centinaia di righe e finisce con l'ultima delle tre:
chi ha lanciato il comando legge «done. Image: sws-runtime:2.5.0-amd64» e non ha davanti le altre
due, né le dimensioni, né quale immagine copiare su quale pezzo di ferro. È anche il punto in cui
si nota una build **saltata** invece di scoprirlo installando.

**Legge `dist/` e non solo `podman images`**: gli archivi in `dist/` ci sono anche quando
l'immagine non è (più) nel deposito locale, e sono la cosa che si copia davvero su un dispositivo.
Il motivo originale era più stringente — la vecchia `arm64-generic` si costruiva con `sudo` e
finiva nel deposito di **root**, invisibile a un `podman images` da utente normale, quindi un
riepilogo ingenuo la dava per mancante appena costruita. Quell'immagine è stata rimossa il
14-09-2026 (fase due di Q53), ma leggere `dist/` resta la cosa giusta.

Non chiede mai `sudo`: un riepilogo che chiede una password non è un riepilogo. Se `sudo -n` passa
senza chiedere niente ne approfitta, altrimenti dice *dove* sta l'immagine.

Distingue **etichettata** da **pubblicata**: la presenza di una tag `ghcr.io/...` in locale prova
che `podman tag` è stato fatto, non che il push sia arrivato, e verificare il remoto vorrebbe rete e
login. Con `--pubblicate` (che `build_containers_all.sh` passa quando è stato lanciato con
`--push`) lo dice; senza, dice «etichettata, non necessariamente pushata».

## `pacchetto_tiny_ty.sh` — SWS per i Tiny TY, senza container

```bash
./scripts/pacchetto_tiny_ty.sh             # build armv7 (build_armv7.sh) + SPA + pacchetto
./scripts/pacchetto_tiny_ty.sh --no-rust   # riusa dist/armv7/
./scripts/pacchetto_tiny_ty.sh --no-spa    # riusa sws-editor/dist/
```

Esce in `dist/sws-<versione>-tiny-ty-armv7.tar.gz`: binari armv7, pagine web, template, catalogo, i font
che apt non porta, la ruota di RestrictedPython per Python 3.10 e l'installatore di `deploy/tiny-ty/`. Nella radice ci
sono `LICENSE`, `LICENSING.md` e `THIRD-PARTY-NOTICES.txt`, le licenze dei componenti di terze parti.
Sul dispositivo, scompattato: `sudo ./install.sh` (o `--uninstall`, che lascia dati e configurazione).

L'installatore controlla con `ldd` le librerie che mancano **prima** di copiare, crea l'utente
`sws`, installa le due unit di sistema (`sws-runtime`, `sws-lvgl-viewer`) e la regola udev per luce
e cicalino. Non tocca `tyx_panelcontrol`: se è acceso lo dice, perché come spegnerlo senza perdere
i servizi del PLC è una domanda per Pixsys. Scheda DRM, touch e indirizzo del runtime il viewer li
cerca da sé; si fissano in `/etc/sws/viewer.env`. Piano: `docs/archive/2026-10-30-sws-lvgl-sul-tiny-ty.md`.

## `clean_disk_space.sh` — libera spazio quando il disco è pieno

`target/debug` (workspace + `sws-kiosk`/`sws-lvgl-viewer`, esclusi dal workspace e mai toccati da
un `cargo clean` sul principale) è il maggior consumatore di spazio del repo e cresce senza
limite — cargo non lo pulisce mai da solo. Nato da un crash reale del linker ("Bus error") con
disco al 100%. Report + conferma, poi cancella solo cose rigenerabili (`target/debug` dei tre
alberi, `node_modules`, immagini podman dangling); `target/release`/`.bak/`/`.run*` restano
intoccati, solo riportati in dimensione. Dettagli: `docs/HOWTO.md` cap. 2.

```sh
./scripts/clean_disk_space.sh          # interattivo
./scripts/clean_disk_space.sh -y       # senza conferma
```

## `demo-sine.py` — driving a Trend with a sine wave

Quick way to put movement on a `trend` object during the demo. Logs in,
then writes `offset + amplitude * sin(2π · t / period)` to a tag every
`--interval` seconds via `PUT /api/tags/:id`. No deps beyond Python's
stdlib.

The dev seed already creates a `sine` tag, so the default invocation
just works:

```sh
./scripts/demo-sine.py
```

To visualize it: in the editor (Editor mode) drop a **Trend** object,
set its **Tag** to `sine`, set the **Finestra** to ~30 s, save the
synoptic, switch to **Runtime** mode. You should see the wave scroll.

Common tweaks:

```sh
./scripts/demo-sine.py --tag flow --period 20 --amplitude 25 --offset 50
./scripts/demo-sine.py --interval 0.05      # 20 Hz, smoother trace
./scripts/demo-sine.py --password mypw      # if you override admin password
```

Stop with Ctrl-C. The script auto-reauthenticates on a 401 (so it
survives a runtime restart) and exits cleanly on Ctrl-C.

## `demo-driver.py` — multi-tag, multi-waveform driver

Superset of `demo-sine.py`. Pass `--gen` once per generator (each is a
comma-separated `key=value` list with at least `tag=NAME`). All
generators share one asyncio loop so they tick together.

```sh
./scripts/demo-driver.py \
  --gen 'tag=sine,wave=sin,period=10,amp=50,offset=50' \
  --gen 'tag=cosine,wave=cos,period=8' \
  --gen 'tag=triangle,wave=tri,period=12,amp=30,offset=20' \
  --gen 'tag=ramp,wave=saw,period=20' \
  --gen 'tag=noise,wave=random,amp=10,offset=50'
```

Waveforms: `sin`, `cos`, `tri`, `saw`, `square` (with optional `duty`),
`random`, `step` (with `step_low`, `step_high`, `step_at`). Other keys:
`period`, `amplitude` / `amp`, `offset`, `interval`, `phase`.

Drop one **Trend** object in the editor, set its **Tag** to `sine`, then
add `cosine`, `triangle`, `ramp`, `noise` to **ALTRI TAG (OVERLAY)** —
five lines on the same axes.

## MQTT write path

A `TopicMapping` now also accepts an optional **Topic out (publish)** in
the ConfigView Protocolli tab. When set, a write to that tag (via
`PUT /api/tags/:id`, an object's `on_press` script, or a button) is
forwarded to the configured topic as a raw string payload
(`true` / `42.5` / etc.). Subscribe and publish topics can be the same
channel or different ones.
