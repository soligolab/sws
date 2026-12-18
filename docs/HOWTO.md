# SWS — Come si fa (ricette)

> Raccolta di capitoli brevi e indipendenti, uno per ogni "come faccio a fare X" posto al vivo dal
> maintainer. Non è un checklist da seguire in ordine (per quello vedi `docs/TESTING_GUIDE.md`) né
> una guida di riferimento su un solo argomento (per quello, i `docs/DEPLOY_*.md` dedicati) — è un
> indice di procedure puntuali, ognuna autosufficiente. Nuovi capitoli si aggiungono in fondo,
> numerati in ordine di comparsa.
>
> **Metà di questi capitoli esiste perché manca una funzione.** L'11-09-2026 sono stati riletti
> tutti insieme con una domanda sola — «perché devo farlo a mano?» — e dieci hanno prodotto una
> traccia di lavoro, registrata in `STATUS.md` come `T-58`…`T-67`. Dove c'è, il capitolo la nomina
> in coda: senza quel rimando si rilegge la ricetta e si riesegue il rituale senza sapere che è
> già registrato come lavoro da fare.
>
> Indirizzi/utenti dei device fisici citati nei capitoli **cambiano da sessione a sessione** —
> trattarli come l'ultimo valore noto, non come una costante, e verificare/chiedere prima di
> riusarli alla lettera in una sessione futura.

## Indice

1. [Testare `sws-lvgl-viewer` su un Pixsys reale, sostituendo Chromium](#1-testare-sws-lvgl-viewer-su-un-pixsys-reale-sostituendo-chromium)
2. [Liberare spazio su disco quando è pieno](#2-liberare-spazio-su-disco-quando-è-pieno)
3. [Il browser non vede il runtime dopo aver installato il certificato](#3-il-browser-non-vede-il-runtime-dopo-aver-installato-il-certificato)
4. [Un pulsante che apre un sito esterno (e Login/Logout dal sinottico)](#4-un-pulsante-che-apre-un-sito-esterno-e-loginlogout-dal-sinottico)
5. [Compilare tutto e pubblicare le immagini container](#5-compilare-tutto-e-pubblicare-le-immagini-container)
6. [Vedere cosa disegna il pannello senza avere il pannello](#6-vedere-cosa-disegna-il-pannello-senza-avere-il-pannello)
7. [Accendere l'assistente IA nell'editor](#7-accendere-lassistente-ia-nelleditor)
8. [Confrontare a numeri quello che disegna il browser con quello che disegna il pannello](#8-confrontare-a-numeri-quello-che-disegna-il-browser-con-quello-che-disegna-il-pannello)
9. [Il deploy dell'immagine fallisce dopo un factory reset del dispositivo](#9-il-deploy-dellimmagine-fallisce-dopo-un-factory-reset-del-dispositivo)
10. [Provare una modifica su un dispositivo senza pubblicare niente](#10-provare-una-modifica-su-un-dispositivo-senza-pubblicare-niente)
11. [Leggere la mail di GitHub che dice «CI failed»](#11-leggere-la-mail-di-github-che-dice-ci-failed)
12. [Installare il runtime su un dispositivo dall'editor](#12-installare-il-runtime-su-un-dispositivo-dalleditor)
13. [Dove sta la lista dei dispositivi registrati](#13-dove-sta-la-lista-dei-dispositivi-registrati)
14. [Convertire un progetto da LVGL a Web (o viceversa)](#14-convertire-un-progetto-da-lvgl-a-web-o-viceversa)
15. [Passare parametri a una funzione di progetto, e chiamarla da uno script globale](#15-passare-parametri-a-una-funzione-di-progetto-e-chiamarla-da-uno-script-globale)
16. [Generare un'onda (rampa/triangolo/quadra) su un tag, senza scrivere Python](#16-generare-unonda-rampatriangoloquadra-su-un-tag-senza-scrivere-python)
17. [Impostare l'immagine di boot del pannello](#17-impostare-limmagine-di-boot-del-pannello)
18. [Dove stanno le password](#18-dove-stanno-le-password)
19. [Dare un nome a un'immagine di prova: le versioni `-rc`](#19-dare-un-nome-a-unimmagine-di-prova-le-versioni--rc)
20. [Aggiornare la configurazione del servizio (i quadlet) di un pannello](#20-aggiornare-la-configurazione-del-servizio-i-quadlet-di-un-pannello)
21. [Dopo un aggiornamento: confermare, rimandare, tornare alla versione precedente](#21-dopo-un-aggiornamento-confermare-rimandare-tornare-alla-versione-precedente)
22. [Aggiungere o correggere un dispositivo nel catalogo](#22-aggiungere-o-correggere-un-dispositivo-nel-catalogo)
23. [Provare il gateway in locale, senza VPS](#23-provare-il-gateway-in-locale-senza-vps)
24. [Collegare un pannello al cloud col tunnel](#24-collegare-un-pannello-al-cloud-col-tunnel)
25. [Prima installazione su un pannello di un cliente, collegato al cloud](#25-prima-installazione-su-un-pannello-di-un-cliente-collegato-al-cloud)
26. [Far leggere il progetto a un assistente esterno (MCP)](#26-far-leggere-il-progetto-a-un-assistente-esterno-mcp)
27. [Comandare i servizi del pannello da SSH](#27-comandare-i-servizi-del-pannello-da-ssh)
28. [Far girare OpenPLC sul pannello](#28-far-girare-openplc-sul-pannello)
29. [Il certificato del dispositivo su un pannello Pixsys (HTTPS senza avvisi)](#29-il-certificato-del-dispositivo-su-un-pannello-pixsys-https-senza-avvisi)
30. [Lavorare dal cloud su un impianto](#30-lavorare-dal-cloud-su-un-impianto)
31. [Leggere un inverter fotovoltaico (chiavetta Solarman)](#31-leggere-un-inverter-fotovoltaico-chiavetta-solarman)
32. [Usare l'assistente IA con la propria chiave, senza metterla in ogni progetto](#32-usare-lassistente-ia-con-la-propria-chiave-senza-metterla-in-ogni-progetto)
33. [Usare un modello in casa (Ollama, vLLM, LM Studio, llama.cpp)](#33-usare-un-modello-in-casa-ollama-vllm-lm-studio-llamacpp)
34. [Il pannello non risponde dalla rete locale: il firewall](#34-il-pannello-non-risponde-dalla-rete-locale-il-firewall)
35. [Una copia del progetto e il pannello](#35-una-copia-del-progetto-e-il-pannello)
36. [Aggiornare il sistema operativo dei pannelli (l'immagine base)](#36-aggiornare-il-sistema-operativo-dei-pannelli-limmagine-base)
37. [Eliminare un'azienda o un utente dal cloud](#37-eliminare-unazienda-o-un-utente-dal-cloud)

---

## 1. Testare `sws-lvgl-viewer` su un Pixsys reale, sostituendo Chromium

> ⚠️ **Capitolo scaduto** (constatato l'11-09-2026, traccia **T-67**). Il `podman run` di quindici
> flag che segue è oggi la quadlet `deploy/container/sws-lvgl-viewer.container`, e lo
> spegni-browser/accendi-viewer lo fa il runtime, via D-Bus, guidato dal `target` del progetto (Q25;
> fino al 29-09-2026 era lo script `sws-display-apply.sh` sull'host).
> Resta valido solo per provare un **binario di sviluppo**, non un'immagine installata.

Contesto: `sws-lvgl-viewer` è un companion opzionale di `sws-runtime`, non un fork (vedi
`docs/OPEN_QUESTIONS.md` Q14, seguito 9, e `docs/DEPLOY_CONTAINER_AARCH64.md` §4 per i dettagli
tecnici dietro ogni passo qui sotto). Questo capitolo presume un device Pixsys dove Chromium
mostra oggi la SPA web, e sostituisce quel display layer con un container LVGL — senza toccare
`sws-runtime`, che resta acceso per tutto il test.

> **Aggiornato il 14-09-2026 (fase due di Q53).** L'immagine aarch64 è **una sola**, costruita da
> `./scripts/build_container.sh` con un cross-build in container: ottimizzata, in minuti, niente
> SDK Pixsys e niente QEMU. I due percorsi storici — `--sdk` e la build QEMU emulata — sono stati
> **rimossi**, e i comandi che li usavano ora si fermano con un messaggio che spiega cosa usare.
> `latest-arm64-generic` resta come **alias** della stessa immagine, per i dispositivi installati
> con quel riferimento. Il racconto di agosto è compresso qui sotto, perché due delle sue lezioni
> valgono ancora.

### Passo 0 — Costruire l'immagine

```bash
./scripts/build_container.sh --with-lvgl --push
```

Niente `sudo`: serviva al vecchio percorso QEMU, non a questo. Prerequisiti: `podman`, rete verso
`ubuntu:24.04`/`ports.ubuntu.com`/crates.io, `pnpm` per la SPA, e l'emulazione QEMU per arm64
registrata (`ls /proc/sys/fs/binfmt_misc/qemu-aarch64`) — che qui serve **solo** per il passo
`apt-get` dell'immagine finale, non per compilare. Con `--push`, un `podman login` già fatto.

La prima build costruisce anche l'immagine builder (qualche centinaio di MB da ports.ubuntu.com) e
compila da zero, ~8 minuti più 3 per il viewer; poi è incrementale. Senza rete verso il registry,
ometti `--push` e copia via `scp` l'archivio prodotto
(`dist/sws-runtime-<versione>-aarch64-image.tar.gz`).

**Due lezioni del primo giro, di agosto, che valgono ancora.**

1. **La libreria SDL2 *runtime* va nell'immagine finale**, non solo la `-dev` nel builder: il
   builder è un'immagine intermedia che non viene copiata. Senza, `sws-lvgl-viewer` parte e
   crasha subito («cannot open shared object file: libSDL2-2.0.so.0») — e solo **al primo avvio
   reale**, non alla build. Corretto da allora: i Containerfile installano `libsdl2-2.0-0` quando
   `--with-lvgl` è attivo. Se hai un'immagine costruita prima di quel fix, ricostruiscila.
2. **bindgen contro `libclang` non è stato un problema**, contrariamente al timore iniziale: il
   viewer compila in un ELF aarch64 valido come il runtime.

### Passo 1 — Connettersi al device

```bash
ssh user@tc620-a-p3-c6-07aff9.local
```

Utente verificato per **questo** device il 2026-08-09: `user` (non `pixsys`, che è la convenzione
per il deploy nativo ma non ha accesso qui) — vedi la nota in cima a questo file su indirizzi/utenti
che cambiano.

### Passo 2 — Fermare Chromium

Verificato il 2026-08-09: `user` **non ha affatto sudo** su questo device (non solo "serve la
password" — non è nei sudoer). Serve autenticarsi come `pixsys` (le credenziali vendor, lo stesso
utente sotto cui girano tutti i unit Pixsys nel resto di questo repo):

```bash
su - pixsys
sudo systemctl stop chromium@main-app.service
```

(`su -`, login shell — utile se l'unit fosse a livello utente di `pixsys`; verificato poi che non
lo è, è un system unit vero, `/usr/lib/systemd/system/chromium@.service`: solo `pixsys` ha i
permessi sudo per fermarlo, `user` no.)

Lo schermo del pannello si svuota — atteso, Weston perde il suo unico client. Verifica lo stato
con `systemctl status chromium@main-app.service` (si può tornare a `user` prima di controllare,
non serve restare `pixsys`).

**In arrivo**: PixsysOS 2.1 permetterà di disattivare il browser direttamente da configurazione,
eliminando questo giro SSH — segnalato dal maintainer (2026-08-09), non ancora verificabile da
qui.

### Passo 3 — Scaricare l'immagine sul device (se pubblicata col Passo 0 via `--push`)

```bash
podman pull ghcr.io/soligolab/sws-runtime:latest-arm64
```

(`latest-arm64-generic` tira giù esattamente la stessa immagine: dal 2026-09-10 è un alias, non
più un'immagine diversa. `install-container.sh --pull` senza argomento sceglie `latest-arm64`, e
ora è sempre quella giusta — prima non lo era, ed è costato un incidente il 2026-07-31.)

### Passo 4 — Trovare il socket Wayland reale

Non dare per scontato `wayland-0`: sul TC620 di prova era `wayland-1`.

```bash
ls /run/user/1000/wayland-*
```

Usa il nome che trovi (non quello di questo esempio) nel comando del passo successivo.

### Passo 5 — Avviare il container LVGL

`sws-lvgl-viewer` è solo un **client** verso `sws-runtime` (che gira già, non lo tocca) — esattamente
come lo sarebbe un browser puntato lì. Non serve ricaricare nulla: qualunque progetto sia già
aperto su `sws-runtime` in questo momento resta quello, il container legge lo stato corrente al
volo. Se non sai il nome esatto (case-sensitive) della pagina da mostrare — cambia ad ogni
progetto diverso che carichi durante i test — chiedilo direttamente a `sws-runtime`:

```bash
curl -s http://127.0.0.1:7443/api/synoptics
```

Nota il protocollo: **`http`, non `https`** — questo `sws-runtime` non ha ancora un `tls.crt`
configurato (il runtime parte in HTTP finché non esiste, `sws-runtime/src/main.rs`). Se un
`curl -k https://...` desse un errore TLS tipo "record overflow"/"packet length too long", è
proprio questo il sintomo: il server parla HTTP semplice — riprova con `http://`.

**Tutto su una riga sola** — su questo device, incollare la versione multi-riga con `\` a fine
riga su SSH ha rotto la continuazione due volte di fila (`-sh: ghcr.io/...: No such file or
directory`: il nome immagine viene interpretato come comando a sé, non come continuazione della
riga precedente). Non è un problema del comando, è la combo terminale/shell su questo device —
ma la forma su una riga lo evita del tutto, quindi è quella da usare qui:

```bash
podman run -d --name sws-lvgl-viewer --network host --userns=keep-id --ipc=host -v /tmp/.X11-unix:/tmp/.X11-unix -v /run/user/1000:/run/user/1000 -e XDG_RUNTIME_DIR=/run/user/1000 -e DISPLAY=:0 -e SDL_VIDEODRIVER=x11 --entrypoint sws-lvgl-viewer ghcr.io/soligolab/sws-runtime:latest-arm64 --base-url http://127.0.0.1:7443 --page "LVGL Demo"
```

**Questo comando è cambiato il 2026-08-24**: prima diceva `SDL_VIDEODRIVER=wayland` e non aveva
`--ipc=host`, e in quella forma **non funziona**. Le due correzioni, entrambe misurate su
wp630-a-p3-07a077.local:

- **`SDL_VIDEODRIVER=x11` (XWayland) invece di `wayland`.** Il backend Wayland nativo di SDL2 fa
  **SIGSEGV entro tre secondi** dall'apertura della finestra, riproducibile. Non è il motore LVGL:
  lo stesso binario con `SDL_VIDEODRIVER=dummy` gira a ~30 fps. È la stessa famiglia di problemi
  già vista sul TC620, dove SDL2 su Wayland dava schermo nero. Serve quindi anche
  `-v /tmp/.X11-unix:/tmp/.X11-unix` e `DISPLAY=:0`.
- **`--ipc=host`.** Senza, il primo frame muore con
  `X Error: BadValue ... 130 (MIT-SHM), 3 (X_ShmPutImage)`. MIT-SHM richiede che client e server X
  vedano gli stessi segmenti di memoria condivisa, ma podman isola il namespace IPC: XWayland gira
  sull'host, il viewer nel container. È un requisito noto delle app X11 in container, e non
  c'entra con la dimensione della finestra nonostante il messaggio sembri dirlo.

Le altre due flag erano già lì e restano necessarie:
- `--userns=keep-id`: senza, il socket dell'host risulta "Permission denied" dentro il
  container (rootless podman rimappa gli UID per default).
- `--network host`: senza, il container ha il proprio namespace di rete isolato — `127.0.0.1`
  dentro punta al container stesso, non all'host dove ascolta `sws-runtime`. Sintomo tipico:
  `curl` sull'host funziona, lo stesso URL dentro il container dà "Connection refused" nei log.

Sostituisci il nome pagina con quello trovato ai passi precedenti, se diverso dall'esempio.
`latest-arm64` e `latest-arm64-generic` sono la **stessa** immagine (la seconda è un alias), e
contiene il viewer LVGL per default dal 2026-08-24.

### Passo 6 — Controllare cosa succede

```bash
podman logs -f sws-lvgl-viewer
```

Una finestra/superficie Wayland dovrebbe comparire sullo schermo del pannello. Se non succede
nulla di visibile, i log sono il primo posto dove guardare (errori di connessione al backend,
pagina non trovata, crash all'avvio).

### Tornare a Chromium

```bash
podman rm -f sws-lvgl-viewer
sudo systemctl start chromium@main-app.service
```

`sws-runtime` non va mai toccato in questa procedura — resta lo stesso container acceso prima,
durante e dopo.

---

## 2. Liberare spazio su disco quando è pieno

Nato da un crash reale del linker ("Bus error" durante `cargo build`) con disco root al 100%: il
maggior consumatore è quasi sempre `target/debug` — sia quello del workspace principale sia i due
esclusi dal workspace (`sws-kiosk`, `sws-lvgl-viewer`, che un `cargo clean` sul workspace non
tocca). Cargo non fa mai pulizia automatica di questi alberi: crescono indefinitamente finché non
li si svuota a mano.

Prima dell'accetta, il giro leggero (03-10-2026): toglie solo la cache incrementale non toccata da due
giorni, e non costringe a ricompilare le dipendenze. Lo lancia già `/finalizza-giornata` dopo il push.

```bash
./scripts/pota_incremental.sh            # dice cosa toglierebbe
./scripts/pota_incremental.sh --esegui   # toglie (84,5 GB la prima volta, sul PC di casa)
```

Se non basta:

```bash
./scripts/clean_disk_space.sh
```

Mostra prima un report (dimensione di ciascun candidato + `df -h` attuale), poi chiede conferma.
Cancella (rigenerabili, nessuna perdita di dati): `target/debug` dei tre alberi Rust,
`sws-editor/node_modules`, immagini podman *dangling*. **Non tocca** `target/release`, `.bak/`
dei progetti, le cartelle `.run*` di test/dev — li riporta solo in dimensione, per decidere a
mano se vale la pena liberarli.

```bash
./scripts/clean_disk_space.sh -y                # nessuna conferma, per uso non presidiato
./scripts/clean_disk_space.sh --full-images      # elenca anche le immagini podman "vecchie" (non dangling)
./scripts/clean_disk_space.sh --cargo-cache      # svuota anche ~/.cargo/registry (impatta tutti i progetti Rust)
```

Dopo la pulizia il prossimo `cargo build`/`cargo check` ricompila da zero (nessuna cache
incrementale) — un paio di minuti, normale, non un errore.

---

*Traccia: **T-65 — nessuno avvisa **prima**: il disco pieno si presenta come un «Bus error» del linker, e `session_start.sh` potrebbe dirlo all'avvio**.*

## 3. Il browser non vede il runtime dopo aver installato il certificato

Sintomi visti dal vivo (2026-08-21): "Cerca runtime" non trova niente anche dopo aver importato
il certificato nel browser; il pulsante Viewer dice che il runtime non risponde mentre l'IDE
funziona; nei log del runtime compaiono `TLS handshake failed: CertificateUnknown` dal PC su cui
gira il browser.

Due cause, entrambe lato browser, nessun guasto sul runtime:

1. **Ogni porta è un origin TLS separato.** Accettare/importare il certificato per
   `https://host:7444` (IDE) NON copre `https://host:7443` (viewer) — e nemmeno lo stesso
   servizio raggiunto per IP invece che per hostname. Vanno accettati tutti gli origin che si
   usano davvero.
2. **La pagina già aperta resta "avvelenata".** Dopo l'accettazione/import, le fetch della
   pagina IDE già aperta continuano a fallire finché non la si ricarica.

Procedura (senza terminale):

1. Dall'IDE: Configurazione → Istanza → Device → Connessione → **"Scarica cert"** (passa dal backend, funziona anche
   prima di ogni accettazione — niente più `curl -k`). Importalo nel browser/OS, **oppure** usa
   l'accettazione rapida per sessione qui sotto.
2. Accetta il certificato per **ciascun origin**: la pagina helper HTTP (porta 8080 sul
   runtime, 8090 sull'editor) ora elenca ENTRAMBI gli indirizzi (IDE e viewer) con lo stato di
   accettazione per ciascuno, e reindirizza solo quando tutti e due rispondono. In alternativa:
   "Accetta cert TLS ↗" nell'IDE per l'admin, e il pulsante "Accetta cert ↗" che compare accanto
   al Viewer quando il probe fallisce su https.
3. **Ricarica la pagina dell'IDE.** Se non lo fai, ci pensa l'IDE a dirtelo: quando rileva che
   il runtime è tornato raggiungibile mostra un banner verde "ricarica la pagina per
   riconnetterti" (sotto c'è un watcher che riprova `/health` ogni 3 s dal momento del primo
   errore). Anche "Cerca runtime", quando fallisce per questo motivo, ora lo dice chiaramente
   con i bottoni "Apri /health" e "Ricarica la pagina" invece del fuorviante "Nessun runtime
   trovato".

---

## 4. Un pulsante che apre un sito esterno (e Login/Logout dal sinottico)

Nel pannello proprietà di un `button` (o `navbutton`), sezione **Azione predefinita**:

| Voce | Cosa fa |
|---|---|
| **Naviga a URL** | apre l'URL indicato; il campo **"Apri in"** scegle tra scheda nuova (default) e stessa scheda |
| **Login** | apre la schermata di login *sopra* il sinottico; al login riuscito si torna alla pagina di prima, con i permessi di scrittura del nuovo utente |
| **Logout** | chiude la sessione e torna al Viewer anonimo (in modalità no-auth rientra nell'admin sintetico) senza ricaricare la pagina |

Note pratiche:

- L'URL può essere assoluto (`https://esempio.it`), interno (`/api/health`) o scritto senza
  schema (`www.google.com`): in quest'ultimo caso viene prefissato `https://` da solo.
- **Su un pannello in kiosk scegli con cura "Apri in"**: con *scheda nuova* il sinottico resta
  aperto sotto ma la scheda nuova, senza barra delle schede, si chiude solo da tastiera; con
  *stessa scheda* si torna al sinottico solo ricaricando (o con il gesto "indietro" del
  browser). Per un pannello senza tastiera, la stessa scheda + una pagina di ritorno è più
  gestibile; per una postazione con mouse e tastiera, la scheda nuova è più comoda.
- Se il browser blocca la finestra popup, la navigazione avviene comunque nella stessa scheda
  invece di non fare niente.
- Il Python `on_press_fn` eventualmente impostato sullo stesso pulsante viene eseguito **prima**
  della navigazione; con Login/Logout invece non viene chiamato (vince l'azione predefinita).
- Queste tre azioni sono **solo web**: il motore LVGL non le supporta.

---

*Traccia: **T-59 — le tre azioni sono solo web e sul pannello LVGL **spariscono in silenzio**: è il referto di compatibilità che deve dirlo**.*

## 5. Compilare tutto e pubblicare le immagini container

Un comando solo. Il `podman login` serve una volta per macchina (senza, il push muore a metà):

```bash
podman login --authfile ~/.config/containers/auth.json ghcr.io
./scripts/build_containers_all.sh --push
```

**Il login va scritto in `~/.config/containers/auth.json`.** Senza `--authfile`, podman lo scrive in
`/run/user/<uid>/containers/auth.json`, che è in RAM e sparisce a ogni riavvio. Quando quel file non
c'è, podman legge `~/.config/containers/auth.json`: il login resta dopo il riavvio. È così su `ufficio`
dal 27-09-2026 e su `elitedesk` dal 25-11-2026.

Compila la SPA e il Rust, poi costruisce e pubblica le **due** immagini su
`ghcr.io/soligolab/sws-runtime` (dal 2026-09-10, Q53: prima erano tre), ognuna con tre tag —
versione dal `Cargo.toml`, sha del commit, e `latest-*`:

| Immagine | Percorso di build | Tag |
|---|---|---|
| aarch64 (Pixsys e qualunque board arm64) | cross-build da x86_64 in container Ubuntu (`build_container.sh`) | `<ver>-arm64`, `<sha>-arm64`, `latest-arm64`, più gli alias `<ver>-arm64-generic` e `latest-arm64-generic` |
| x86_64 | build nativa (`build_container_x86_64.sh`) | `<ver>-amd64`, `<sha>-amd64`, `latest-amd64` |

I percorsi storici `--sdk` (SDK Yocto Pixsys) e `--with-generic` (QEMU, ~50 minuti, binario **non
ottimizzato**) sono stati **rimossi** il 14-09-2026 con la fase due di Q53: passarli ora si ferma
con un messaggio che spiega cosa usare. Il perché sta in
`docs/DEPLOY_CONTAINER_AARCH64.md` §«Perché il percorso QEMU è stato abbandonato».

Varianti:

```bash
./scripts/build_containers_all.sh                    # solo archivi in dist/, nessun push
./scripts/build_containers_all.sh --no-save --push    # solo push, nessun .tar.gz
./scripts/build_containers_all.sh --no-rust --push    # riusa i binari già compilati (niente sudo)
./scripts/build_containers_all.sh --no-lvgl --push    # SENZA sws-lvgl-viewer (il viewer c'è per default dal 2026-08-24)
./scripts/build_container_x86_64.sh --push            # una sola architettura
```

Le trappole, tutte già incontrate dal vivo:

- **Non lanciarlo con `sudo`.** Nessun passo lo richiede: lo richiedeva solo la vecchia aarch64
  via QEMU, che dal 14-09-2026 non esiste più. Lanciato da root, sotto podman rootful la rete
  bridge non passa il DNS dell'host ai container e il builder x86_64 fallisce risolvendo
  `archive.ubuntu.com` pur risolvendo benissimo sull'host (2026-08-07).
- **La prima build aarch64 è lunga** (~8 minuti il runtime, poi il viewer), le successive
  incrementali: `target-container-aarch64-cross/` resta fra una build e l'altra. Se sembra ferma
  su «Compiling», sta compilando.
- **Emulazione arm64** registrata sull'host, una volta per macchina: se
  `/proc/sys/fs/binfmt_misc/qemu-aarch64` non esiste, `sudo apt install qemu-user-static`.
- **Nessuno deve modificare gli script mentre girano** — nemmeno un commento. Bash legge il
  file a blocchi, per offset: il 2026-09-09 un edit al commento in testa allo script di build
  aarch64 di allora, fatto durante la build, l'ha uccisa dopo 51 minuti con
  `line 381: build: command not found` (un frammento di `podman build` letto a metà riga). Il
  rilancio riusa la compilazione già fatta (la `target-container-…` è incrementale), ma la
  sequenza va rifatta da capo. Chi lavora sullo stesso checkout controlli
  `pgrep -af build_container` prima di toccare `scripts/`.

Sul dispositivo, poi, si aggiorna con `install-container.sh --pull` (senza argomento sceglie
`latest-<arch>`), o dall'editor: Configurazione → Istanza → Device → Installazione (§12).
Dettagli in `docs/DEPLOY_CONTAINER_AARCH64.md`.

**Il manuale pubblico** (dal 12-11-2026) si aggiorna a ogni release, a parte dalle immagini:
`./scripts/manuale/pubblica.sh` genera il sito da `docs/manual/` (mkdocs-material in podman) e lo
copia su `sws.soligo.net/manuale/`, scambiando le cartelle in un colpo. Si lancia nello stesso giro
che aggiorna il gateway del VPS; `./scripts/check_manuale_sito.sh` dice prima se c'è un link rotto.
Il sito non carica niente da altri host (18-12-2026): font e Mermaid sono file del sito, e `nginx.conf`
manda una CSP con gli hash sha256 degli script in linea di Material. Se `genera_sito.sh` diventa rosso
per un hash, segui `scripts/manuale/README.md` («Quando la guardia diventa rossa»).

---

*Traccia: **T-66 — «non modificare uno script mentre gira» è affidato alla disciplina, ed è già costato una build di 51 minuti: un lock lo toglie di mezzo**.*

## 6. Vedere cosa disegna il pannello senza avere il pannello

**Il problema.** Il motore LVGL e quello del browser disegnano lo stesso progetto
in due modi diversi, e le differenze si scoprivano solo andando fisicamente
davanti a un dispositivo. Spesso settimane dopo averle introdotte: l'etichetta
del gauge fuori dal cerchio, il navbutton che dava schermo nero, la pipe che non
si riempiva, tutte trovate così.

**La risposta.** `sws-lvgl-viewer --istantanea` disegna una pagina, salva
un'immagine ed esce. Non serve né uno schermo né un dispositivo: il rendering di
LVGL è già interamente software, e SDL2/DRM servono solo a *mostrare* il buffer.

### Lo sa fare anche l'assistente

Dal 2026-09-04 l'assistente dell'IDE ha lo strumento `istantanea_pagina`, e **guarda**
la pagina invece di dichiararla fatta. Dal 10-11-2026 la fotografa **col motore del
progetto**, cioè come la vedrà chi la usa:

- **progetto LVGL**: fa da sé tutto quello che c'è scritto qui sotto — copia il
  progetto, avvia un runtime usa e getta, scatta, converte in PNG. Serve
  `sws-lvgl-viewer` installato accanto al runtime;
- **progetto web** (motore «Web (browser)»): la foto la fa il **browser dell'IDE**
  dove la chat è aperta, con lo stesso canvas dell'editor (`ai/foto_ide.rs` e
  `sws-editor/src/ai/fotoDalBrowser.ts`). Il server manda alla chat la pagina che il
  modello vede, le bozze di simbolo e gli sfondi della conversazione; il browser
  rimanda il PNG. Con la chat staccata la foto la fa la finestra dell'editor. Serve
  quindi l'IDE aperto: senza risposta entro 60 s il modello riceve «nessun IDE
  collegato ha fotografato la pagina». I tocchi (`tocca`) qui non si fanno.

Per provarla senza il modello: il copione
`sws-runtime/crates/sws-web/tests/ai/istantanea-web.json` con
`e2e/chat-istantanea-web.spec.ts` (le due foto finiscono in `tmp/istantanea-web/`).

A mano resta il modo di guardare quando si sta lavorando al rendering, e per
questo la procedura sotto vale ancora.

### Come si usa

Serve un runtime in ascolto con un progetto aperto — quello locale va benissimo:

```bash
./scripts/start_runtime.sh                      # viewer 7443, IDE 7444
cd sws-runtime && cargo build -p sws-lvgl-viewer

./target/debug/sws-lvgl-viewer \
    --base-url http://localhost:7443 \
    --page "Indicatori" \
    --istantanea /tmp/p.ppm

convert /tmp/p.ppm /tmp/p.png     # ImageMagick
pnmtopng /tmp/p.ppm > /tmp/p.png  # oppure netpbm
```

Il formato è **PPM** e non PNG di proposito: nessun encoder da aggiungere, quindi
nessun peso in più nel binario che finisce sul dispositivo (l'intera funzione
costa 21 KB sull'ARM, misurati).

Senza `--page` parte dalla pagina iniziale del progetto, come fa il viewer vero.

### Fotografare quello che succede *dopo* un tocco

```bash
--tocca 160,277                # tocca una volta
--tocca "160,277;661,459"      # tocca, poi risponde alla finestra che si apre
```

Le coordinate sono quelle di pagina, le stesse che si leggono nell'IDE. Il viewer
stampa anche **quali comandi il tocco ha prodotto**:

```
comando prodotto: scrivere Bool(true) su 'demo.cmd.button'
navigazione richiesta: pagina 'demo_p2'
il tocco non ha prodotto nessun comando
```

Serve perché un pulsante che apre la finestra giusta e poi scrive il valore
sbagliato, in una fotografia, sembrerebbe funzionare.

### Quanto lasciar disegnare

`--istantanea-ms` (500 di default) è quanto LVGL lavora prima dello scatto —
tempo **LVGL simulato**, non un'attesa: il ciclo fa `task_handler()` e poi
`tick_inc()`, senza dormire. Misurato il 2026-09-04: 600 ms di tempo LVGL
costano ~145 ms di orologio, 3000 ms ne costano ~290. Chiedere due secondi non fa
quindi aspettare due secondi — e due istantanee della stessa pagina allo stesso
valore sono confrontabili, perché le fasi di un blink cadono sempre allo stesso
punto. LVGL
disegna a pezzi e widget come il gauge o i grafici hanno bisogno di più di un
giro: un'istantanea presa troppo presto coglie una pagina a metà, e la si
scambia per un difetto di rendering. Con `--tocca` conviene alzarlo (800-1500 ms),
perché i tocchi si distribuiscono nel tempo disponibile.

Per cogliere una **fase precisa** di un lampeggio o di una rotazione, si scattano
due istantanee a distanza e si confrontano:

```bash
compare -metric AE a.png b.png null:    # quanti pixel sono cambiati
```

### Confrontarlo col browser

Aprire la stessa pagina nell'IDE, affiancare le due immagini e guardare. È così
che sono venuti fuori, in poche ore: gli oggetti semitrasparenti che sparivano
invece di sbiadire, le pipe che salgono tagliate a metà, le celle della griglia
vuote (in **tutti e due** i motori), la `setpoint` ridotta a una scheda bianca
con le barre di scorrimento.

### Quando NON basta

- **Il touch vero.** `--tocca` alimenta lo stesso indev del dito, ma non prova
  la calibrazione del pannello né il driver tslib.
- **Le prestazioni.** Il tempo di disegno su un x86 non dice niente su un PX30.
- **Lo schermo fisico.** Colori, angolo di visione e retroilluminazione si
  giudicano solo guardando il pannello.

Serve a trovare i difetti *di disegno* prima che arrivino sul dispositivo, non a
sostituire la prova sul dispositivo.

---

*Traccia: **T-62 — `istantanea.rs` fa già tutto questo per l'assistente IA; manca lo stesso pulsante per la persona**.*

## 7. Accendere l'assistente IA nell'editor

La chat nell'IDE guarda il progetto e **propone** modifiche: una persona vede il diff e
decide. Non scrive su disco, non esegue niente, non parla col dispositivo.

### La chiave

Il runtime la cerca in quest'ordine, e si ferma alla prima che trova:

1. la variabile d'ambiente `ANTHROPIC_API_KEY`;
2. `<config_dir>/anthropic.key` — per `start_editor.sh --instance 1` è
   `.run-editor/config/anthropic.key`;
3. `~/.config/sws/anthropic.key`.

Il terzo è quello consigliato: vale per tutte le istanze, non rischia un `git clean`, e sta
fuori dal repo.

```bash
 mkdir -p ~/.config/sws && \
   printf '%s' 'sk-ant-...' > ~/.config/sws/anthropic.key && \
   chmod 600 ~/.config/sws/anthropic.key
```

**Lo spazio prima di `mkdir` non è un refuso**: con `HISTCONTROL=ignorespace` tiene la chiave
fuori da `~/.bash_history`. E `printf '%s'` invece di `echo` così non ci finisce un a-capo (il
runtime fa comunque `.trim()`).

La chiave **non entra mai nel progetto**: il progetto si esporta, si manda in giro e finisce su
un dispositivo. Se manca, l'IDE funziona lo stesso e il pannello dice che l'assistente non è
configurato invece di sembrare rotto.

### Quattro fornitori: Anthropic, Kimi, Mistral o un modello in casa

Kimi (Moonshot) espone la **Messages API di Anthropic** su un endpoint dedicato, quindi lo
streaming, i blocchi, gli strumenti e i nomi degli eventi SSE sono gli stessi: il nostro lettore
di stream non cambia. Cambiano tre cose sole — indirizzo, header di autenticazione e il modo di
chiedere il ragionamento — e il codice le tiene in un `enum` (`ai/client.rs`, `Fornitore`).

Perché averli entrambi: il listino. Su una prova reale misurata il 2026-09-01 (6 giri, 21.468
token in ingresso, 3.750 in uscita) Opus 5 è costato **0,23 $**; la stessa prova con Kimi K3 ne
costerebbe circa **0,14 $**.

| | ingresso | ingresso da cache | uscita |
|---|---|---|---|
| `claude-opus-5-5` (default dal 03-11-2026) | 4 $/Mtok | 0,20 $ | 20 $/Mtok |
| `claude-opus-5` | 5 $/Mtok | 0,50 $ | 25 $/Mtok |
| `kimi-k3` | 3 $/Mtok | 0,30 $ | 15 $/Mtok |
| `mistral-large-latest` (Mistral Large 4, listino del 16-11-2026) | 0,7 $/Mtok | 0,07 $ | 2,1 $/Mtok |

**Il listino si aggiorna da solo** (dal 17-11-2026). Una volta al giorno il gateway del cloud, e ogni pannello o IDE
che non sta dietro il gateway, scarica i prezzi da <https://models.dev> (pubblico, licenza MIT, gli stessi id dei
fornitori) e li scrive in `<config_dir>/ai-prices.json`; nel cloud il gateway lo copia nei progetti aperti. Senza
internet valgono i prezzi scritti nel codice. Un prezzo scaricato che si allontana più di cinque volte da quello che il
codice conosce si scarta, e uno sotto 0,01 $ per milione di token pure: un errore della fonte non deve spegnere il tetto
di spesa. Le immagini (gpt-image-2, FLUX.2) nessuna fonte le copre: restano quelle del codice.

**Nel cloud il listino si corregge a mano**: console → **Prezzi IA** (solo amministratore della piattaforma). La
tabella mostra i prezzi in vigore e da dove vengono (models.dev, interno, a mano); sotto, le righe a mano in JSON, che
vincono su models.dev e arrivano subito nei progetti aperti. Su pannello e IDE locale il listino non si modifica.

Un modello che il listino non conosce si conta ai prezzi di Opus 5 e la chat dice che la spesa è stimata (`≈`). Fanno
eccezione gli altri modelli Mistral di una famiglia col prezzo pubblicato (`mistral-large-…`, `mistral-small-…`,
`codestral-…`, `ministral-…`): si contano al prezzo della loro famiglia, sempre come stima. Un modello in casa non costa
niente — tranne nel cloud, vedi il capitolo 33.

**Dal 04-11-2026 tutto sta nel menù IA** (✨ nel pannello laterale, solo Admin; nello stile VS Code è
l'icona viola in fondo alla barra di attività). Prima c'era una sezione nelle Preferenze IDE e due
voci nel menu ☰: non ci sono più.

| Voce | Cosa si fa | Dove finisce |
|---|---|---|
| **Assistente** | si apre la chat accanto all'editor, o in una finestra | — |
| **Fornitori e chiavi** | Anthropic, Kimi, Mistral, OpenAI, Black Forest Labs e il modello in casa (capitolo 33): chiave, «Prova la chiave» (gratis: l'elenco dei modelli; per Black Forest Labs il saldo dei crediti), cancella | `<config_dir>/<fornitore>.key` (`anthropic.key`, `kimi.key`, `openai.key`, `bfl.key`), permessi `600` |
| **Un modello per scopo** | Assistente, Disegno dei simboli, Traduzione, Sfondi: fornitore, modello, tetto | `<config_dir>/ai.yaml`, sotto `scopi:` |
| **Spesa** | quanto è costata l'IA all'installazione: il mese in corso e i precedenti, per scopo e per fornitore, con i totali | `<config_dir>/ai-spending.json`, ultimi 36 mesi |
| **Regole del progetto** | il tipo di impianto e cosa ogni modello deve sapere | **nel progetto** (`project.yaml`, `ai:`) |

Le chiavi e gli scopi sono dell'**installazione**: non viaggiano con export, deploy o template. Le
regole invece sono del **progetto**, e chi lo riceve le eredita. Simboli e traduzione senza un
modello loro usano quello dell'assistente; gli sfondi vogliono la chiave di OpenAI (gpt-image-2)
o di Black Forest Labs (FLUX.2), e con tutte e due il fornitore si sceglie nello scopo Sfondi. Un
`ai.yaml` del formato di prima (un fornitore solo) vale ancora come scelta dell'assistente, e si
riscrive nel formato nuovo al primo salvataggio. Due avvertenze che il pannello dice da sé:

- **le variabili d'ambiente scavalcano** quella configurazione, e se ce n'è una impostata il
  pannello lo segnala invece di lasciar credere che il salvataggio non funzioni;
- quelle rotte **esistono solo sull'istanza IDE** (avviata senza viewer). Su un runtime che serve
  un impianto rispondono 404: l'assistente lì non si configura dall'interfaccia, ed è una scelta
  e non una dimenticanza.

Restano validi i file, per chi preferisce la shell. La chiave di Kimi si prende su
<https://platform.kimi.ai> e si mette dove il runtime la cerca — stessi tre posti, altro nome:

```bash
 mkdir -p ~/.config/sws && \
   printf '%s' 'sk-...' > ~/.config/sws/kimi.key && \
   chmod 600 ~/.config/sws/kimi.key
```

In alternativa `MOONSHOT_API_KEY` (o `KIMI_API_KEY`) nell'ambiente.

**Mistral** (Francia, dal 16-11-2026) si configura allo stesso modo: la chiave da <https://console.mistral.ai> in
`mistral.key`, oppure `MISTRAL_API_KEY` nell'ambiente; il modello predefinito è `mistral-large-latest`. Parla un'altra
API (in stile OpenAI «chat completions»), che il runtime traduce in `ai/chat_completions.rs`: per chi usa l'IDE non
cambia niente.

**Chi vince, con più chiavi**: nell'ordine, la variabile d'ambiente `SWS_AI_FORNITORE`, poi il fornitore scelto nello
scopo (IA → Un modello per scopo), poi — nel cloud — il **fornitore preferito nell'account** di chi scrive (capitolo 32),
e solo alla fine l'ordine fisso: Anthropic, Kimi, Mistral, il modello in casa. Un fornitore senza chiave si salta. Per
forzarne uno da shell:

```bash
SWS_AI_FORNITORE=kimi ./scripts/start_editor.sh --instance 3
```

`SWS_AI_FORNITORE` accetta `anthropic`/`claude`, `kimi`/`moonshot`, `mistral` e `local`; un valore che non riconosce
**spegne la chat** e lo scrive nel log, invece di ricadere silenziosamente sul default. Il
modello si cambia con `SWS_AI_MODELLO` (per esempio `kimi-k2.6`, più economico, o
`claude-sonnet-5`), e il pannello dice sempre **fornitore e modello** con cui sta parlando:
chi guarda una proposta ha diritto di sapere chi l'ha scritta.

**Quanto può spendere**: ogni conversazione ha un **tetto di spesa**, 10 $ di default. La riga
in alto nella chat dice quanto è costata finora (`0.42 $ / 10 $`; con `≈` davanti se il modello
non è nella tabella dei prezzi e il conto è stimato). Raggiunto il tetto, l'assistente non parte
per il giro successivo e chiede di aprire una conversazione nuova. Il tetto si cambia in
IA → Un modello per scopo, o con `SWS_AI_TETTO_USD=25` nell'ambiente, che vince sul file. Anche
la spesa del modello dei simboli e degli sfondi entra nel tetto della conversazione; gli sfondi
hanno in più un tetto loro (1 $ di default), contato **a stima** per qualità (bassa, media, alta)
con OpenAI. Con FLUX conta il costo che Black Forest Labs dichiara quando accetta la richiesta,
anche se poi la foto non arriva (per esempio perché ci mette più di quattro minuti): la richiesta
è partita, e si paga.

**Quanto ha speso finora**: IA → **Spesa** somma tutte le conversazioni dell'installazione, mese
per mese, per scopo e per fornitore. È un conto fatto qui e non una fattura. Il file è
`<config_dir>/ai-spending.json`; se qualcuno lo rovina a mano, alla chiamata successiva viene messo
da parte come `ai-spending.json.broken-<data>-<ora>` e ne parte uno nuovo.

Per misurare una prova, `SWS_AI_MISURE=tmp/ai-misure` scrive un resoconto per conversazione
(giri, token per voce, costo, minuti, strumenti chiamati, correzioni).

### Usarla

IA → **Assistente** → «Apri accanto all'editor» (solo Admin). Si scrive cosa serve, in italiano:

> aggiungi alla pagina Indicatori un bottone che accende e spegne la luce del salotto — è su
> MQTT, broker 192.168.1.50, topic `casa/salotto/luce`

L'assistente legge il progetto, si fa dare lo schema dei tipi che deve scrivere, valida la
proposta e la manda. Nel pannello compaiono le chiamate agli strumenti mentre accadono, poi il
diff: tre elenchi — tag, sorgenti, oggetti in pagina — e due pulsanti.

**Applica non salva.** La modifica va nell'editor: `Ctrl+Z` la annulla in un colpo solo
(entrambe le metà, pagine *e* tag/sorgenti), e il disco aspetta che si prema **Salva**.

Se il progetto è cambiato da quando l'assistente l'ha letto — un'altra scheda, un deploy — la
proposta viene **scartata** e il pannello lo dice: va richiesta di nuovo.

### Le regole del progetto

IA → **Regole del progetto**: una riga col tipo di impianto («impianto fotovoltaico e
idroelettrico in montagna») e un testo per le regole generali e per ciascuno scopo. Esempi che
servono davvero: un glossario per la traduzione («marcia = run»), uno stile per i simboli («grigi,
colore solo per lo stato»), come disporre i valori per l'assistente. Entrano in ogni chiamata,
quindi **brevi**: al massimo 4000 caratteri per campo, e il validatore lo controlla.

Il modello le riceve **dopo** le regole di SWS, con la frase che non le scavalcano: «proponi, non
scrivere» e i due passi degli sfondi valgono comunque. Attenzione però: un progetto ricevuto da
altri porta le sue regole, che sono testo che va dritto nel prompt. Leggile prima di usare
l'assistente su un progetto che non hai scritto tu.

### Gli sfondi, in due passi

Con la chiave di OpenAI o di Black Forest Labs l'assistente sa fare le foto di sfondo di una
pagina. La regola è del prodotto, e lo strumento la impone:

1. **la base**: l'assistente genera una o più candidate e si ferma; sotto ogni miniatura in chat
   c'è **«Usa come base»**, e la base la sceglie la persona, non il modello;
2. **le varianti** (giorno, alba, tramonto, sera, notte) si fanno **modificando la base scelta**:
   stessa inquadratura, stessi oggetti negli stessi punti, cambia solo la luce. Generarle da capo
   sposterebbe gli oggetti, e la dissolvenza fra loro li mostrerebbe doppi.

**La misura** (dal 20-11-2026) è quella dell'area della pagina, fra testata e piede della
cornice: su un TY570 verticale con la cornice della fiera, 600×930. Prima della prima base
l'assistente chiede due cose, con la scheda delle domande:

- **la misura**: esatta (pesa meno), oppure una volta e mezza (900×1395, più nitida);
- **se servirà anche col progetto girato**: sì vuol dire due immagini, la seconda ricomposta per
  l'altro verso (1024×506 nell'esempio). Costa il doppio, e ogni luce si fa per tutte e due.

La seconda immagine, la «gemella», si sceglie con la sua base ed entra nel progetto da sola. Quando
si cambia **Orientamento** in Impostazioni progetto → Formato, le pagine passano alla gemella:
`sfondo_immagine` e le foto della dissolvenza, che prendono anche la misura dell'area nuova.

In pagina le foto sono oggetti `image` sovrapposti grandi come l'area, con `image_fit: cover`; la
dissolvenza è l'opacità legata a un tag (`bindings.opacity`, con la scala `in_min`/`in_max` →
0..1). Il template **Montagna — fotovoltaico e idroelettrico** ne ha due esempi: tre foto che
seguono l'ora simulata, e una pagina *Lago* con un cursore giorno/notte. Le foto arrivano con la
proposta e si scrivono in `images/` al **Salva**: fra «Applica» e Salva la pagina si vede senza.

### Provarla senza spendere token

```bash
SWS_AI_FAKE=sws-runtime/crates/sws-web/tests/ai/luce-mqtt.json \
  ./scripts/start_editor.sh --instance 3
```

Rigioca una traccia registrata invece di chiamare il modello. Gli strumenti che esegue sono
quelli veri: il copione dice *cosa* chiamare, non cosa risponde. Serve per provare il
pannello, il diff e l'annullamento in modo deterministico — il modello vero risponde diverso
ogni volta, e una prova che dipende da lui non è una prova.

Il copione lavora a **toppa** (`sorgenti_aggiunte`, `tag_aggiunti`, `oggetti_aggiunti`) e non a
progetto intero, così vale per qualunque progetto aperto.

### Cosa l'assistente non può fare, per costruzione

Niente esecuzione di Python (l'endpoint che la offriva, `/api/script/exec`, è stato tolto con
Q47; e comunque girava senza sandbox quando RestrictedPython manca, che sul PC di sviluppo è la
norma), niente export del progetto (lo ZIP porta i segreti
in chiaro — decisione del 2026-07-29), nessun `PUT`, nessun deploy, nessun accesso al
filesystem. Legge il progetto **mascherato**, come lo vede il browser: le password dei driver
non entrano nel contesto del modello.

### Gli endpoint valgono anche da soli

Senza nessuna IA:

```bash
# «questo progetto è valido?» — senza salvarlo
curl -s -X POST localhost:8464/api/project/validate \
  -H 'content-type: application/json' \
  -d '{"pages":[{"id":"p","name":"Prova","objects":[
        {"id":"b","type":"button","x":0,"y":0,"lable":"ops"}]}]}' | jq

# i campi validi di un tipo, con la loro documentazione e un esempio vero
curl -s 'localhost:8464/api/schema/synoptic?tipo=button' | jq
curl -s 'localhost:8464/api/schema/source?kind=mqtt'     | jq '.mapping'
```

Prima di questi non c'era modo di chiedere «questo progetto è valido?» senza prima rovinarlo.


---

## 8. Confrontare a numeri quello che disegna il browser con quello che disegna il pannello

Il capitolo 6 spiega come *vedere* cosa disegna il motore LVGL senza il pannello. Questo spiega
come **confrontarlo col browser misurando**, invece che guardando due schermate e fidandosi
dell'occhio.

Serve quando si sospetta una divergenza WYSIWYG: un widget che sui due motori non viene uguale.
L'occhio, davanti a due immagini vicine, dice «sì, più o meno» — che è esattamente la risposta che
non serve. È così che è stata misurata la divergenza del grafico a barre (Q28): le barre sono più
del doppio nel browser, e nessuno se n'era accorto in mesi.

### Il giro completo

Un runtime usa e getta, la stessa pagina, gli stessi valori scritti a mano nei tag, e due misure.

```bash
W=/tmp/confronto; AP=8690; VP=8691; rm -rf $W; mkdir -p $W/{config,projects}
./sws-runtime/target/debug/sws-runtime --config $W/config --projects-root $W/projects \
  --templates-root examples/templates --www sws-editor/dist \
  --viewer-port $VP --admin-port $AP &

curl -sf -X POST localhost:$AP/api/projects -H 'Content-Type: application/json' -d '{"name":"c"}'
curl -sf -X POST localhost:$AP/api/projects/c/open
curl -sf -X PUT localhost:$AP/api/project/tags -H 'Content-Type: application/json' \
  -d '[{"id":"q.a","data_type":"float"}]'
curl -sf -X PUT "localhost:$AP/api/synoptics/Pagina%201" -H 'Content-Type: application/json' -d '{...}'

# I valori si SCRIVONO: all'istantanea i tag valgono il loro valore iniziale, che
# è sempre zero — non esiste un "initial_value" da dichiarare, e nemmeno i tag
# calcolati aiutano, perché senza acquisizione non vengono valutati.
curl -sf -X PUT localhost:$AP/api/tags/q.a -H 'Content-Type: application/json' -d '{"value":45}'

# Il pannello: un PPM, che è RGB888 grezzo e si legge in dieci righe di Python.
./sws-runtime/target/debug/sws-lvgl-viewer --base-url http://localhost:$VP \
  --page "Pagina 1" --istantanea $W/p.ppm
```

Per il browser basta Playwright sulla porta **viewer** (`$VP`), leggendo gli attributi degli
elementi invece dei pixel: `document.querySelectorAll("svg rect")` e il loro `height`.

### Le tre trappole, tutte pagate

1. **I tag valgono zero.** Non perché l'istantanea sia cieca — `--istantanea` legge i valori dal
   runtime che gli si indica con `--base-url`, ed è per questo che scriverli funziona (è lo
   *strumento della chat* del capitolo 6 ad avere un banco isolato dal campo, non questo comando).
   Valgono zero perché un runtime usa e getta non ha nessuna sorgente in acquisizione, e non esiste
   un valore iniziale da dichiarare: `TagDef::initial_value()` restituisce sempre lo zero del tipo.
   Nemmeno un tag **calcolato** aiuta — senza acquisizione l'espressione non viene valutata; provato.
   L'unica strada è `PUT /api/tags/:id` prima di scattare.
2. **I colori tornano quantizzati in RGB565.** Un `#3b82f6` esce come `rgb(57,129,246)`. Si
   confronta con una tolleranza (±14 va bene), non con l'uguaglianza.
3. **Contare i pixel di un colore non è misurare un'altezza.** Gli angoli smussati e
   l'antialiasing fanno mancare qualche percento. Per un'altezza conviene prendere
   `max(y) - min(y) + 1` fra i pixel di quel colore.

### Cosa se ne ricava

Numeri confrontabili fra i due motori — «130 px contro 61» — che si possono mettere in una scheda
di `OPEN_QUESTIONS.md` e su cui si può decidere. `scripts/check_fuori_pagina_lvgl.sh` è un esempio
completo e funzionante di questo giro, da copiare.

---

*Traccia: **T-63 — questa procedura si riscrive da capo a ogni sospetto: va incapsulata in una guardia riusabile**.*

## 9. Il deploy dell'immagine fallisce dopo un factory reset del dispositivo

**Il sintomo.** Dal pannello Runtime dell'IDE, «Deploy» dell'immagine container si ferma e nel
registro compare un muro di testo allarmante:

```
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@    WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!     @
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
IT IS POSSIBLE THAT SOMEONE IS DOING SOMETHING NASTY!
...
Offending ECDSA key in /home/ut1/.ssh/known_hosts:53
Host key verification failed.
ERROR: ssh fallito (exit 255)
```

**Non è un attacco, ed ssh fa bene a fermarsi.** Un **factory reset rigenera le chiavi host SSH**
del dispositivo: la macchina è la stessa, ma si presenta con un'identità nuova, e il tuo
`known_hosts` ha ancora quella vecchia. Visto da fuori, questo e un attacco man-in-the-middle sono
indistinguibili — solo tu sai di aver premuto «factory reset».

### Il rimedio, dall'editor

Sotto il registro compare un avviso che nomina il factory reset, con il pulsante **«Dimentica la
vecchia chiave e riprova»**. Preme `POST /api/device/hostkey/forget` (solo Admin, registrato
nell'audit), che esegue `ssh-keygen -R` sul `known_hosts` **di questo PC** — anche nella forma
`[host]:porta` che OpenSSH usa fuori dalla porta 22 — e rilancia il deploy.

Tiene un backup in `known_hosts.old`, e tocca **solo** l'host in questione: le altre righe restano.

**Non è automatico, ed è una scelta.** Il pulsante esiste per risparmiarti il terminale, non per
decidere al posto tuo: se non hai resettato niente, quell'avviso è l'unico posto in cui il sistema
può dirti che stai parlando con una macchina diversa da quella di ieri. Fermati e verifica.

### Il pulsante non basta se hai appena resettato

Toglie la chiave **vecchia**; non installa quella **nuova**. E il factory reset ha cancellato anche
`authorized_keys` sul dispositivo. Quindi dopo un reset vero servono **due** gesti, e sistemarne uno
solo lascia il deploy fermo:

```sh
# 1. (equivale al pulsante — usalo se il deploy non parte dall'IDE)
ssh-keygen -f ~/.ssh/known_hosts -R 192.168.1.16

# 2. Reinstalla la chiave pubblica: chiede la password una volta.
ssh-copy-id -o StrictHostKeyChecking=accept-new -i ~/.ssh/id_ed25519.pub user@192.168.1.16

# 3. Verifica che entri senza password, PRIMA di rifare il deploy.
ssh -o BatchMode=yes user@192.168.1.16 'echo ok'
```

Il passo 3 non è cerimoniale: se risponde `ok` il deploy funzionerà; se chiede ancora qualcosa
fallirà allo stesso modo e avrai perso un altro giro.

### Perché ssh si ferma davvero, e prima non lo faceva

Fino alla 2.6.0 il deploy invocava ssh con `-o StrictHostKeyChecking=no`, e la cosa sembrava
prudente: «accetta e vai». **Era una falla**, e conviene sapere perché, perché è controintuitivo.

Da `ssh_config(5)`, alla voce `StrictHostKeyChecking`:

> If this flag is set to `no` or `off`, ssh will automatically add new host keys to the user known
> hosts files and **allow connections to hosts with changed hostkeys to proceed**, subject to some
> restrictions.

Quelle «restrizioni» sono la disabilitazione di password e keyboard-interactive — **non** della
chiave pubblica. Tradotto: su un dispositivo dove `ssh-copy-id` era già stato fatto, un deploy verso
un host che aveva cambiato identità sarebbe **passato in silenzio**.

Il 2026-09-07 ce ne siamo accorti solo per una coincidenza: il factory reset aveva cancellato anche
`authorized_keys`, quindi non restava nessun metodo di autenticazione e il comando falliva con
`Permission denied (publickey,password)`. Senza quella coincidenza, nessun errore e nessun avviso.

Dalla 2.6.5 l'opzione è **`accept-new`**, che è la differenza che conta:

| | `no` (prima) | `accept-new` (ora) |
|---|---|---|
| Dispositivo mai visto | accettato in silenzio | accettato in silenzio |
| Chiave **cambiata**, accesso a password | fallisce, per effetto collaterale | **rifiuta**, con l'avviso |
| Chiave **cambiata**, accesso a chiave | **prosegue in silenzio** | **rifiuta**, con l'avviso |

Il primo deploy verso un pannello nuovo quindi non cambia. A cambiare è che il caso pericoloso ora
si vede sempre. La guardia `scripts/check_chiave_host.sh` fallisce se `StrictHostKeyChecking=no`
ricompare in un'invocazione.

### Due trappole collegate

- **L'indirizzo può essere cambiato anche lui.** Dopo un reset il dispositivo può prendere un IP
  diverso: se `192.168.1.16` era di un'altra macchina, la riga incriminata in `known_hosts`
  appartiene a quella, non a questa. Meglio ragionare sul nome mDNS
  (`<modello>-<seriale>.local`) che sull'indirizzo.
- **L'utente conta.** Il deploy del container usa l'utente limitato (`user@`); `pixsys@` è
  l'accesso privilegiato che serve solo in fase di test. Reinstallare la chiave per uno non la
  installa per l'altro, e nessun comando di produzione deve presupporre il secondo.

Il rituale pre-sessione più generale (host key cambiata dopo un re-flash) è in
[`TEST_SETUPS.md`](TEST_SETUPS.md#procedura-ricorrente-del-maintainer-non-automatizzata).
Questo capitolo è il caso specifico del deploy container, che ha un rimedio suo dentro l'editor.

---

*Traccia: **T-64 — il passo 3 («verifica che entri senza password») è una sonda che esiste già e che nessuno lancia dopo il «dimentica la chiave»**.*

## 10. Provare una modifica su un dispositivo senza pubblicare niente

Sei su un ramo, hai toccato il Rust, e vuoi vedere se funziona **sul pannello** — non
pubblicare una release. Il capitolo 5 costruisce e pubblica tutte e tre le immagini: qui ne
serve una sola, e il registry non va toccato.

### Perché non `--push`

`build_container.sh --push` pubblica **tre** tag, e uno è `latest-arm64`: è il default di
`install-container.sh --pull` e quello che il deploy dall'IDE usa se lasci «Registry». Puntarlo
a una build di ramo significa che il prossimo deploy — anche di qualcun altro, anche fra un
mese — prende in silenzio il tuo esperimento. Per una prova si usa l'**archivio locale**, che
non lascia tracce fuori da questa macchina.

### La sequenza

```bash
cd ~/sws                                     # sul tuo ramo, niente da cambiare

# 1. Metti da parte l'archivio della release, se ha la stessa versione.
#    La build lo SOVRASCRIVE — il nome dipende da `version` in Cargo.toml, non
#    dal ramo — e nel menu dell'IDE i due sarebbero indistinguibili: stesso
#    nome, nessuna data. È già successo (2026-07-31, un archivio del giorno
#    prima finito su un dispositivo).
V=$(grep -m1 '^version' sws-runtime/Cargo.toml | cut -d'"' -f2)
mv "dist/sws-runtime-$V-aarch64-image.tar.gz" \
   "dist/sws-runtime-$V-aarch64-image.tar.gz.rilascio" 2>/dev/null || true

# 2. Una sola immagine, quella del pannello Pixsys. Niente --push.
./scripts/build_container.sh
```

Il grosso del tempo è la cross-compilazione Rust per aarch64. Due leve, se ti servono:

- `--no-spa` se hai toccato **solo** il Rust — riusa `sws-editor/dist` com'è;
- `--no-lvgl` se stai provando qualcosa che col pannello LVGL non c'entra. **Attenzione**: il
  companion `sws-lvgl-viewer` esce dall'immagine, quindi su un dispositivo che lo usa il
  container LVGL non parte più. Per una prova sul viewer web va bene; per un progetto LVGL no.

### Il deploy dall'IDE

Nell'IDE: **Configurazione → Istanza → Device → Installazione**, e poi

| Campo | Valore |
|---|---|
| Sorgente immagine | **Archivio locale (offline)** — non «Registry (consigliato)» |
| Immagine | `sws-runtime-<versione>-aarch64-image.tar.gz` |
| Host | il nome mDNS del pannello (`<modello>-<seriale>.local`) |
| Utente | `user` — le credenziali limitate; `pixsys` è privilegiato e non va usato qui |

L'archivio viaggia intero via `scp` (~150 MB) e viene caricato sul dispositivo: più lento del
registry, che manderebbe il solo layer cambiato, ma non pubblica niente.

Se la chiave host è cambiata da un reset, vale il capitolo 9.

### Dopo la prova

```bash
mv "dist/sws-runtime-$V-aarch64-image.tar.gz.rilascio" \
   "dist/sws-runtime-$V-aarch64-image.tar.gz"
```

E un dettaglio che sorprende: `build_container.sh` ricostruisce anche la SPA in
`sws-editor/dist`, che è la stessa che il tuo editor locale sta servendo. Le correzioni lato
browser le vedi con un ricaricamento forzato della pagina, senza riavviare niente.

---

*Traccia: **T-61 — i due `mv` esistono solo perché il nome dell'archivio non dice da quale ramo viene**.*

## 11. Leggere la mail di GitHub che dice «CI failed»

Nata il 2026-09-09, quando il maintainer ha ricevuto la mail sul push della 2.7.0 e ha detto
«di CI/CD non so nulla». La CI era rossa **da mesi** e nessuno lo aveva letto.

**Cos'è.** A ogni push su `main` GitHub esegue `.github/workflows/ci.yml` su una macchina
pulita: otto «job», ognuno una colonna di passi. Se un job fallisce arriva la mail. La pagina
è `github.com/soligolab/sws/actions`: il run in testa è l'ultimo push.

**I simboli.** Verde: passato. Rosso: un passo è fallito. **Cerchio grigio barrato: saltato,
non fallito** — «DCO sign-off» gira solo sulle pull request, quindi sui push è sempre grigio;
«Rust build & test» e «Rust SBOM» dipendono da «Rust lint» e restano grigi se quello cade.

**Cosa leggere, in ordine.**

1. Nel riepilogo, la colonna a sinistra: quali job sono rossi.
2. Cliccare il job rosso: la lista dei passi, uno è rosso. Cliccarlo: il registro. Le ultime
   trenta righe dicono quasi sempre tutto; `exit code 101` è cargo che si è fermato, la riga
   che comincia per `error:` sopra dice perché.
3. Gli **avvisi gialli** in fondo («Node.js 20 is deprecated…») riguardano le azioni di GitHub,
   non il nostro codice: non fanno fallire niente.

**Cosa c'era di rotto, perché non torni.** Tre cose che il codice non c'entrava:

| Job | Causa | Rimedio |
|---|---|---|
| Rust lint, 13 secondi | toolchain **1.75** (2023): non leggeva il lockfile v4, non compilava `time`/`icu` | toolchain **1.94** in `ci.yml`, `rust-version = "1.88"` in `Cargo.toml` |
| Rust lint, dopo | il runner non ha SDL2, libdrm, FreeType, libclang, python3-dev (prerequisiti del README) | passo `apt-get` nei job che compilano |
| Rust audit | cargo-audit **0.21** non legge più il database (CVSS 4.0) | 0.22.2; le 5 vulnerabilità a monte in `sws-runtime/.cargo/audit.toml`, ognuna col perché |
| Rust SBOM | `cargo install` senza versione → 0.5.9, dove `--output-file` non esiste | pinnata la 0.5.9, `--override-filename`, un `sbom.json` per crate |

La regola che ne esce: **ogni strumento della CI è pinnato a una versione**, e la versione
Rust della CI è quella delle macchine di sviluppo — così `cargo fmt --check` dice la stessa cosa
qui e là. Quando `cargo audit` si accende su una vulnerabilità nuova, il job fallisce: è quello
che deve fare. Si aggiunge una riga a `audit.toml` **solo** se la correzione non esiste o non
dipende da noi, e si scrive accanto perché.

**Da qui.** Un run verde su `main` è la prova che il codice compila e passa i test su una
macchina che non è la nostra — la prima volta è stata il 2026-09-09, `bf46d06`. Non sostituisce
il collaudo sul dispositivo: la CI non ha un pannello.

---

*Traccia: **T-65 — la CI è stata rossa **per mesi** senza che nessuno lo leggesse: `session_start.sh` può dirlo a ogni sessione**.*

## 12. Installare il runtime su un dispositivo dall'editor

Configurazione → Istanza → Device → Installazione, dal 2026-09-09 (Q52) un flusso in cinque
passi. Vale per **qualunque** macchina Linux raggiungibile via ssh con podman: SWS non guarda la
marca.

1. **Destinazione.** Scrivi host o IP, oppure «Cerca dispositivi in rete»: la tabella elenca ciò
   che mDNS vede sulla LAN — nome, indirizzo, servizi annunciati (ssh, sftp, workstation) e «SWS
   vX» se un runtime c'è già. Clicca la riga giusta. Se l'editor è già collegato a un dispositivo,
   il campo è precompilato con il suo hostname. **Chi non si annuncia via mDNS non compare**:
   molte distro pubblicano solo `_workstation`, alcune niente — l'IP a mano funziona sempre.
2. **Credenziali.** Utente `user` (quello limitato dell'utente finale, mai `root`) e password. La
   password resta nel modulo finché la pagina è aperta e non viene salvata da nessuna parte.
3. **Verifica dispositivo.** Una sessione ssh, fino a 30 secondi, che **guarda senza toccare**:
   architettura e sistema, podman e versione (serve ≥ 4.4), mappature subuid/subgid, linger,
   sessione systemd dell'utente, spazio nello storage di podman (~1,5 GB), cartella dati, un SWS
   già installato. Ogni riga è ✓, ⚠ o ✗ con il rimedio accanto; ⚠ non ferma (il linger, per
   esempio, l'installer prova ad abilitarlo da solo), ✗ sì. Se la chiave host è cambiata compare
   il pulsante «Dimentica la vecchia chiave e riprova» (§9): la verifica riparte da sola dopo.
4. **Immagine.** Registry per default; il riferimento (`latest-arm64` per qualunque aarch64,
   `latest-amd64` per x86: un'immagine per architettura, Q53) lo propone la verifica e finisce nel
   campo «riferimento immagine», che resta modificabile. «Archivio locale» compare solo se l'editor gira
   dal repo (ha `dist/`).
5. **Installa** (o **Aggiorna**, se SWS c'è già). Spento solo quando la verifica ha trovato ✗: il
   titolo del pulsante dice di leggere la lista. Il registro scorre come prima.

Cosa NON vedi se l'editor non gira da un checkout del repo (Q51): «Pacchetto runtime», il
selettore Binario/Container e «Archivio locale». Non è un guasto: sono strumenti di sviluppo che
senza `scripts/` e `dist/` non possono funzionare, e il server lo dice (`GET /api/build/stato`).

Da riga di comando la stessa sonda si lancia con
`ssh user@<host> 'sh -s' < deploy/container/sonda-dispositivo.sh`: stampa i fatti grezzi,
`SONDA chiave=valore`, senza giudizio.

---

## 13. Dove sta la lista dei dispositivi registrati

Dal 2026-09-10 (Q50) la lista dei pannelli salvati (oggi Device → Connessione → «Pannelli salvati», prima la voce «Dispositivi») non è più nel browser: la tiene il
runtime che serve l'editor, nel file

```
<cartella progetti>/.ambiente/dispositivi.yaml      # di solito ~/sws_projects/.ambiente/
```

con etichetta, URL della porta di gestione e utente. **Mai la password**: quella si chiede nella
riga della scheda e resta in memoria finché la pagina è aperta. `.ambiente` è la cartella, dentro
quella dei progetti, per ciò che descrive l'ambiente di lavoro e non è un progetto; il punto
davanti la tiene fuori dall'elenco dei progetti. Fa parte del backup della cartella dei progetti.

Come si riempie: a mano dal modulo in fondo alla scheda; da «Cerca dispositivi in rete», che
elenca ciò che mDNS vede con un «+» per riga; da «+ Dispositivi» accanto a ogni runtime trovato da
«Cerca runtime» in Configurazione → Istanza → Device → Connessione. La vecchia lista del browser si sposta sul server da
sola la prima volta che apri la scheda dopo l'aggiornamento, senza le password.

Da riga di comando: `curl -s http://localhost:8460/api/devices` (o la porta del tuo editor) la
mostra; il file si può anche scrivere a mano, purché non contenga campi in più — un `pass:` lo fa
rifiutare, apposta.

---

## 14. Convertire un progetto da LVGL a Web (o viceversa)

**Dall'editor**, con il progetto aperto: deseleziona tutto (un clic sullo sfondo del canvas), e
nel pannello destro, in fondo, il bottone **«Impostazioni progetto…»** apre la pagina Configurazione → Progetto →
Impostazioni progetto: lì c'è **«Motore di rendering»**.

Sta lì e non in Configurazione perché è lì che vivono già le altre impostazioni di livello
progetto — modalità pagina, home page — e tenerne due case è il modo di farle divergere.

Passando da qui **la trappola del percorso manuale non esiste**: il progetto in memoria si
aggiorna, il runtime del pannello commuta subito, e convertendo **verso** LVGL compare l'avviso su
cosa può sparire. *(Fino all'11-09-2026 il pulsante non c'era: T-58.)*

### A mano, a progetto chiuso

Serve ancora quando il progetto non è aperto nell'editor, o da riga di comando.

1. **Chiudi il progetto nell'editor** (o ferma il runtime che lo tiene aperto). Non è pignoleria:
   il runtime carica `project.yaml` all'apertura e lo riscrive **dalla memoria** al primo
   salvataggio. Se modifichi il file con il progetto aperto, il primo salvataggio rimette il
   valore di prima e sembra che la modifica non abbia attecchito.
2. Apri `<cartella progetti>/<nome progetto>/project.yaml` e cambia il blocco:
   ```yaml
   target:
     kind: lvgl_wayland     # → web
   ```
   In alternativa **cancella tutto il blocco `target:`**: un progetto senza `target` vale `web`.
   Non è una scorciatoia, è la regola — i progetti creati prima che il campo esistesse sono tutti
   web, e `wanted_engine` (`sws-web/src/display_target.rs`) tratta `None` e `Web` allo stesso modo.
3. Riapri il progetto.

### Che cosa succede dopo, sul dispositivo

Il campo non è decorativo: all'apertura e a ogni cambio del target il runtime del pannello
commuta lo schermo da sé, via D-Bus (`display_target.rs`, dal 29-09-2026) — spegne il viewer LVGL e
accende il browser, o il contrario. Com'è andata si legge in Configurazione → Istanza → Device →
Connessione, riga «Schermo del pannello». Quindi convertire un
progetto **cambia che cosa si vede sul pannello** al primo deploy successivo.

### La direzione conta

**LVGL → web è la direzione sicura**: il renderer web disegna più tipi di oggetto di quello LVGL,
quindi tutto ciò che si vedeva sul pannello si vedrà anche nel browser.

**Web → LVGL no**: un progetto web può contenere oggetti che il motore LVGL non sa disegnare. La
palette dell'editor li distingue — in un progetto LVGL i tipi supportati portano un distintivo
«L» — ma un progetto già disegnato per il web non viene ricontrollato quando cambi `target`. Dopo
la conversione conviene aprire ogni pagina e guardarla sul pannello, non solo nel browser.

*Traccia: **T-59** — l'avviso sulla conversione verso LVGL è oggi generico; il referto di
compatibilità lo sostituirà con l'elenco vero degli oggetti che quel pannello non disegna.*

*Traccia: **T-58 (il pulsante) e T-59 (il referto che sostituisce «apri ogni pagina e guardala sul pannello»)**.*

## 15. Passare parametri a una funzione di progetto, e chiamarla da uno script globale

Questo capitolo esiste perché il meccanismo **funziona già** ma non si trova: né qui né nell'IDE
c'era scritto abbastanza da scoprirlo guardando solo il progetto (T-69).

### Dichiarare i parametri

Nella scheda **Funzioni**, ogni parametro dichiarato ha un nome e, opzionalmente, un valore di
default. A esecuzione, ogni parametro diventa una **variabile globale dello script** con quel
nome — non un dizionario, non `args['x']`:

```python
# Funzione "saluta", parametro dichiarato: chi (default: "operatore")
tags.write('ultimo_saluto', f"Ciao, {chi}!")
```

### Passare i valori: tre punti d'ingresso, stesso meccanismo

1. **Un pulsante nel sinottico**, campo `on_press_args` (o `on_release_args`) dell'oggetto:
   ```yaml
   on_press_fn: saluta
   on_press_args: { chi: "Mario" }
   ```
2. **`POST /api/script/run/:name`**, corpo `{"args": {"chi": "Mario"}}` — la stessa rotta che
   preme il pulsante «Esegui» nell'IDE.
3. **Uno script globale**, con `functions.run(nome, **kwargs)` (T-69, fase C) — l'unico dei tre
   che gira **in-process**, senza una chiamata HTTP:
   ```python
   functions.run('saluta', chi='Mario')
   ```
   Serve a dare a una funzione un trigger che oggi non ha (`FunctionDef` non porta un
   `ScriptTrigger` proprio, di proposito: duplicherebbe la macchina di scheduling già negli
   script globali) — uno script globale di una riga, sul trigger che serve, la richiama.

In tutti e tre i casi, dentro allo script i parametri sono variabili come `chi` sopra: stesso
nome dichiarato, valore passato o default se assente. Non esiste una quarta via che passi i
parametri diversamente.

**Il default lo mette il runtime**, dal 05-11-2026 (L0): prima lo riempiva solo il pannellino di
prova del viewer, e un pulsante senza `on_press_args` mandava la funzione in `NameError` sul
parametro. Un parametro **senza** default che il chiamante non passa resta indefinito: usarlo dà
ancora `NameError`, quindi a un parametro che un pulsante può lasciare vuoto conviene dare un
default.

### Cosa c'è dentro una funzione o uno script

- I nomi pronti, senza `import`: `tags`, `print`, `send_telegram`, `now_ms`, `uptime_ms`,
  `delta_ms`, `state`, `functions`, `tr`. L'elenco vero è uno solo, `NOMI_FORNITI` in
  `sws-runtime/crates/sws-pyscript/src/lib.rs`, e l'IDE lo legge da `GET /api/script/nomi`.
- `print` va nel log del runtime col nome della funzione o dello script; per una funzione anche
  nella risposta di `POST /api/script/run/:name`, cioè nel risultato di «Prova».
- `for`, `+=`, `a, b = …` e le comprensioni funzionano come in Python normale, anche sul
  pannello. Fino al 05-11-2026 davano `NameError` (`_print_`, `_getiter_`, `_inplacevar_`) **solo
  sul pannello**: sul PC di sviluppo RestrictedPython di solito manca, e lì passavano. Un limite
  resta: `+=` va solo su un nome (`n += 1`); `conteggi['k'] += 1` e `o.x += 1` la sandbox li
  rifiuta, e si scrivono `conteggi['k'] = conteggi['k'] + 1`.
- I builtin: quelli di `safe_builtins` (`int`, `float`, `str`, `len`, `range`, `round`…) più
  `min`, `max`, `sum`, `list`, `dict`, `enumerate`, `any`, `all`, `sorted`.
- **Le costanti di primo livello si vedono dentro un `def`** dello stesso script, come in Python
  normale (dal 21-11-2026; prima il codice girava con `exec(codice, globali, {})` e non si
  vedevano, ed è il motivo per cui la tabella di `demo-sim` sta ancora dentro `wave`). Non
  sopravvivono al giro: un valore da ricordare fra un giro e l'altro va in `state`.
- `f(*lista)` e `f(**diz)` funzionano anche sul pannello (dal 21-11-2026; prima davano `NameError`
  solo lì, per la guardia `_apply_` che mancava).
- Un parametro di funzione non può cominciare con `_` né chiamarsi come un nome pronto (`tags`,
  `state`, `print`…): lo coprirebbe, e il salvataggio lo rifiuta.

### Cosa NON fare

`functions.run` esiste solo per gli script globali — chiamarlo da **dentro un'altra funzione**
solleva un errore esplicito («non disponibile in questo contesto»), non un `NameError` silenzioso
né una ricorsione infinita: non è stato ancora deciso se e come una funzione debba poter
richiamarne un'altra, e finché non lo è resta un errore chiaro invece di un comportamento a caso.

## 16. Generare un'onda (rampa/triangolo/quadra) su un tag, senza scrivere Python

T-69 fase D. Prima di questo, l'unico modo per avere un valore che si muove nel tempo era uno
script Python con un tag-contatore fatto a mano e una tabella trigonometrica scritta a dito
(`import math` è vietato in RestrictedPython) — vedi `demo-sim` nel template
`examples/templates/demo-items-web/project.yaml`. Un tag con `generator` fa la stessa cosa senza
script, senza stato da salvare e senza dipendere da quanto spesso qualcosa lo richiama.

### Configurarlo

Nella scheda **Variabili**, il pulsante **∿** accanto a ogni tag apre la riga del generatore:

```yaml
tags:
  - id: onda_test
    data_type: float
    generator:
      shape: ramp          # "ramp" | "triangle" | "square"
      period_ms: 2000       # un ciclo completo ogni 2 s
      min: 0.0
      max: 100.0
      enabled: true
```

- **ramp**: dente di sega, sale da `min` a `max` e riparte di scatto.
- **triangle**: sale da `min` a `max` a metà periodo, poi ridiscende a `min` a fine periodo.
- **square**: `min` per la prima metà del periodo, `max` per la seconda.

Il valore è **funzione pura del tempo** (`now_ms % period_ms`), ricalcolato ogni 100ms da un
supervisor dedicato indipendentemente da `period_ms` — un riavvio del runtime non sposta la fase
in modo percepibile, e due generatori con lo stesso `period_ms` restano sincroni fra loro.

### Cosa NON fare

- Un tag con `generator.enabled: true` è **calcolato**, come un tag con `expression`: una scrittura
  su di esso (API, pulsante, script) viene rifiutata. Per fermarlo, metti `enabled: false` o
  rimuovi il campo — non provare a scriverci sopra un valore fisso.
- `enabled` è un bool semplice in questa prima versione: non può dipendere da un altro tag
  (es. "genera solo se `modalita_auto` è vero"). Farlo dipendente da un tag è stato dichiarato
  fuori scope per questa fase — non è stato costruito.

---

## 17. Impostare l'immagine di boot del pannello

Un pannello Pixsys mostra un'immagine mentre parte. Da T-72 la disegni nell'IDE, insieme al progetto, e
il deploy la installa sul pannello. Non è una pagina che il pannello mostra: **nessun viewer la vede mai**.

1. **Disegnala.** Nel pannello sinistro, sezione **Immagini di boot** (🖼), premi «+ Nuova immagine di
   boot». Ogni progetto ne ha già una vuota. Si disegna come una pagina, ma la palette ha solo gli oggetti
   statici — rettangolo, ellisse, linea, tubo, testo, immagine, simbolo: gli altri (trend, tabelle, pulsanti)
   non finirebbero nel PNG. La risoluzione (nel pannello a destra) è quella del PNG: quella del tuo pannello,
   per esempio 1280×800.

   **Lo sfondo** (26-10-2026): nel pannello a destra, «Immagine di sfondo» carica un PNG che copre tutta
   l'immagine di boot, sotto gli oggetti, e finisce nel PNG insieme a loro. È lo stesso campo delle pagine
   normali — lì si chiama «dell'area attiva», perché lì c'è una cornice e qui no.
2. **Abilitala.** Una sola per progetto: il radio ⭐ nell'elenco, oppure «Immagine di boot abilitata» nel
   pannello della pagina. Senza nessuna abilitata il deploy **non tocca** l'immagine del dispositivo.
3. **Salva.** Il PNG nasce nel browser al salvataggio (Ctrl+S) e finisce in `boot/<nome>.png`. Nel pannello
   della pagina vedi l'anteprima del PNG che c'è sul server; «Rigenera PNG» lo rifà subito, «Scarica PNG» lo
   dà com'è. Se compare «PNG non aggiornato», il salvataggio è riuscito ma il PNG no: il messaggio dice perché.
   I font sono quelli del browser con cui salvi.
4. **Deploy.** Il runtime pubblica il PNG e lo passa al launcher Pixsys via D-Bus, da dentro il container. **L'immagine
   compare al prossimo avvio del pannello**, non subito: il launcher legge la configurazione quando parte.
5. **Controlla.** Configurazione → Istanza → Device → Connessione, dopo la connessione, riga «Immagine di boot»: *installata il …*,
   *non supportata su questo dispositivo*, *errore: …*, *in attesa*, o *immagine di fabbrica ripristinata*.
   È scritta dal dispositivo, quindi arriva qualche secondo dopo il deploy.

**Un formato per tutte le pagine.** La prima volta che imposti misure o sfondo su una pagina — sinottica o di
boot — diventano il *formato predefinito* del progetto: le pagine nuove nascono così, e quelle che non hanno
ancora un valore proprio lo prendono. Si cambia a mano in Impostazioni pagine, dove «Applica alle pagine senza
formato proprio» lo riscrive su richiesta.

**Funziona solo** sui pannelli con il launcher Pixsys (PixsysOS ≥ 2.1) e **solo nel deploy a container**: il
percorso `deploy/yocto/` non ha il canale. I dispositivi già installati lo ricevono aggiornando il container
(Configurazione → Istanza → Device → Installazione → «Aggiorna»).

**Togliere l'immagine** (tornare a quella di fabbrica): Configurazione → Istanza → Device → Connessione, dopo la connessione, riga
«Immagine di boot» → **«Ripristina l'immagine di fabbrica»** (serve un account Admin sul dispositivo). Vale al
prossimo avvio del pannello e **resta anche ai riavvii successivi**; il prossimo deploy di un progetto con una pagina di
boot abilitata la sostituisce di nuovo. Dal dispositivo stesso, se l'IDE non c'è:

```sh
busctl --system call net.pixsys.Config1 /net/pixsys/Config1/Launcher net.pixsys.Config1.Launcher ResetBackgroundImage
```

**Una trappola da conoscere.** Sul WP630/TC620 l'utente `user` non può scrivere in `/run/media`, dove il launcher
si aspetterebbe il file: si passa un percorso *assoluto*, che funziona per un difetto del launcher
(`PathBuf::push`), non per una funzione documentata. La riga «Immagine di boot» lo dice («percorso assoluto»).
Se Pixsys corregge il launcher, l'installazione smette di funzionare e lo stato diventa *errore*.

Dettagli e misure: `docs/archive/` → piano dell'immagine di boot; prove sul dispositivo in `docs/TEST_SETUPS.md`.

---

## 18. Dove stanno le password

**In `secrets.yaml`, dentro la cartella del progetto, permessi `0600`.** Non in `project.yaml`: lì fino al
22-09-2026 ci stavano in chiaro, e da lì finivano nei backup, nell'export condiviso e nei commit git.

I campi che ci vivono sono sette, con una chiave stabile per **id** (non per posizione: l'ordine delle sorgenti
cambia, l'id no):

| Chiave in `secrets.yaml` | Dov'è nell'IDE |
|---|---|
| `notifications.telegram.bot_token` | Configurazione → Progetto → Notifiche → Telegram |
| `notifications.smtp.password` | Configurazione → Progetto → Notifiche → SMTP |
| `sources.<id>.password` | sorgente MQTT |
| `sources.<id>.token` | sorgente HomeAssistant |
| `sources.<id>.auth_password` | sorgente OPC-UA client, autenticazione utente/password |
| `datastores.<id>.password` | datastore Postgres |
| `datastores.<id>.connection_string` | datastore ODBC (può contenere `PWD=`) |
| `ldap.bind_password` | Configurazione → Utenti → Dominio (LDAP), la password dell'account di servizio (22-11-2026) |

### Quello che si vede nell'IDE

Un campo già impostato si mostra come `********`. **Lasciarlo com'è** vuol dire «non toccare»: il runtime
rimette il valore vero prima di scrivere. Per cambiarlo si scrive il valore nuovo sopra al segnaposto; per
toglierlo si svuota il campo. Vale anche per la stringa di connessione ODBC, che è mascherata **intera** perché
la password ce l'ha dentro: per cambiarla la si riscrive tutta.

### Dove viaggia e dove no

| | `secrets.yaml` |
|---|---|
| Deploy dall'IDE al dispositivo | **incluso** — un dispositivo senza credenziali non si collega a niente. Se lo zip non lo porta, il dispositivo **tiene il suo** |
| Backup (automatico e manuale), ripristino | incluso |
| Duplica progetto | incluso |
| Export `.sws` da condividere | **escluso**, a meno della casella «Includi i segreti» nel menu ☰ (spenta di default) |
| Import `.sws` | scritto solo se il bundle lo porta **e** la casella è accesa |
| Git (`init`, `commit`) | **escluso**: `secrets.yaml` è in `.gitignore`, e se era già tracciato il commit successivo lo toglie dall'indice |
| Template | nessun segreto, e una guardia lo verifica |

### Un progetto vecchio, con le password ancora in `project.yaml`

Si migra **da solo** alla prima apertura: il runtime fa un backup dell'intera cartella *prima* di toccare
qualunque cosa, sposta i valori in `secrets.yaml` e scrive una riga di audit. Se il backup non riesce, la
migrazione non parte.

**Quello che era già uscito resta fuori**: i backup vecchi, gli export già consegnati e i commit git già fatti
contengono ancora le credenziali in chiaro, e non si riscrive la storia per ripulirli. L'unico rimedio vero è
**ruotare** quelle credenziali — cambiare il token del bot, la password SMTP, quella del broker.

### Quello che non sta in `secrets.yaml`

- **Chiavi dell'IA e del traduttore**: nella cartella di configurazione del runtime, non del progetto (`0600`).
- **Password degli utenti**: in `users.yaml`, come hash Argon2id — non sono recuperabili, nemmeno dal runtime.
- **Chiave privata TLS** (`tls.key`): nella cartella di configurazione, `0600` dal 22-09-2026; una chiave più
  vecchia viene stretta al primo avvio.
- **`opcua-pki/`**: la chiave privata del client OPC-UA viaggia come sempre, dentro la cartella del progetto.

### La chiave degli account: `chiave_segreti`

Accanto al database degli account (`identita.db`, nell'IDE e sul gateway del cloud) c'è un file, **`chiave_segreti`**:
32 byte casuali creati da SWS al primo uso, permessi `0600`. Non è una chiave che si sceglie o si cambia: è la
chiave con cui il database cifra due cose degli account, perché sul disco non stiano in chiaro:

- le **chiavi IA** che ognuno mette nel suo profilo (menu 👤 → «Le mie chiavi IA»);
- il **segreto dell'autenticazione a due fattori** (dal 22-11-2026), quello che l'app del telefono ha letto dal QR.

Cambiare o togliere le proprie chiavi IA non tocca questo file, né la 2FA.

**Il backup del cloud la lascia fuori apposta** (`deploy/vps/backup-dati.sh`): chi avesse in mano un backup non deve
avere insieme il database e la chiave per leggerlo. Il prezzo arriva solo il giorno di un ripristino senza il file:

- le chiavi IA dei profili non si leggono più, e ognuno le riscrive;
- **i codici dell'app di autenticazione non vengono più accettati**. Si entra con un **codice di recupero** (quelli
  non sono cifrati, sono salvati come impronta), oppure l'amministratore azzera la 2FA dalla console (Persone →
  «Azzera l'autenticazione a due fattori») e la persona la riattiva.

Per non arrivarci: **salva una copia di `chiave_segreti` in un posto diverso dal backup** (non sullo stesso VPS, non
nella stessa cartella dei backup), e al ripristino rimettila accanto a `identita.db` prima di avviare il gateway.
Sul VPS il file sta in `~/sws-vps/gateway-config/chiave_segreti`; nell'IDE locale nella cartella di configurazione
(`.run-editor/config/` con gli script di sviluppo). La copia va fatta una volta sola: il file non cambia, a meno che
qualcuno non lo cancelli.

```bash
# sul VPS, una volta: la copia finisce sul tuo PC, non sul VPS
scp <vps>:sws-vps/gateway-config/chiave_segreti ~/al-sicuro/sws-chiave_segreti
```

### Verificare che sia tutto a posto

```bash
./scripts/check_segreti.sh      # tabella sola, niente token nei log, template puliti
ls -l ~/sws_projects/<progetto>/secrets.yaml    # deve essere -rw-------
grep -E 'bot_token|password|token' ~/sws_projects/<progetto>/project.yaml   # non deve trovare valori
```

---

## 19. Dare un nome a un'immagine di prova: dev, rc e release

> **Dal 22-11-2026 i livelli sono tre** (piano
> [`docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md`](plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md)).
> Il maintainer: «le rc dovrebbero essere finalizzate alla release, quindi solo bugfix, noi ora le usiamo come dev».
> Fino alla 2.26.0-rc.26 ogni prova era una `-rc`; da qui le rc tornano a essere quello che dice il nome.
> **La versione sta nel file `VERSION`** (parte 1 del piano, 22-11-2026): `scripts/versione.sh --imposta <versione>`
> la scrive lì e nei file che la seguono (`package.json` per intero, i tre `Cargo.toml` col solo numero della
> release), e il runtime la legge all'avvio da `SWS_VERSION`. Una dev o una rc nuova non ricompila il Rust per il
> numero: lo ricompila solo se il Rust è cambiato. Le build si fanno con **`scripts/build_dev.sh`** e **`scripts/build_rc.sh`**
> (parte 2): vedi «Le build» qui sotto.

Un'immagine di prova porta una **versione di prova**, così la riconosci sul pannello (Configurazione → Istanza →
Device → Stato), nella lista dei dispositivi e nel nome dell'archivio in `dist/`. Senza, si chiamerebbe come l'ultima
release e non sapresti quale delle due gira.

| livello | forma | a cosa serve | dove nasce |
|---|---|---|---|
| **dev** | `2.27.0-dev.N` | il lavoro di tutti i giorni, le funzioni nuove | `main` |
| **rc** | `2.26.0-rc.N` | **solo** correzioni e prestazioni verso la release; è la versione che si collauda | `release/X.Y` |
| **release** | `2.26.0` | quella che va ai clienti | `release/X.Y` |

In semver una pre-release si ordina **prima** della release, e `dev` prima di `rc`: `2.27.0-dev.9` < `2.27.0-rc.1` <
`2.27.0`. Un numero di patch più alto (`2.12.2-rc.1`) si ordinerebbe invece dopo `2.12.0`.

### Il ramo di release

Quando una release entra in stabilizzazione si apre `release/X.Y` dal punto in cui è `main` (la 2.26 il 22-11-2026, dalla
rc.26), e `main` passa alla `X.(Y+1).0-dev.0`. (La 2.26 poi non è mai uscita: il 24-11-2026 il maintainer l'ha chiusa
alla rc.30 senza versione ufficiale, il ramo è stato eliminato e il suo lavoro esce con la 2.27.0. Se una release in
stabilizzazione si abbandona così: verificare che ogni correzione del ramo sia in `main`, spostare la sua sezione del
`CHANGELOG.md` sotto `[Unreleased]` e il suo blocco di `NOVITA.yaml` in quello della versione dopo, eliminare il ramo.)
Da lì:

- una **correzione** si fa su un ramo `fix/…` **da `release/X.Y`**, si squasha in `release/X.Y`, poi si riporta in
  `main` con `git cherry-pick <commit>`; il messaggio del riporto dice da dove viene;
- una **funzione nuova** va solo in `main`, come dev;
- nel `CHANGELOG.md` di `main` la release in stabilizzazione ha la sua sezione, `## [X.Y.0] — in stabilizzazione`:
  `check_release_coerente.sh` la accetta senza tag finché esiste il ramo `release/X.Y`;
- in `NOVITA.yaml` il blocco della release in stabilizzazione non ha limite di voci finché non ha il suo tag (`novita.py`
  legge i tag): la sintesi in 15 si fa col maintainer prima della release;
- alla release: tag `X.Y.0` su `release/X.Y`, la sezione e il blocco riportati in `main`, il ramo si elimina dopo il
  riporto.

### Le build

| | `scripts/build_dev.sh` | `scripts/build_rc.sh` |
|---|---|---|
| versione | `X.Y.Z-dev.N`, da `main` | `X.Y.Z-rc.N` o `X.Y.Z`, da `release/X.Y` |
| profilo Rust | `dev-image`: niente LTO, 16 unità, incrementale, tutti i core | `release`: thin LTO, un'unità — quello che gira sul PX30 |
| cosa costruisce | amd64; `--arm64`, `--tiny-ty`, `--tutte` a richiesta | arm64, amd64 e Tiny TY |
| archivi in `dist/` | solo con `--save` | sì (`--no-save` per no) |
| tag mobili col `--push` | `dev-<arch>` | `rc-<arch>` (e `latest-<arch>` per una release), più `dev-<arch>` se è la versione più alta |

In comune:
- **la SPA e il controllo delle patch vendorizzate una volta sola**, poi le gambe, ognuna col suo log in
  `tmp/build-<versione>-<gamba>.log`, e i tempi alla fine;
- **le gambe vanno una alla volta** (dal 06-12-2026): in parallelo hanno esaurito due volte la RAM di `ufficio`, e il
  06-12 l'OOM killer ha ucciso VS Code. Con 4 core il parallelo fa risparmiare poco. `--parallelo` le lancia insieme;
- **ogni container di build ha un limite di memoria**, 10 GB swap compreso: se la RAM finisce, cade la build e non il
  desktop, e il riepilogo lo dice. `SWS_BUILD_MEMORIA=14g` lo alza, `SWS_BUILD_MEMORIA=0` lo toglie (piano
  [`docs/archive/2026-12-06-build-una-gamba-alla-volta.md`](archive/2026-12-06-build-una-gamba-alla-volta.md));
- **il Rust si ricompila solo se è cambiato**: l'impronta di `sws-runtime/` (e del builder, e del profilo) dell'ultima
  build riuscita sta in `target-container-*/.impronta-<profilo>`. Siccome la versione non è più nel binario, una dev o
  una rc che cambia solo l'IDE costa la SPA e l'immagine. `SWS_FORZA_RUST=1` ricompila comunque;
- **col `--push`** il commit deve stare sul ramo giusto e portare il tag della versione; un tag mobile si sposta solo se
  la versione è la più alta del suo canale nel registry (`scripts/registro.py`): una rc della 2.26 costruita dopo una
  dev della 2.27 sposta `rc-*` ma non `dev-*`. Per una dev da un ramo ancora da collaudare: `SWS_BUILD_FUORI_RAMO=1`;
- i builder hanno rustc fissato (1.100.0) e le basi Ubuntu per digest; lo stadio `sysroot` ha un nome, così la
  pulizia non lo toglie. Si aggiornano a mano, tutti insieme, quando si decide.

### I passi di una rc o di una dev

1. Scegli N: `git tag -l '2.26.0-rc.*'` mostra quelle già usate, e si prende la successiva.
2. `scripts/versione.sh --imposta 2.26.0-rc.N` (o `2.27.0-dev.N`): scrive `VERSION`, `package.json` e — se cambia il
   numero della release — i tre `Cargo.toml`; in quel caso `cargo check` per aggiornare `Cargo.lock`.
   `scripts/versione.sh --controlla` dice se i file sono d'accordo (lo fanno anche `check_release_coerente.sh` e
   `session_start.sh`).
3. Commit sul ramo giusto (`chore(rc): 2.26.0-rc.N` su `release/2.26`, `chore(dev): 2.27.0-dev.N` su `main`), **tag con
   lo stesso nome**, e push di tutti e due quando il maintainer lo dice. Il tag è obbligatorio:
   `check_release_coerente.sh` rifiuta un tag di versione che esiste solo sulla tua macchina.
4. `./scripts/build_rc.sh` (una rc) o `./scripts/build_dev.sh` (una dev), con `--push` per pubblicare:
   - **con `--push`** l'immagine va su ghcr.io e sposta il tag mobile del suo canale (**`rc-arm64`** per una rc): i
     pannelli installati su quel canale la vedono in Configurazione → Istanza → Device → Connessione →
     «Aggiornamento del runtime» e si aggiornano con «Aggiorna ora»;
   - **senza `--push`** esce solo l'archivio `dist/sws-runtime-<versione>-aarch64-image.tar.gz`.
5. Per un pannello installato da archivio: Configurazione → Istanza → Device → Installazione, passo «Immagine»
   → **Archivio locale** (§10 e §12).

### Il CHANGELOG

Una versione `-rc` o `-dev` **non** ha una sezione sua: il lavoro che contiene resta sotto `[Unreleased]` (in `main`) o
sotto la sezione «in stabilizzazione» (la release del suo ramo), e diventa la sezione della release vera quando la si
fa. `check_release_coerente.sh` lo sa, e per una `-rc` o una `-dev` non chiede la sezione.

### Alla release

**Prima di tutto, la scansione delle vulnerabilità note** (regola del 06-12-2026, in `CLAUDE.md`): lancia
`/cra-vulnerabilita <ultima rc>`. Se una falla ci tocca, la correzione esce in un'altra rc, e la release aspetta. Il
report va in `docs/sicurezza/vulnerabilita/`. Poi:

Si scrive la versione vera con `scripts/versione.sh --imposta 2.26.0` su `release/2.26`, la sezione «in stabilizzazione» prende la data,
e si tagga come sempre (§5). Il `--push` di una release sposta **`latest-arm64`** (canale stabile) **e `rc-arm64`**,
così il canale di prova non resta indietro. I tag `-rc` e `-dev` restano: dicono quale commit era dentro ogni immagine
di prova.

---

## 20. Aggiornare la configurazione del servizio (i quadlet) di un pannello

> 02-10-2026, piano [`docs/archive/2026-10-02-quadlet-che-viaggia.md`](archive/2026-10-02-quadlet-che-viaggia.md).

`podman auto-update` cambia l'**immagine**, non i quadlet (`~/.config/containers/systemd/sws-runtime.container`
e `sws-lvgl-viewer.container`): una riga nuova di un quadlet non arriva con l'aggiornamento. Da questa versione ogni
quadlet porta un numero nella `Description` (`[quadlet N]`), l'immagine porta i quadlet della sua versione in
`/usr/share/sws/quadlet/`, e il pannello confronta i due numeri.

### Sul pannello

- **IDE**: Configurazione → Istanza → Device → Connessione → riquadro **«Configurazione del servizio»**. Dice la
  versione installata e quella attesa; se è vecchia, **Aggiorna**. Il pannello si riavvia.
- **Schermo del pannello** (solo pannelli senza utenti, come l'avviso di aggiornamento): compare «Configurazione del
  servizio da aggiornare», con **Più tardi** / **Aggiorna**.
- **Prima di un aggiornamento**: se la versione nuova porta quadlet più recenti, fra gli avvisi di compatibilità c'è
  «dopo l'aggiornamento la configurazione del servizio va aggiornata» — il pannello si riavvierà due volte.

Come funziona: il runtime copia installer e template dell'immagine in `<dati>/config/quadlet-nuovo/` e avvia, sul bus
utente, un servizio transitorio `sws-quadlet-aggiorna-<ora>.service` che esegue
`install-container.sh --solo-unita`: riscrive **solo** i quadlet (immagine, cartella dati e rete li legge da quelli
installati), fa `daemon-reload` e riavvia runtime e viewer. Scrive solo nella home dell'utente, come l'installer.
L'esito («riuscito» / «non riuscito») lo misura il runtime che riparte. Il log del passaggio:
`journalctl --user -u 'sws-quadlet-aggiorna-*'` sul pannello.

Se il riquadro dice di **reinstallare**: il pannello è più vecchio del 27-09-2026 (niente bus utente) o non sa dove
sono i suoi dati sull'host — Istanza → Device → Installazione, come prima.

### Quando si cambia un quadlet (sviluppo)

1. Si alza `[quadlet N]` nella `Description` di **entrambi** i file in `deploy/container/` (stesso numero).
2. `./scripts/check_quadlet.sh --aggiorna` registra i nuovi hash in `tests/fixtures/quadlet-versioni.json`.
3. Senza il punto 1 `check_quadlet.sh` (in `check_static.sh`) è rosso: un quadlet cambiato con lo stesso numero è una
   riga che non arriverebbe mai ai pannelli.

---

## 21. Dopo un aggiornamento: confermare, rimandare, tornare alla versione precedente

> 03-10-2026, piano [`docs/archive/2026-10-03-pulizia-immagini-dopo-aggiornamento.md`](archive/2026-10-03-pulizia-immagini-dopo-aggiornamento.md).

Un aggiornamento lascia sul pannello **la versione di prima** e, da questa versione, **un'istantanea dei dati** presa
subito prima (config e progetti, storico compreso, senza `backups/` e log): così ci si può tornare. Finché
l'aggiornamento non è confermato, immagine e istantanea occupano spazio.

### La domanda

Dopo due minuti di vita della versione nuova compare la domanda — nell'IDE (**Istanza → Device → Connessione →
«Dopo l'aggiornamento»**) e, sui pannelli senza utenti, sullo schermo:

| Scelta | Cosa fa |
|---|---|
| **Conferma e pulisci** | toglie le immagini SWS vecchie (tiene quella che gira e la precedente) e l'istantanea |
| **Conferma dopo il prossimo riavvio** | la pulizia parte da sola al prossimo avvio riuscito: per chi vuole vedere il pannello ripartire una volta prima di fidarsi |
| **Più tardi** | la domanda torna al prossimo avvio |
| **Torna alla …** | ferma il pannello, rimette config e progetti dall'istantanea, riporta la versione di prima e riparte. **Quanto scritto dopo l'aggiornamento si perde** (storico compreso). Chiede conferma |

Dopo un ritorno, finestra e pilota automatico **non** reinstallano la versione scartata; «Aggiorna ora» sì, e la
toglie dalla lista nera. Se l'aggiornamento era partito da una versione che l'istantanea non la prendeva (prima della
2.12.0-rc.17), il ritorno riporta solo l'immagine, e lo dice.

### Da dove parte l'istantanea

- **Dal registro** (Aggiorna ora, finestra, pilota): la prende il runtime prima di avviare `podman auto-update`. Se lo
  spazio non basta (serve 1,5 × la sua dimensione), **l'aggiornamento non parte** e lo dice: si conferma il giro
  precedente o si libera spazio.
- **Da archivio** (Installazione dall'IDE, con il pannello collegato): la chiede l'IDE prima del deploy, e il log del
  deploy dice com'è andata. Con «installazione pulita» no: i dati li cancella apposta.

### Come funziona, e dove guardare

Lo fa `immagini.sh` (dentro l'immagine in `/usr/share/sws/quadlet/`), copiato in `<dati>/config/pulizia/` e lanciato
dal runtime come servizio transitorio dell'utente — niente SSH, niente file di sistema:

- `immagini.sh stato` registra l'immagine che gira in `<dati>/config/immagini.stato`; se è cambiata, quella di prima
  diventa la «precedente» (così si accorge di un aggiornamento da qualunque canale). Riassunto in `immagini.json`.
- `immagini.sh pulisci` / `ritorna`: l'esito in `immagini.json` e in `ritorno.json`.
- Il log: `journalctl --user -u 'sws-immagini-*'` sul pannello.
- Riconosce le immagini SWS dall'etichetta `org.opencontainers.image.source=https://github.com/soligolab/sws`, anche
  quelle rimaste senza nome; non tocca mai un'immagine usata da un container.

## 22. Aggiungere o correggere un dispositivo nel catalogo

Il catalogo dei dispositivi noti (Configurazione → Protocolli → un bus Modbus → «+ Dal catalogo…») è fatto di **file
JSON letti a ogni apertura**: si corregge un file e la volta dopo il catalogo è già cambiato, senza ricompilare né
riavviare.

**Dove stanno**
- Quelli del prodotto: nel repo `catalogo/dispositivi/<marca>/<modello>.json`; sul pannello
  `/var/sws/catalogo/dispositivi/` (dentro l'immagine: si cambiano con un aggiornamento).
- I tuoi: `<config>/catalogo-dispositivi/<marca>/<modello>.json` — sul pannello `/var/sws/config/catalogo-dispositivi/`
  (sopravvive agli aggiornamenti), con l'editor di sviluppo `.run-editor/config/catalogo-dispositivi/`. **Stesso nome di
  file = vince il tuo**: per correggere un modello del prodotto solo da te, copialo lì e modificalo. Nel catalogo
  compare con l'etichetta «tuo».

**Il formato**, in breve (esempio completo: `catalogo/dispositivi/pixsys/atr244.json` e `_atr.json`):

```json
{
  "id": "acme/x100",                         // = marca/nome del file
  "versione": 1,
  "marca": "Acme", "modello": "X100", "famiglia": "Regolatori",
  "descrizione": { "it": "…", "en": "…" },
  "immagine": "x100.jpg",                    // accanto al JSON, al massimo 100 KB
  "modbus": { "ordine": "cdab", "timeout_ms": 1000,
              "seriale": { "baud_rate": 19200, "parity": "N", "data_bits": 8, "stop_bits": 1 } },
  "includi": ["acme/_comuni"],               // frammenti condivisi: file che cominciano con _
  "registri": [
    { "nome": "pv", "indirizzo": 1000, "formato": "i16", "scala": 0.1, "unita": "°C",
      "accesso": "r", "gruppo": "processo", "descrizione": { "it": "…", "en": "…" } },
    { "nome": "stato", "indirizzo": 1004, "accesso": "r", "gruppo": "processo",
      "bit": [ { "bit": 0, "nome": "allarme1", "descrizione": { "it": "…", "en": "…" } } ] }
  ]
}
```

- `formato` è come si legge il registro (`i16`, `u16`, `i32`, `u32`, `f32`…; default `u16`); `scala` moltiplica (0.1
  per un decimale); il membro del tipo diventa `f32` se c'è una scala, altrimenti prende il formato (o `tipo`, se lo
  scrivi).
- `bit`: ogni bit della word diventa un membro vero/falso col suo nome.
- `accesso: "r"` = sola lettura (la scrittura è rifiutata).
- `gruppo` raccoglie i registri nelle spunte del catalogo; `"predefinito": false` lascia il gruppo non spuntato
  (serve per i registri di configurazione).
- `"history": true` (dal 18-12-2026) manda il gruppo nello **storico**. «Dal catalogo» accende lo storico delle sue
  foglie sulla variabile (`member_history`), non sul tipo: le altre variabili dello stesso tipo non cambiano. La
  chiave vale per il gruppo intero: `check_catalogo.sh` vuole lo stesso valore su tutti i suoi registri. Senza la
  chiave vale `false`.
- Un registro con lo stesso `nome` di uno incluso lo **sostituisce**: un modello corregge un frammento della famiglia.
- `modbus.trasporto` (dal 25-10-2026, **obbligatorio**): `"tcp"`, `"rtu"` o `"entrambi"`; con `rtu`/`entrambi` serve il
  blocco `seriale`, con `tcp` no. «Dal catalogo» offre il modello solo ai bus che lo raggiungono.
- **Il configuratore** (dal 25-10-2026): i registri del gruppo `"configurazione"` scrivibili diventano i parametri della
  sezione «Configurazione del modulo» del dispositivo. `"valori": {"0": {"it": "…", "en": "…"}, …}` ne fa una tendina;
  `"setup": false` lo toglie (indirizzo, baud, parità: cambiarli dal progetto spezzerebbe la comunicazione). Se il
  modulo ha un'area di scrittura «ritardata», `modbus.setup_ritardato: {"da": 2001, "a": 2100, "scostamento": 2000}`
  fa scrivere i parametri letti in `da..a` a `scostamento` più in là (gli MCM260X: 4001-4100 salva dopo 10 s).
- **La messa in servizio** (dal 17-12-2026, solo con `rtu`/`entrambi`): `modbus.messa_in_servizio` dice come si scrivono
  nel modulo indirizzo, baud e parità. Va nel file del modello: gli `includi` non lo portano. Esempio completo nel
  file `pixsys/2000-35-021.json`. Le chiavi:
  - `registri`: `{"indirizzo": "<nome>", "baud": "<nome>", "parita": "<nome>"}`. I nomi sono registri holding a 16
    bit, `rw`. Serve solo `indirizzo`.
  - `codifica_baud` (codice → bps) e `codifica_parita` (codice → `{"parity": "N", "stop_bits": 1}`; senza
    `stop_bits` vale 1). Le chiavi sono quelle di `valori` del registro.
  - `salva`: le scritture che salvano, in ordine (`{"registro": "comando", "valore": 49600}`).
  - `effetto`: `riaccensione`, `subito` o `automatico`. Dice quando il modulo usa i valori nuovi.
  - `identita` (facoltativa): `{"registro": "id_macchina", "valore": 7}`, la lettura che riconosce il modello. Il
    registro è un holding o un input.
  - `modi`: dove il modulo risponde in setup, `{"id", "unit_id", "seriale", "prima"}`. Il modo `{"id": "attuali"}` usa
    l'indirizzo del dispositivo e la seriale del bus in uso sul pannello (il progetto salvato, non la bozza).
  - `dopo`: l'istruzione per l'operatore dopo la scrittura. `prima` e `dopo` vogliono `it` ed `en`.
  - `dip` di un modo e `dip_dopo` (facoltative, dal 18-12-2026): la posizione dei dip switch, un valore per dip, il
    dip 1 per primo, 1 = ON. Esempio: `"dip": [1, 0]`. La finestra della messa in servizio disegna il banco dei dip in
    quella posizione: accanto al modo, nel passo «prima» e nel passo «dopo» (`dip_dopo`). Il modo «attuali» non ha
    `dip`. Da 1 a 12 dip, lo stesso numero in ogni elenco.
  - `dip_nomi` (facoltativa): il nome di ogni dip come è stampato sul modulo, per esempio `["Addr", "Baud"]`. Un nome
    per dip, al massimo 12 caratteri. Il disegno li scrive in verticale sopra il banco.
  - I valori scritti vengono sempre dal progetto: l'indirizzo del dispositivo, il baud e la parità del bus. Il
    controllo rifiuta le chiavi sconosciute, i nomi che non ci sono, i baud non standard e gli indirizzi fuori da 1-247.

**Prima di committare un file del prodotto**: `./scripts/check_catalogo.sh` (è anche in `check_static.sh`) controlla
JSON, include, formati, bit, nomi ripetuti, le due lingue e l'immagine. Un file tuo sbagliato non rompe niente: il
catalogo lo elenca in fondo con l'errore.

**Cosa succede aggiungendolo a un bus**: nasce un tipo `<marca>_<modello>` con tutti i registri (riusato dal secondo
dispositivo dello stesso modello), una variabile istanza (es. `atr244_3`) e un dispositivo del bus con una mappatura
per membro dei gruppi spuntati. Tipo e variabile si salvano subito; il dispositivo va salvato coi Protocolli.


## 23. Provare il gateway in locale, senza VPS

Il gateway (`sws-runtime --gateway`) mette ogni progetto in un container suo e lo serve sotto
`/p/<azienda>/<progetto>/`. Per vederlo funzionare non serve il VPS: basta podman sulla propria
macchina.

### Serve prima

Il socket di podman acceso — il gateway comanda i container di lì:

```sh
systemctl --user start podman.socket
podman info --format '{{.Host.Security.Rootless}}'   # atteso: true
```

E un'immagine del runtime con dentro il gateway. La si costruisce con
`./scripts/build_container_x86_64.sh` (senza `--push`): esce `localhost/sws-runtime:<versione>-amd64`.

### Il modo più corto: gateway come processo normale

Il gateway gira sulla macchina, i container dei progetti pubblicano una porta su `127.0.0.1` e il
gateway li raggiunge lì.

```sh
mkdir -p /tmp/gw/progetti /tmp/gw/config
cp -r .run-editor/projects/<un-progetto> /tmp/gw/progetti/impianto

./sws-runtime/target/debug/sws-runtime \
  --config /tmp/gw/config --projects-root /tmp/gw/progetti \
  --templates-root templates --catalog-root deploy/catalogo/dispositivi \
  --www sws-editor/dist --admin-port 8477 \
  --senza-autenticazione \
  --gateway --gateway-immagine localhost/sws-runtime:2.13.0-rc.1-amd64
```

Poi `http://127.0.0.1:8477/p/-/impianto/` nel browser. Il `-` è l'azienda implicita, cioè i
progetti che stanno nella radice e non in una cartella d'azienda.

> **Senza `tls.crt` nella cartella di configurazione il runtime parla HTTP in chiaro**, quindi
> `http://` e non `https://`. Sul VPS è la stessa cosa e va bene: il TLS lo termina Traefik.

### Il modo fedele: gateway dentro un container

È come sta sul VPS, e serve a scoprire i guai che il modo corto nasconde.

```sh
podman network create sws-prova
RAD=/tmp/gw/progetti        # lo STESSO percorso dentro e fuori, vedi sotto
podman run -d --name sws-gateway-prova --network sws-prova \
  -p 127.0.0.1:8479:7444 \
  -e XDG_RUNTIME_DIR=/run/sws \
  -v "$XDG_RUNTIME_DIR/podman/podman.sock:/run/sws/podman/podman.sock" \
  -v /tmp/gw/config:/var/sws/config \
  -v "$RAD:$RAD" \
  localhost/sws-runtime:2.13.0-rc.1-amd64 \
  --config /var/sws/config --projects-root "$RAD" \
  --templates-root /var/sws/templates --catalog-root /var/sws/catalogo/dispositivi \
  --www /var/sws/www --admin-port 7444 --senza-autenticazione \
  --gateway --gateway-immagine localhost/sws-runtime:2.13.0-rc.1-amd64 \
  --gateway-rete sws-prova
```

**Tre cose che fanno perdere mezz'ora se non si sanno.**

1. **Il socket non va montato in `/run/user/1000/`.** Dentro il container si è uid 0, quindi il
   programma cercherebbe `/run/user/0/podman/podman.sock`. Si monta dove si vuole e si dichiara
   `XDG_RUNTIME_DIR`.
2. **La radice dei progetti deve stare allo stesso percorso dentro e fuori.** Il gateway controlla
   che la cartella esista (controllo fatto *dentro*), poi passa quel percorso a podman come
   sorgente del bind mount del figlio, e podman lo risolve *fuori*. Con due percorsi diversi il
   controllo passa e il container del progetto parte vuoto.
3. **Il container del gateway deve girare come root al suo interno** — che fuori resta il proprio
   utente, non root della macchina. Un utente non privilegiato dentro finisce in un subuid che col
   proprietario del socket non c'entra nulla, e ogni chiamata a podman fallisce. L'immagine di SWS
   parte già da root, quindi non serve `--user 0`; serve saperlo se si prova con un'altra immagine.

### Cosa guardare

```sh
podman ps --format '{{.Names}} {{.Status}}'      # i figli si chiamano sws-p-<azienda>-<nome>
podman logs -f sws-gateway-prova
```

Un progetto si spegne da solo venti minuti dopo che l'ultima finestra si è chiusa
(`--gateway-fermo-minuti` per cambiarlo; con `1` la prova dura un minuto invece di venti).

### Pulizia

```sh
podman rm -f sws-gateway-prova
podman rm -f $(podman ps -aq --filter "name=^sws-p-")
podman network rm sws-prova
```

## 24. Collegare un pannello al cloud col tunnel

Un pannello in impianto sta dietro NAT: dal cloud non lo si raggiunge. È lui che chiama, una
volta, e tiene aperta quella chiamata; tutto quello che l'IDE gli chiede passa da lì dentro.

> **Prima fetta.** Oggi il pannello si dichiara a mano in un file sul gateway. L'abbinamento col
> codice mostrato sullo schermo del pannello è il passo dopo — vedi
> `docs/archive/2026-10-09-fase-6-tunnel-dei-pannelli.md`.

### 1. Dichiarare il pannello sul gateway

In `<config del gateway>/pannelli.yaml`, una voce per pannello:

```yaml
tc620-reparto-nord:
  token: un-token-lungo-almeno-sedici-caratteri
  azienda: acme          # la CARTELLA dell'azienda, la stessa di /p/<azienda>/…
```

**L'azienda non è un'etichetta: è chi può parlargli.** Un pannello governa l'impianto di un
cliente, e senza quel legame lo raggiungerebbe chiunque sia entrato nel gateway. Chi non è di
quell'azienda prende **404**, non 403, e non lo vede nemmeno nell'elenco: un 403 confermerebbe
che quel pannello esiste.

Il token si genera e non si inventa:

```sh
head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n'; echo
```

Vengono **scartati con un errore nei log** i pannelli col token più corto di 16 caratteri e
quelli senza azienda: un file con dentro `token: 1234` darebbe l'impressione di aver configurato
qualcosa, e «di nessuna azienda» finirebbe per voler dire «di tutte».

Il file si legge all'avvio, quindi: `systemctl --user restart sws-gateway`.

### 2. Accendere il tunnel sul pannello

Tre valori, e servono tutti e tre. **Sul pannello si danno come variabili d'ambiente**, non come
argomenti: `Exec=` nel quadlet sovrascrive il comando dell'immagine per intero, quindi
aggiungerci qualcosa vuol dire ricomporre a memoria tutta la riga di avvio — e dimenticarsi
`--www` significa una pagina bianca senza nessun indizio del perché.

**Installazione nuova** (è anche la prima installazione di un cliente, vedi §25):

```sh
./install-container.sh --pull ghcr.io/soligolab/sws-runtime:rc-arm64 \
  --tunnel       wss://tunnel.soligo.net/tunnel/v1 \
  --tunnel-nome  tc620-reparto-nord \
  --tunnel-token <il token>
```

**Pannello già installato**: nel suo `~/.config/containers/systemd/sws-runtime.container` le tre
righe ci sono già, commentate. Togliere i `#`, metterci i propri valori, e

```sh
chmod 600 ~/.config/containers/systemd/sws-runtime.container   # dentro c'è un segreto
systemctl --user daemon-reload && systemctl --user restart sws-runtime
```

**Con uno solo dei tre il processo non parte**, di proposito: un pannello che crede di essere
raggiungibile e non lo è si scopre il giorno che serve, e quel giorno di solito si è lontani.
L'installer rifiuta prima ancora di scrivere il file.

### 3. Verificare

Dal cloud:

```sh
curl -s https://sws.soligo.net/api/pannelli -H "Authorization: Bearer <token di sessione>"
#   ["tc620-reparto-nord"]
```

E il pannello stesso, attraverso il tunnel:

```sh
curl -s -o /dev/null -w "%{http_code}\n" \
  https://sws.soligo.net/dev/tc620-reparto-nord/health -H "Authorization: Bearer <token>"
#   200
```

**503 invece di 404** quando il pannello non è collegato: il pannello esiste, non c'è adesso.

### 4. Deploy

Nell'IDE: Configurazione → Istanza → Device → Connessione → «Connetti», con l'URL

```
https://sws.soligo.net/dev/tc620-reparto-nord
```

Da lì in poi è il deploy di sempre. Lo strato remoto non sa che esiste un tunnel: compone
`{base}/api/…` come ha sempre fatto, e `base` è quell'indirizzo.

### Cosa guardare quando non va

```sh
journalctl --user -u sws-gateway -f | grep tunnel     # sul gateway
journalctl -u sws-runtime -f        | grep tunnel     # sul pannello
```

Sul pannello, «tunnel non aperto: …» con l'attesa che raddoppia a ogni tentativo (da 2 a 60
secondi) vuol dire che il gateway non risponde o il token non torna. Il gateway non dice **mai**
se hai sbagliato il nome o il segreto: chi prova a indovinare non deve imparare niente da un
tentativo fallito.

## 25. Prima installazione su un pannello di un cliente, collegato al cloud

Il caso: un TC620 (o WP630) appena tolto dalla scatola, nessun SWS sopra, e lo si vuole collegare
a `sws.soligo.net` così che il progetto gli arrivi dal cloud senza aprire niente sul firewall del
cliente.

Due lati, e **l'ordine conta**: prima si dichiara il pannello sul gateway, poi lo si installa. Al
contrario il pannello chiamerebbe e si sentirebbe rispondere 401, riprovando ogni volta un po' più
tardi — funzionerebbe comunque quando il gateway viene sistemato, ma nel frattempo i log dicono
«non riconosciuto» e sembra un guasto.

### Lato cloud — chi amministra, una volta sola

```sh
# 1. un nome e un token per questo pannello
head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n'; echo

# 2. dichiararlo (sul VPS)
$EDITOR ~/sws-vps/gateway-config/pannelli.yaml
#   tc620-rossi-linea1:
#     token: <il token generato>
#     azienda: rossi            # la CARTELLA dell'azienda del cliente
chmod 600 ~/sws-vps/gateway-config/pannelli.yaml
systemctl --user restart sws-gateway
```

L'azienda **decide chi può parlargli**: chi non ne fa parte riceve 404 e non lo vede nemmeno
nell'elenco. Un pannello dichiarato senza azienda viene scartato all'avvio con un errore nei log,
perché «di nessuna azienda» finirebbe per voler dire «di tutte».

### Lato pannello — una volta sola, sul dispositivo

Serve podman (c'è già sui pannelli Pixsys) e la rete verso Internet. L'immagine è pubblica:
nessuna credenziale.

```sh
ssh user@<ip del pannello>

# L'installer sta DENTRO l'immagine, insieme ai quadlet che gli servono accanto:
# si estrae la cartella intera, non il solo script (con il solo script l'installer
# si ferma con «manca la unit quadlet …/sws-runtime.container» — visto sul TC620 il
# 10-10-2026, alla prima prova da Cockpit).
podman pull ghcr.io/soligolab/sws-runtime:rc-arm64
mkdir -p ~/sws-install && cd ~/sws-install
podman run --rm --entrypoint tar ghcr.io/soligolab/sws-runtime:rc-arm64 \
  -C /usr/share/sws/quadlet -cf - . | tar -xf -
#   immagini.sh  install-container.sh  sws-lvgl-viewer.container  sws-runtime.container

./install-container.sh --pull ghcr.io/soligolab/sws-runtime:rc-arm64 \
  --tunnel       wss://tunnel.soligo.net/tunnel/v1 \
  --tunnel-nome  tc620-rossi-linea1 \
  --tunnel-token <il token>
```

L'installer prepara `/data/user/sws/{config,projects,logs}`, scrive il quadlet, accende il linger
(senza cui un container rootless non riparte dopo il reboot) e avvia il servizio. Il token finisce
in una riga `Environment=` del quadlet, che viene messo a `600`.

### Verificare, dai due lati

Sul pannello:

```sh
journalctl --user -u sws-runtime -f | grep -i tunnel
#   atteso: "tunnel aperto"
```

Dal cloud, dopo aver fatto l'accesso su `sws.soligo.net`, la console mostra il pannello fra i
collegati. A mano:

```sh
curl -s https://sws.soligo.net/api/pannelli -H "Authorization: Bearer <token di sessione>"
#   ["tc620-rossi-linea1"]
```

### Mandargli il progetto

Nell'IDE su `sws.soligo.net`, aperto il progetto: Configurazione → Istanza → Device → Connessione
→ «Connetti», con

```
https://sws.soligo.net/dev/tc620-rossi-linea1
```

poi Deploy. Da lì in poi è il deploy di sempre: utenti, backup, database, aggiornamenti passano
tutti per la stessa strada.

### Su un pannello che SWS ce l'ha già

Lo stesso comando: l'installer riscrive il quadlet e riavvia, i dati in `/data/user/sws` non si
toccano. Per ripartire davvero da zero — ed è la cosa giusta quando si vuole *provare* la prima
installazione di un cliente:

```sh
./install-container.sh --uninstall --purge     # (!) cancella anche i progetti
```

### Quando non va

| sintomo | cosa guardare |
|---|---|
| il servizio non parte affatto | `journalctl --user -u sws-runtime -n 50`. «il tunnel vuole tutti e tre» = una delle tre variabili manca |
| «tunnel non aperto: … 401» | nome o token non combaciano con `pannelli.yaml`, o il gateway non è stato riavviato dopo averlo scritto |
| «tunnel non aperto» con attesa che cresce | il gateway non risponde: l'attesa raddoppia da 2 a 60 secondi e il pannello continua a provare, non serve fare niente quando torna su |
| il pannello non compare fra i collegati | sei di un'azienda diversa da quella dichiarata per quel pannello: l'elenco mostra solo i propri |
| 503 su `/dev/<nome>/…` | il pannello è dichiarato ma adesso non è collegato |


---

## 26. Far leggere il progetto a un assistente esterno (MCP)

**La domanda**: «posso far guardare il mio progetto a Claude da terminale, invece che dalla chat
dell'IDE?»

Sì, **in sola lettura**. Dal 22-10-2026 il runtime ha una modalità in cui, al posto dei server
HTTP, parla il protocollo MCP su stdio:

```bash
sws-runtime --mcp --project ~/sws_projects/mio-impianto
```

Da solo non fa niente di visibile: aspetta un client sullo standard input. Per collegarlo a
`claude`:

```bash
claude mcp add sws -- sws-runtime --mcp --project ~/sws_projects/mio-impianto
```

Da quel momento l'assistente può chiedere com'è fatto il progetto e rispondere a domande che
l'IDE non sa fare — «quali tag non sono usati da nessuna pagina?», «questa funzione Python passa
il controllo?», «quali oggetti usano un simbolo che non esiste più?».

### Cosa può fare, e cosa no

Gli strumenti sono **undici, e leggono tutti**:

| Strumento | Cosa dà |
|---|---|
| `elenca_pagine` | le pagine sinottiche: id, nome, misure, quanti oggetti |
| `leggi_pagina` | tutti gli oggetti di una pagina, come stanno su disco |
| `leggi_progetto` | tag, sorgenti, allarmi, funzioni, lingue — **password mascherate** |
| `elenca_tag` | i tag, con un filtro |
| `schema_oggetto`, `schema_sorgente`, `schema_tag` | com'è fatto ogni tipo: i campi che esistono davvero |
| `valida` | il validatore del progetto, lo stesso che gira al salvataggio |
| `leggi_script`, `schema_python` | gli script e cosa il motore Python mette a disposizione |
| `controlla_python` | compila un pezzo di codice senza eseguirlo |

**Nessuno scrive.** Per cambiare il progetto si passa dalla chat dell'IDE, dove ci sono il
confronto, Applica/Scarta e l'annullamento in un passo. Non è una limitazione tecnica: è che
fuori da quella finestra una proposta non ha nessuno che la guardi prima che arrivi sul disco.

### Due cose da sapere

- **Niente porte.** `--mcp` non apre nessun listener: si parla solo con chi lo ha avviato.
  Quindi non è un modo per esporre il progetto in rete, ed è voluto.
- **Un progetto alla volta**, quello di `--project` o quello attivo in `--projects-root` — lo
  stesso di qualunque altro avvio.

### Se il client non si collega

| Sintomo | Cosa guardare |
|---|---|
| il client si stacca subito | qualcosa ha stampato su stdout, che è il canale del protocollo. I log del runtime vanno su stderr da soli con `--mcp`; se hai aggiunto un `println!`, quello no |
| «strumento sconosciuto» su `proponi_modifica` | corretto: non è esposto, e la risposta lo dice |
| l'assistente non vede le password | corretto: `leggi_progetto` le maschera |

---

## 27. Comandare i servizi del pannello da SSH

**La domanda**: «ho fatto `systemctl --user restart sws-lvgl-viewer` sul pannello e mi risponde
`Failed to connect to bus: No medium found`».

**Perché succede.** I servizi di SWS sul pannello sono **unità utente**, non di sistema: girano
nell'utente `user` con il linger abilitato. `systemctl --user` parla al bus di quell'utente, che
vive in `/run/user/<uid>/bus` — e per trovarlo gli serve `XDG_RUNTIME_DIR`. Una sessione SSH quella
variabile **non la imposta**, quindi `systemctl` non sa dove bussare.

E passare da root non aiuta: `--user` da root punta al bus di **root**, che su un pannello non
c'è. È il caso in cui il comando sembra più potente e invece guarda nel posto sbagliato.

**La ricetta.** Sul pannello, come `user`:

```bash
XDG_RUNTIME_DIR=/run/user/$(id -u) systemctl --user restart sws-lvgl-viewer
```

Vale per qualunque comando: `status`, `stop`, `start`, `daemon-reload`. Da root, per agire
sull'utente giusto:

```bash
sudo -u user XDG_RUNTIME_DIR=/run/user/$(id -u user) systemctl --user status sws-runtime
```

E per i log, stessa storia:

```bash
XDG_RUNTIME_DIR=/run/user/$(id -u) journalctl --user -u sws-runtime -n 50
```

### Quando serve davvero

| Caso | Comando |
|---|---|
| Il viewer mostra un fotogramma congelato, o è rimasto qualcosa a schermo | `restart sws-lvgl-viewer` |
| Il runtime non risponde sulla 7443 | `status sws-runtime`, poi i log |
| Hai cambiato un quadlet a mano | `daemon-reload`, poi `restart` |

Se anche con la variabile non va, **un riavvio del pannello risolve sempre**: le unità utente
ripartono da sole col linger, che l'installer abilita e senza il quale si ferma.

### Nota

Un riavvio del solo viewer è innocuo: non ha `WantedBy=`, lo avvia il runtime quando il progetto
lo chiede, e il runtime continua a girare per conto suo.

---

## 28. Far girare OpenPLC sul pannello

**La domanda**: «posso usare il pannello anche come PLC?».

Sì, e **si installa solo se lo chiedi**: «non è detto che a tutti i clienti serva». Un pannello
che non lo chiede non lo ha nemmeno sul disco.

### Installarlo

Tre strade, una per ogni modo in cui si installa SWS:

| Dove sei | Cosa fai |
|---|---|
| **Pannello che ha già SWS**, collegato dall'IDE | Istanza → Device → Connessione → riquadro **«OpenPLC sul pannello»** → **Installa OpenPLC**. Niente SSH, SWS non si ferma: lo installa il pannello da sé, e il riquadro dice com'è andata |
| Installazione **dall'IDE via SSH** (scheda Installazione o schermata di benvenuto) | spunta **«Installa anche OpenPLC»** prima di installare |
| **Guida del cloud** (sws.soligo.net, il comando da copiare sul pannello) | spunta **«Installa anche OpenPLC»**: l'ultimo comando prende `--con-openplc` |

A mano, sul pannello: `./install-container.sh … --con-openplc` insieme a SWS, oppure
`./install-container.sh --solo-openplc` su un pannello che ha già SWS.

L'immagine di OpenPLC pesa **circa 1 GB**: l'installazione controlla lo spazio prima di
scaricarla e si ferma con un messaggio se non basta.

**Parte subito, vuoto**, e riparte da solo dopo un riavvio. Senza programma non comanda niente:
il programma lo carica l'Editor di OpenPLC, e da lì resta anche dopo un riavvio del pannello.

Com'è fatto, se serve saperlo: un container `openplc-runtime` creato una volta con
`--restart always`, che al boot avvia `podman-restart.service` dell'utente. **Non è un quadlet**:
un quadlet ricrea il container a ogni avvio, e OpenPLC tiene il programma caricato dentro il
container — lo perderebbe a ogni riavvio (provato sul WP630 il 30-10-2026). Utenti e segreti di
OpenPLC stanno in `/data/user/openplc`.

### Le porte, e perché non sono quelle standard

| Cosa | Standard | Sul pannello |
|---|---|---|
| API REST (l'Editor si collega qui) | 8443 | **8443** |
| Modbus TCP server | 502 | **1502** |
| S7 | 102 | **10102** |
| OPC-UA server | 4840 | **14840** |

Modbus e S7 sono rimappati perché **in podman rootless le porte sotto la 1024 non si pubblicano**,
e il sysctl che abbassa la soglia sul pannello non c'è: esiste solo sul VPS, per Traefik.
Abbassarlo vorrebbe dire cambiare la postura di sicurezza del dispositivo per un companion
opzionale.

La 8443 invece è libera davvero: dal 21-10-2026 SWS è sulla 7443 e 7444.

**Tutte e quattro ascoltano sulla rete del pannello** (decisione del maintainer, 30-10-2026): OpenPLC fa la
logica dell'impianto e parla coi dispositivi da sé, e l'Editor ci si collega dal PC. Dentro il container le porte
sono quelle standard, quindi un progetto dell'Editor coi valori di fabbrica funziona com'è; fuori Modbus e S7 sono
rimappate (sopra), e OPC-UA è 14840 per non litigare col server OPC-UA di SWS sulla 4840.

**Finché OpenPLC non ha utenti, il primo che si collega dalla rete crea l'amministratore.** Crealo subito
dall'Editor, appena installato.

### Leggere i tag del PLC da SWS

Nessun codice, solo configurazione: una sorgente **Modbus TCP** con host `127.0.0.1` e porta
`1502`. È il protocollo che SWS parla meglio — quattro aree, il numero di registri dedotto dal
tipo del tag, la scrittura sulla singola foglia.

### Dove sta la logica, e come si versiona

In **`<progetto>/openplc/`**, cioè dentro il progetto SWS. Da lì:

- **il git di progetto la prende da sé** (fa `git add -A`): zero configurazione;
- **viaggia col deploy**, col backup e con l'export, come i sinottici;
- e **l'Editor di OpenPLC la apre direttamente**, perché è una cartella normale:
  `~/sws_projects/<nome>/openplc/`.

Con l'IDE **nel cloud**, o con l'Editor di OpenPLC su un altro PC (Windows, il caso tipico),
l'Editor non raggiunge quei file. Per quel caso c'è il riquadro **Configurazione → Istanza →
Connessione → «Logica PLC del progetto»**, visibile anche senza pannello collegato:

- **Scarica (zip)** dà la cartella come `openplc.zip`, da scompattare e aprire con l'Editor;
- **Carica zip…** la rimette, **sostituendola** (i file che lo zip non porta vengono tolti), dopo
  una conferma. Va bene anche lo zip fatto comprimendo la cartella del progetto OpenPLC: la cartella
  in testa si toglie da sola. Al pannello arriva col deploy successivo.

Sotto ci sono due rotte, `GET` e `PUT /api/project/logica-plc`, con un tetto di 32 MiB.

### Quello che non c'è, e conviene sapere prima

| | |
|---|---|
| **Tempo reale** | Di fabbrica `sched_setscheduler` fallisce e il ciclo gira senza priorità realtime. Non è il rootless: è il limite RTPRIO di `user`, che è 0. Un drop-in di `user@1000.service` messo una volta da root lo alza, e il container avviato dal systemd dell'utente gira in SCHED_FIFO (provato su un PLX800 il 29-10-2026). Finché PixsysOS non lo mette nell'immagine, i passi sono in `docs/plans/semi/2026-11-10-openplc-finestra-credenziali-tempo-reale.md` |
| **L'aggiornamento** | È di chi usa OpenPLC: SWS non lo aggiorna. Per una versione nuova si cancella il container (`podman rm -f openplc-runtime`), si cambia l'immagine in `install-container.sh` e si reinstalla: utenti e segreti restano, **il programma va ricaricato** dall'Editor |
| **Due server OPC-UA** | Se accendi anche quello di SWS, uno dei due va spostato: sono tutti e due configurabili |
| **CODESYS** | Sui Pixsys c'è già, e già litiga con SWS per il browser. Due PLC sullo stesso dispositivo è una scelta di prodotto, non tecnica |

### Se qualcosa non va

| Sintomo | Cosa guardare |
|---|---|
| Il riquadro dice «non riuscito» | il motivo è scritto lì; per esteso, sul pannello, `cat /data/user/sws/config/openplc-esito.json` |
| Il container non parte | `podman logs openplc-runtime`; `podman ps -a` dice se esiste |
| Dopo un riavvio non riparte | `systemctl --user is-enabled podman-restart.service` deve dire `enabled` |
| SWS non legge i tag | la sorgente Modbus punta a 1502, non a 502 |

---

## 29. L'HTTPS sul pannello senza l'avviso del browser

*Riscritto il 26-10-2026. Fino a quel giorno questo capitolo spiegava come copiare la chiave del
certificato del dispositivo Pixsys con `sudo`. **Quella strada è stata ritirata**: chi sviluppa
PixsysOS ha detto che la chiave in `/mnt/protected/ssl` è già un errore e potrebbe sparire, e ha
indicato l'archivio del browser come la strada prevista.*

**Quando**: mai. Non c'è niente da fare a mano — il capitolo esiste per dire **come funziona** e
cosa guardare quando non funziona.

**Come funziona.** Il kiosk del pannello apre `https://127.0.0.1:7443`. Perché Chromium non
mostri «La connessione non è privata», il certificato del runtime viene importato nell'archivio
NSS dell'utente `user` come **peer fidato**:

```
certutil -A -d sql:$HOME/.pki/nssdb -n "SWS pannello" -t "P,," -i /data/user/sws/config/tls.crt
```

È `-t "P,,"` e non una CA di proposito: un peer fidato vale per sé stesso, una CA potrebbe firmare
qualunque nome. Sul disco non finisce niente capace di impersonare altri siti.

**Chi lo fa, e quando.** L'installatore la prima volta, e poi `sws-fiducia.path` — un'unità
`systemd --user` che sorveglia `config/tls.crt` e rilancia `fiducia-browser.sh` a **ogni** cambio:
«Genera self-signed», un certificato caricato a mano, «Rimuovi», e domani il rinnovo automatico.
Senza quel guardiano il pannello tornerebbe a mostrare l'avviso al primo certificato nuovo, senza
dire perché.

**Di conseguenza l'HTTPS è acceso di default** su ogni dispositivo che ce la fa: l'installatore
scrive `config/fiducia-browser` quando trova `certutil`, e il runtime al primo avvio genera il
certificato e parte già in HTTPS. Si guarda la **capacità**, non la marca: vale sui Pixsys e su
qualunque altro pannello con lo stesso Chromium.

**Quando non funziona**, in ordine di probabilità:

| Sintomo | Da guardare |
|---|---|
| Il pannello resta in chiaro | `cat /data/user/sws/config/fiducia-browser` — se non c'è, `certutil` manca sul dispositivo |
| HTTPS acceso ma lo schermo mostra l'avviso | `/data/user/sws/config/fiducia-browser.sh /data/user/sws/config --verifica`, che stampa l'archivio e cosa c'è dentro |
| L'avviso compare dopo aver cambiato certificato | `systemctl --user status sws-fiducia.path` — il guardiano non sta girando |
| Dopo l'importazione l'avviso resta | riavviare il kiosk. Se basta riavviare il solo kiosk o serva tutto il pannello **non è ancora misurato** |

**Cosa sopravvive a cosa**: `/home/user/.pki/nssdb` resta dopo un aggiornamento di PixsysOS. Si
perde solo col factory reset, e in quel caso si reinstalla tutto, SWS compreso.

**Chi si collega dalla rete** (IDE, viewer LVGL, un browser in LAN) non c'entra: per loro vale la
fiducia al primo contatto con l'impronta mostrata, come sempre.

---

## 30. Lavorare dal cloud su un impianto

*Dal 25-10-2026 (piano `docs/archive/2026-10-25-impianto-dal-dispositivo.md`).*

Dal cloud (sws.soligo.net) il progetto si modifica nel container sul VPS, ma **l'impianto lo tocca il
pannello**: il VPS non vede la rete di casa o di fabbrica.

1. Apri il progetto dal cloud.
2. Configurazione → Istanza → Device → «Cerca»: compaiono i pannelli abbinati e collegati della tua azienda.
   Scegli quello dell'impianto e premi «Connetti» con utente e password **del pannello** (quelli del progetto
   distribuito).
3. Da qui in poi:
   - **valori vivi e comandi** arrivano dal pannello;
   - **scoperte** (Sfoglia broker MQTT, sfoglia OPC-UA, Euromap, Home Assistant), certificati OPC-UA e prova del
     datastore **girano sul pannello**, con i segreti del progetto del cloud;
   - le **sorgenti** non partono nel container del cloud (nei suoi log non ci sono più timeout).
4. **Il pannello si ricorda**: URL, utente e password stanno nella cartella di configurazione persistente del
   progetto sul VPS (`<radice>/.sws-config/<azienda>/<progetto>/dispositivo.yaml`, 0600, fuori dal progetto:
   non finisce in git, nei backup né in un deploy). Riaprendo il progetto l'IDE si ricollega da solo.
5. «Disconnetti» lo **dimentica**: alla riapertura non si ricollega.

| Messaggio | Cosa vuol dire |
|---|---|
| «Nessun pannello collegato: le scoperte e le prove le fa il pannello…» | sei nel cloud senza pannello: passo 2 |
| «Il pannello ha una versione di SWS senza questa funzione: aggiornalo» | il pannello è precedente alla 2.21.0 |
| «Il pannello ha rifiutato le credenziali» | riconnettiti con un Admin del pannello |

---

## 31. Leggere un inverter fotovoltaico (chiavetta Solarman)

*Dalla 2.24.0 (piano `docs/archive/2026-11-01-inverter-solarman.md`).*

Molti inverter ibridi (Sofar, ZCS Azzurro, Deye, Solis…) si leggono attraverso la **chiavetta Wi-Fi Solarman**:
Modbus dentro un pacchetto proprio, sulla porta 8899. SWS lo parla come trasporto della sorgente Modbus TCP.

### Aggiungere l'inverter

1. Configurazione → Progetto → Protocolli → «+ Modbus TCP», indirizzo IP della chiavetta.
2. «Dal catalogo…» → il modello (oggi **ZCS Azzurro 1PH HYD3000–6000 ZSS** e **Sofar HYD 3000–6000-ES**, che
   sono lo stesso apparecchio). Su un bus nuovo il catalogo imposta da sé trasporto **Solarman V5**, porta 8899,
   pausa fra le richieste, tentativi e contatori di diagnostica.
3. Scrivi il **numero di serie della chiavetta** (sull'etichetta, o nella pagina web della chiavetta): senza, la
   chiavetta non risponde, e il validatore lo dice.
4. Il gruppo `main` sono i punti con i nomi del vocabolario canonico (`catalogo/canonico/inverter.json`):
   `pv_power`, `grid_power` (positivo = prelievo), `battery_power` (positivo = carica), `battery_soc`, le energie.
   `diagnostics` sono i punti grezzi del modello, da spuntare se servono.
5. Lo **storico** lo decide il catalogo (dal 18-12-2026): le foglie di `main` nascono con lo storico acceso, quelle
   di `diagnostics` spento. La finestra del catalogo scrive «· storico» accanto al gruppo. Il valore di una foglia si
   cambia nella sua riga del dispositivo o nella scheda Variabili. Una variabile creata prima del 18-12-2026 non
   cambia: lì l'interruttore sta sulla radice.

**Un client alla volta.** La chiavetta non regge due lettori: con Home Assistant (integrazione solarman) e SWS
insieme le risposte si mescolano e a volte la chiavetta si riavvia. Se Home Assistant deve continuare a vedere
l'inverter, legge da SWS: sorgente MQTT → sezione PUBBLICAZIONE, topic `inverter/<id>/state` con la variabile
`inverter.main` e la disponibilità `<sorgente>.disponibile` su `inverter/<id>/availability`.

**Le porte 8899 e 502 non si espongono a internet**, e i parametri di rete dell'inverter (CEI 0-21) e della
batteria **non si scrivono** da SWS: la mappa è in sola lettura.

### L'inverter di notte: l'assenza prevista

*Dalla 2.28.0-dev.53 (piano `docs/plans/2026-12-17-assenza-prevista-e-code-inverter.md`).*

Di notte molti inverter si spengono, e la chiavetta risponde senza l'inverter dietro. Senza un'altra regola il
registro scrive «il dispositivo non risponde», i tag diventano `Bad` e l'allarme di disponibilità scatta ogni sera.
L'**assenza prevista** dice al runtime che quel silenzio è normale.

1. Card della sorgente dell'inverter → sezione DISPONIBILITÀ → «Assenza prevista».
2. Scegli «In una fascia oraria» e scrivi «Dalle» e «Alle» (ora locale del pannello, per esempio `17:30` e `08:30`).
   Oppure scegli «Quando un tag lo dice» e un tag bool che dice «è notte» (vedi «Le stagioni»).
3. Salva. Di notte la card mostra la luna «a riposo», i tag tengono l'ultimo valore Incerto, e il registro tace.
4. L'allarme di disponibilità: «Crea l'allarme di disponibilità» lo prepara con l'inibizione su
   `<sorgente>.expected_absence`. Per un allarme che c'è già, premi «Aggiungi l'inibizione», poi salva gli Allarmi.

Se l'inverter risponde anche di notte (alcuni ibridi con la batteria restano accesi), a riposo tutto resta normale:
l'assenza prevista serve allora come tag «è notte» per gli allarmi. Su MQTT un valore Incerto esce col suo valore:
di notte Home Assistant vede l'ultimo valore dei contatori, non «sconosciuto».

**Le stagioni.** Una fascia fissa non segue il sole:

| Fascia | D'inverno | D'estate |
|---|---|---|
| Stretta (`20:00`–`06:00`) | finisce prima del risveglio (verso le 8): ogni mattina un avviso e i tag `Bad` per un'ora o più | va bene |
| Larga (`17:00`–`08:30`) | va bene | copre la mattina: un guasto vero dalle 5:30 alle 8:30 si vede solo alle 8:30 |

Scegli la fascia larga se un avviso finto ogni mattina d'inverno è peggio di un guasto visto tardi d'estate. Per
seguire il sole usa un tag: per esempio un sensore di luce, un'entità di Home Assistant (`sun.sun`) letta da una
sorgente Home Assistant e resa bool, o un tag scritto da uno script. Il runtime non calcola alba e tramonto. Con il
tag e la fascia insieme (blocco scritto a mano), la sorgente è a riposo quando vale uno dei due.

**Per «sempre a riposo»** (un inverter smontato per un mese) usa un tag costante vero, non `00:00`–`23:59`: la fascia
esclude «Alle», e alle 23:59 la sorgente non sarebbe a riposo.

### L'allarme «produzione nulla di giorno»

L'allarme di disponibilità dice che l'inverter non risponde. Non dice che l'inverter risponde e non produce (un
sezionatore aperto, un guasto delle stringhe). Per questo serve un secondo allarme, sulla potenza:

```yaml
alarms:
  - id: produzione-nulla
    tag: inverter.main.pv_power
    inhibit_tag: inverter_sorgente.expected_absence
    on_delay_s: 1800
    levels:
      - condition: { kind: below, threshold: 10 }
        severity: Warning
        message: "L'inverter non produce da 30 minuti"
```

- **`threshold: 10`** (W): sotto questa potenza l'impianto non produce. Con il cielo coperto un impianto produce
  comunque più di 10 W; con la neve sui pannelli no, ed è giusto che l'allarme lo dica.
- **`on_delay_s: 1800`**: 30 minuti. All'alba e al tramonto la potenza resta bassa per qualche minuto.
- **`inhibit_tag: <sorgente>.expected_absence`**: di notte l'allarme è soppresso. Un allarme attivo all'inizio del
  riposo torna normale senza conferma. Alla fine del riposo il ritardo riparte da zero, col primo valore buono: il
  valore Incerto della sera prima non fa scattare niente.
- Con la fascia larga d'estate, l'allarme comincia a contare alle 8:30. Con un tag che segue il sole conta prima.

Il manuale ha i dettagli: [Protocolli](manual/06_protocols.md#spegnere-tolleranza-e-assenza-prevista) e
[Allarmi](manual/07_alarms.md#inibizione-soppresso-per-progetto-dal-17-12-2026).

### Provare una mappa sul campo, senza progetto

```bash
cd sws-runtime && cargo run -p sws-plugin-modbus --example verifica_mappa -- \
    --catalogo ../catalogo/dispositivi/zcs/azzurro-hyd-zss.json \
    --host 192.168.1.29 --seriale 1786079474 [--diagnostica] [--giri 60 --ogni 10] \
    [--traccia pv_power,grid_power,battery_power]
```

Stampa ogni punto con valore, unità, parole grezze e «FUORI DAI LIMITI» quando un valore non è plausibile; con
`--giri` conta timeout e risposte rotte, con `--traccia` scrive una riga CSV per giro. Non si ricollega: per le
prove lunghe serve il runtime, che lo fa da sé.

### Un modello nuovo

Le «inverter definitions» dell'integrazione Home Assistant solarman descrivono decine di modelli. Non si riscrivono:

1. Copia la definizione `.yaml` del modello (controlla la **licenza** del progetto da cui la prendi).
2. Scrivi una **ricetta** in `scripts/inverter/ricette/` (modello: `sofar_hyd_es.yaml`): fonte e commit, per ogni
   punto il nome canonico, il gruppo, la scala nelle unità canoniche (kW → W), i limiti di plausibilità; `escludi`
   col perché per i punti sbagliati; `history_groups: [main]` per i gruppi che vanno nello storico.
3. `scripts/inverter/da_solarman.py <definizione> <ricetta> catalogo/dispositivi/<marca>/_<modello>.json`
4. Un file del modello che lo include, con la sezione `modbus` (trasporto, porta, blocchi) e
   `verifica: {stato: non_verificata}` finché non lo provi dal vivo.
5. `./scripts/check_catalogo.sh` controlla vocabolario, unità, blocchi, fonte e limiti.

### Quando qualcosa non va

| Sintomo | Causa |
|---|---|
| Tutti i punti Bad, «nessuna risposta» | numero di serie sbagliato, o un altro client sulla chiavetta |
| Un giro Bad ogni tanto, `diagnostics.timeouts` che sale | la chiavetta perde richieste; il runtime ne rimanda una e si riprende da solo |
| `diagnostics.implausible` che sale | un registro fuori dai limiti della mappa: valore Bad, non entra nello storico come buono |
| I contatori «di oggi» si azzerano a un'ora strana | l'orologio dell'inverter (per esempio rimasto all'ora legale): si regola dall'app dell'inverter |

## 32. Usare l'assistente IA con la propria chiave, senza metterla in ogni progetto

Nel cloud, chi lavora su più progetti può mettere la chiave del fornitore (Anthropic, Kimi, Mistral, e per gli sfondi OpenAI
o Black Forest Labs) **una volta, nel proprio account**, invece che in ognuno.

1. In alto a destra, il menu 👤 con il tuo nome → **Le mie chiavi IA**.
2. Scrivi la chiave del fornitore e premi **Salva**. Da quel momento si vedono solo le ultime quattro lettere.
3. **Prova la chiave** dice se funziona e quanti modelli offre il fornitore.
4. **Modello preferito**: un menù con i modelli del fornitore in ordine alfabetico. Vale dove il progetto non ne sceglie
   uno; «Predefinito del fornitore» lascia decidere a SWS.
5. Apri un progetto e usa l'assistente: se il progetto **non ha una chiave sua** per quel fornitore, usa la tua.

6. **Fornitore preferito** (in testa alla finestra, dal 17-11-2026): uno per il testo (Anthropic, Kimi, Mistral) e uno
   per le immagini (OpenAI, Black Forest Labs). Vale **solo se il progetto non ha scelto** il fornitore nello scopo: la
   scelta del progetto vince sempre, come per le chiavi. Se il fornitore preferito non ha una chiave, né tua né del
   progetto, si passa al successivo dell'ordine fisso. Nel menù IA del progetto la riga dell'assistente e quella degli
   sfondi dicono quando vale la tua preferenza.

Il modello si decide in quest'ordine: quello dello scopo nel progetto (Configurazione → IA → Scopi, anche lì da un
menù), poi quello preferito nel tuo account, poi il predefinito del fornitore.

La regola è una sola: **la chiave del progetto vince**, e la tua si usa dove il progetto non ne ha. In
Configurazione → IA → Fornitori e chiavi, sotto ogni fornitore, una riga dice quale usa quel progetto: «la chiave del
progetto», «la tua chiave» o «nessuna».

- **È tua, per tutti i progetti che apri.** Se un progetto di un cliente deve pagare lui il consumo, il progetto ha una
  chiave sua e la tua non viene toccata.
- **Non esce dal cloud.** La chiave sta cifrata nel database dell'identità (AES-256-GCM); il progetto la chiede al
  gateway all'apertura della chat, la tiene in memoria per quella sessione e non la scrive da nessuna parte. Un progetto
  può chiederla solo per chi sta lavorando in quel momento nel progetto.
- **Per toglierla**: stessa finestra, **Togli** e un secondo tocco per confermare. Vale dalla chat dopo.
- **Dopo un ripristino da backup** le chiavi cifrate ci sono ma non si leggono (la chiave-madre non è nella copia): la
  finestra lo dice e basta riscriverle.
- Sul pannello senza cloud non c'è un account: lì resta solo la chiave dell'istanza.

## 33. Usare un modello in casa (Ollama, vLLM, LM Studio, llama.cpp)

Dal 17-11-2026 l'assistente, il disegno dei simboli e la traduzione possono usare un modello che gira su un server
tuo, invece di un fornitore nel cloud. **I testi del progetto non escono verso terzi** e non si paga a token. Serve un
server che parli l'API di OpenAI (`/v1/chat/completions`): Ollama, vLLM, LM Studio, llama.cpp (`llama-server`) e
LocalAI lo fanno.

### Il server: due impostazioni che non si possono saltare

1. **Il contesto ad almeno 64k token.** Le istruzioni dell'assistente con i suoi strumenti pesano 25-40 mila token, e
   SWS tiene altri 8 mila per la risposta. Con meno, Ollama e LM Studio **tagliano in silenzio** l'inizio delle
   istruzioni e il modello risponde a caso; vLLM e llama.cpp rispondono con un errore. SWS controlla prima di mandare
   (su Ollama e LM Studio chiede al server quanto contesto ha caricato) e, se non basta, la richiesta non parte e la
   chat lo dice.
   - **Ollama**: `OLLAMA_CONTEXT_LENGTH=65536` nell'ambiente del servizio (senza, sotto i 24 GB di memoria video
     carica 4k). Con `OLLAMA_FLASH_ATTENTION=1` e `OLLAMA_KV_CACHE_TYPE=q8_0` il contesto lungo occupa la metà.
     Verifica: `ollama ps`, colonna CONTEXT.
   - **vLLM**: `--max-model-len 65536`.
   - **LM Studio**: la lunghezza del contesto si imposta quando si carica il modello (il default è 4096).
   - **llama.cpp**: `llama-server -c 65536`.
2. **Gli strumenti accesi.** L'assistente lavora chiamando strumenti.
   - **vLLM**: `--enable-auto-tool-choice --tool-call-parser <famiglia del modello>`.
   - **llama.cpp**: `--jinja` (attivo di default nelle versioni recenti).
   - **LM Studio**: un modello col supporto nativo degli strumenti (l'icona del martello).
   - **Ollama**: niente da fare, se il modello li sa usare (`ollama show <modello>` elenca `tools`).

Perché SWS lo raggiunga da un'altra macchina: Ollama con `OLLAMA_HOST=0.0.0.0:11434`, llama.cpp con
`--host 0.0.0.0`, e la porta aperta nel firewall **solo per la rete locale**.

Il modello: uno che sappia usare gli strumenti, e con le immagini se si vuole la foto della pagina. Il 17-11-2026, in
ufficio, `qwen3.5:9b` su Ollama (strumenti, immagini, 6,4 GB di memoria video con 64k di contesto).

### In SWS

IA → **Fornitori e chiavi** → **Modello in casa**:

1. **Indirizzo**, fino a `/v1`: `http://192.168.0.225:11434/v1` per Ollama, `:8000/v1` per vLLM, `:1234/v1` per LM
   Studio. Utente e password nell'indirizzo sono rifiutati: la chiave ha il suo campo.
2. **Chiave**, facoltativa: solo se il server la chiede (vLLM con `--api-key`, LM Studio con l'autenticazione accesa).
   Se cambi server senza scrivere una chiave, quella vecchia si cancella: non si manda la chiave di un server a un
   altro.
3. **Prova**: chiede al server l'elenco dei modelli e riempie il menù.
4. **Modello**, e la casella **«Il modello vede le immagini»**. Spenta, all'assistente non viene offerta la foto della
   pagina, e le immagini delle conversazioni vecchie gli arrivano come una riga di testo.
5. **Salva**. La chat lo usa dal messaggio successivo.

Poi in **Un modello per scopo** lo si sceglie per l'assistente, i simboli o la traduzione. Senza nessuna chiave dei
fornitori nel cloud, il modello in casa è anche l'ultimo dell'ordine fisso: configurato, si usa da solo.

### Quanto costa, e dove funziona

- **Sul pannello e nell'IDE locale** il modello in casa costa zero: la chat mostra i token e non la spesa, e non c'è un
  tetto che si possa raggiungere. Il limite di giri dell'assistente resta, e c'è il tasto Stop.
- **Nel cloud** si possono usare solo **indirizzi pubblici**: niente `localhost`, reti private o indirizzi della
  piattaforma, e niente redirect. Un server in casa tua, dal cloud, non si vede. Un indirizzo pubblico può essere un
  servizio a pagamento compatibile con OpenAI, quindi lì la spesa si conta come **stima** (`≈`, al prezzo di Opus per
  un modello che il listino non conosce) e il tetto di spesa resta acceso.
- **Non è nell'account**: il modello in casa è dell'installazione, non della persona.

## 34. Il pannello non risponde dalla rete locale: il firewall

Dal 26-11-2026. Pixsys OS 2.2.0 porta **firewalld** attivo. La sua zona `public` apre i servizi di Pixsys (ssh, http,
https, codesys…), non le porte di SWS. Il sintomo: dal PC il pannello non risponde su 7443 e 7444 («Nessun
instradamento per l'host», `curl` restituisce `000`), mentre ssh, ping e il cloud funzionano. Il cloud funziona perché
il tunnel è una connessione **uscente**.

### Dalla 2.28.0-dev.1 si sistema da solo

- **L'installazione** (`install-container.sh` e le installazioni native) apre 7443/tcp e 7444/tcp nella zona della
  scheda di rete, subito e in modo permanente.
- **Un pannello già installato** che si aggiorna dal registro apre le porte al primo avvio del runtime nuovo, **una
  volta sola**. Il segno sta in `config/firewall.json`. Se un admin le chiude dopo, restano chiuse.

### Le regole dall'IDE o dal pannello

Configurazione → Istanza → Device → **Firewall** (pannello collegato, utente Admin), oppure la sezione **Firewall** del
pannello di controllo, col PIN.

1. Ogni voce della zona è un interruttore, anche quelle del sistema. Una voce spenta resta in elenco e si riaccende.
2. Porte e regole si modificano con «Modifica». Servizi, porte e regole per sorgente si aggiungono coi pulsanti «+».
3. Le modifiche fanno una bozza. «Applica…» la riassume; è in rosso se tocca una porta di SWS o ssh.
4. «Applica ora» manda le modifiche. Il pannello le applica **solo per 60 s**.
5. Premi «Conferma» entro 60 s. Senza conferma il pannello torna com'era, anche se il collegamento si è perso.

Per lasciare la gestione (7444) solo alla rete dell'ufficio:

1. «+ Regola»: da `192.168.0.0/23`, porta `7444`, `tcp`, accetta.
2. Spegni la voce `7444/tcp`.
3. «Applica…», «Applica ora», poi «Conferma» da un PC di quella rete.

### A mano, da root

```bash
firewall-cmd --get-active-zones
firewall-cmd --permanent --zone=public --add-port=7443/tcp --add-port=7444/tcp
firewall-cmd --reload
```

Sul pannello l'utente `user` può già cambiare firewalld (polkit di Pixsys OS): l'installazione lo fa senza `sudo`. La
sonda dell'installazione lo dice nella riga «Firewall».

## 35. Una copia del progetto e il pannello

Dalla 2.28.0-dev.4. Ogni progetto ha un'**identità d'impianto** (`meta.plant_id` in `project.yaml`). Il deploy la usa
quando il pannello ha un progetto con un altro nome. Prima, quel deploy cancellava storico e utenti del pannello.

### Fare una copia

1. Apri il progetto nell'IDE.
2. Scegli **«Salva come»** e scrivi il nome nuovo.
3. Scegli una delle due voci:
   - **«Copia dello stesso impianto»** (predefinita): una copia di lavoro o di archivio. Tiene l'identità, lo storico e
     i backup.
   - **«Progetto nuovo (un altro impianto)»**: un'identità nuova, senza storico e senza backup.

Gli utenti si copiano in tutti e due i casi.

### Il deploy della copia

| Sul pannello c'è | Cosa fa il deploy |
|---|---|
| lo stesso impianto con un altro nome | rinomina il progetto del pannello e tiene storico, utenti e backup; non chiede niente |
| un altro impianto | chiede: «Tieni gli utenti del pannello» (storico e backup si cancellano) o «Cancella tutto» |
| un progetto senza identità (versione precedente) | chiede anche «È lo stesso impianto», che scrive l'identità nel progetto |

Un pannello di una versione precedente non sa rinominare il suo progetto. Per tenere storico o utenti, aggiorna prima
il pannello. «Cancella tutto» funziona anche lì.

### Un progetto vecchio, senza identità

Non serve fare niente. Il primo deploy con un nome diverso chiede una volta. Con «È lo stesso impianto» l'identità
entra nel progetto locale e viaggia coi deploy successivi.

### Un tag rinominato e il suo storico

1. Nella scheda Tags, usa **«Rinomina ovunque»**: lo storico passa al nome nuovo, subito nell'IDE e sul pannello al
   deploy successivo.
2. Un tag rinominato a mano nel YAML o con git compare fra i **tag orfani** della scheda Datastore. Premi
   **«Assegna a un tag…»** e scegli il tag nuovo.

Se il tag nuovo ha già dei campioni, i campioni si fondono. Alla stessa ora resta il campione del tag nuovo.

## 36. Aggiornare il sistema operativo dei pannelli (l'immagine base)

Dalla 2.28.0-dev.6. L'immagine del runtime ha due parti:
- l'**immagine base** `ghcr.io/soligolab/sws-base`: Ubuntu 24.04, i pacchetti di `apt-get` e RestrictedPython. Non
  contiene niente di SWS;
- **sopra**, i file di SWS: binari, pagine dell'IDE, template, font, quadlet.

La base è fissata al digest in `deploy/container/BASE`, una riga per architettura. Una build del runtime prende sempre
quella base, da qualunque macchina. Così un aggiornamento di SWS scarica solo i circa 100 MB dei file di SWS. Il
sistema (388 MB sull'arm64) si scarica solo quando la base cambia. Piano:
[l'immagine base del sistema](archive/2026-11-27-immagine-base-del-sistema.md).

### Quando si cambia la base

La base cambia solo quando lo decide il maintainer: un aggiornamento di sicurezza di Ubuntu, una libreria nuova o
cambiata. `./scripts/check_base.sh` dà un avviso quando la base ha più di 90 giorni. L'avviso non blocca niente.

### La procedura

1. Se serve un pacchetto nuovo, modifica `deploy/container/Containerfile.base.aarch64` e
   `Containerfile.base.x86_64`.
2. Scegli la versione: `AAAA.MM.N`, il mese in cui prendi i pacchetti e un contatore (`2026.12.1`).
3. Costruisci e pubblica le due basi:
   ```bash
   ./scripts/build_base.sh --version 2026.12.1 --all --push
   ```
   La base arm64 esegue `apt-get` sotto QEMU: alcuni minuti. Lo script rifiuta una versione che esiste già su ghcr.io.
4. Lo script stampa le due righe per `deploy/container/BASE`. Copiale nel file.
5. Esegui `./scripts/check_base.sh`.
6. Fai un commit dedicato, che contiene solo `BASE` e i `Containerfile.base.*`:
   ```bash
   git commit -s -m "chore(base): sws-base 2026.12.1 — <il motivo>"
   ```
7. La dev o la rc successiva parte dalla base nuova. Al primo aggiornamento i pannelli scaricano anche il sistema.

La storia del sistema dei pannelli: `git log --grep 'chore(base)'`.

### Cose da sapere

- **Le basi vecchie su ghcr.io non si cancellano.** Un'immagine del runtime di sei mesi fa deve ancora potersi
  scaricare, e la sua base con lei.
- **Una voce in `NOVITA.yaml`** solo se il cambio si vede (una libreria nuova, una correzione di sicurezza
  importante). Gli altri cambi vanno solo nel `CHANGELOG.md`.
- **Il pacchetto `sws-base` su ghcr.io** deve essere pubblico come `sws-runtime`, così una macchina di build nuova lo
  scarica anche prima del `podman login`. Si cambia nelle impostazioni del pacchetto su GitHub.
- **La versione della base** di un'immagine: l'etichetta `net.soligo.sws.base`, che `scripts/riepilogo_immagini.sh`
  stampa.
- **La prima base**, `2026.11.1`, non è stata costruita con `build_base.sh`. È fatta con
  `scripts/base_from_image.py` dagli strati del sistema della 2.28.0-dev.5, senza cambiarli: i pannelli li avevano
  già.

## 37. Eliminare un'azienda o un utente dal cloud

Dalla 2.28.0 (piano [console aziende](plans/2026-12-11-console-aziende-numeri-schede-cestino.md)). Solo
l'amministratore di piattaforma elimina. Niente si elimina subito: un'azienda o un utente va nel **cestino per 30
giorni**, e in quel tempo si ripristina.

### Un'azienda

1. Apri la console del cloud → **Companies** → l'azienda → scheda **Delete**.
2. Leggi cosa contiene: utenti, progetti, pannelli abbinati, progetti aperti.
3. Scegli dove vanno i progetti:
   - **nel cestino con l'azienda**: i pannelli restano abbinati per 30 giorni;
   - **in un'altra azienda**: i progetti e i pannelli abbinati passano là, e l'azienda vuota va nel cestino.
4. Scrivi il nome dell'azienda e premi il pulsante rosso.

L'azienda dell'installazione (implicita) non si elimina. Se un progetto ha lo stesso nome di uno dell'azienda di
destinazione, niente si sposta: rinomina il progetto e riprova.

### Un utente

1. Console → **People** → l'utente.
2. In fondo alla scheda, **Delete the user…**: la scheda dice quali aziende vanno nel cestino con lui (quelle in cui
   è l'unico utente).
3. Scrivi la mail dell'utente e premi il pulsante rosso.

L'utente si disattiva subito e perde le sessioni. Non puoi eliminare te stesso, né un amministratore di piattaforma:
togli prima quel ruolo.

### Ripristinare

Un'azienda o un utente nel cestino mostra «cestino · N gg» nell'elenco. Apri la scheda (per l'azienda, la scheda
**Delete**) e premi **Restore**. Un utente ripristinato riporta le aziende andate nel cestino con lui.

### Dopo 30 giorni

Il runtime controlla il cestino ogni ora. Un'azienda scaduta si elimina con la sua cartella dei progetti, lo storico,
gli abbinamenti dei pannelli e gli utenti registrati da sé che non hanno altre aziende. Un utente scaduto si elimina.
Il registro di audit tiene le righe `amministrazione.azienda_eliminata` e `amministrazione.utente_eliminato`.
