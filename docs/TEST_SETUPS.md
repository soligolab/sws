# SWS — Test setups

> Where the maintainer actually runs SWS while developing it. The list of physical devices
> changes between sessions; this doc records the *categories* of test environments and the
> conventions around using them. For up-to-date device addresses, ask the maintainer.

## 0. Le macchine — quale è quale (leggere per prima)

`session_start.sh` stampa `utente@hostname` in testa: questa tabella dice **dove sta** quella
macchina e **quali dispositivi raggiunge**. Serve perché i nomi ingannano, e il maintainer l'ha
detto così (09-10-2026): «quando dico che sono a lavoro, in ufficio, sono sul server **theobroma**
e ho accesso al **WP630**; a casa sono sul PC che si chiama **`ufficio`** — da cui l'ambiguità — e
ho il **TC620**». Il 25-09-2026 una sessione ha
creduto di essere «in ufficio» per il nome, e ha proposto di portare il lavoro «a casa» per provarlo
sul TC620 — che era raggiungibile dalla macchina stessa.

**Una sessione gira su una macchina; il maintainer può essere altrove** (in remoto su quella
macchina). Il luogo che conta per un collaudo è quello della macchina: è lei che deve raggiungere il
dispositivo.

| hostname | dove sta | utente, repo | raggiunge | note |
|---|---|---|---|---|
| `ufficio` | **casa** del maintainer (il suo ufficio privato) — vedi la regola qui sotto | `max_xxv`, `/home/max_xxv/sws` | **TC620** di casa (`tc620-a-p3-c6-07aff9.local`, 192.168.1.204 il 26-09) | è la macchina della sezione 1 |
| `theobroma` | **ufficio del lavoro** | `ut1`, `/home/ut1/sws` | **WP630** e i dispositivi Yocto della LAN ufficio | **Ripiego** dal 23-11-2026: lo sviluppo in ufficio si è spostato su `elitedesk`; theobroma resta pronta per il caso che serva (decisione del maintainer). Sezione 2. Il disco è quasi pieno per la build Yocto in `~/yocto`, che è voluta e non si tocca |
| `elitedesk` | **ufficio del lavoro**, sulla stessa LAN di theobroma (`192.168.0.202`) | `ut1`, `/home/ut1/sws` | gli stessi dispositivi di theobroma (WP630 verificato il 23-11-2026: ping 0,6 ms) | **La macchina principale in ufficio dal 23-11-2026** (trasferita da theobroma il 21-11). Più spazio su disco e il processore non conteso con la build Yocto, ma meno potente: si avvia **senza desktop grafico** (`multi-user.target`) e si usa da remoto. Clonata da GitHub con la chiave `id_ed25519_soligonet_sws` (in `~/.ssh/config` per `github.com`); Rust 1.94.1 (rustup), Node 22 e pnpm 9.15.0 (corepack) in `~/.local`. Con la stessa chiave entra nel VPS (alias `sws-vps`, dal 20-11-2026) |
| `ut1-HP-EliteBook-850-G6` | il **portatile del maintainer** (HP EliteBook 850 G6, Ubuntu 26.04, KDE Plasma), in wifi con IP statico `192.168.0.203` sulla LAN dell'ufficio | `ut1`, `/home/ut1/sws` | la LAN dell'ufficio quando è lì: è un portatile, si verifica ogni volta | **Macchina di sviluppo dal 25-11-2026**, preparata da elitedesk come elitedesk da theobroma. **Processore i7 a 8 core**: le build di dev e rc usano tutto il processore (maintainer, 26-11-2026). `build_dev.sh` lo fa già: cargo usa tutti i core e le gambe amd64 e arm64 vanno in parallelo. La prima build, la `2.28.0-dev.1`, ha chiesto 63 min perché costruiva da zero le immagini dei builder e la cache di cargo. Ospita anche il broker MQTT di prova (sezione 2). Ha **chiavi sue, solo per SWS** (decisione del maintainer): `id_ed25519_sws_github` per GitHub (deploy key di soligolab/sws) e `id_ed25519_sws_vps` per il VPS (alias `sws-vps`). Rust 1.94.1 (rustup), Node 22.23.5 e pnpm 9.15.0 (corepack) in `~/.local`. Il coperchio chiuso non sospende: Plasma con `LidAction=0` e logind con `HandleLidSwitch=ignore` (`/etc/systemd/logind.conf.d/50-sws-lid-ignore.conf`). Risparmio energetico del wifi spento (`/etc/NetworkManager/conf.d/zz-sws-wifi-powersave-off.conf`): il ping da elitedesk è passato da 1-112 ms a 1-6 ms. `tmp/` e `.run-editor/` copiati da elitedesk; i database SQLite col backup di SQLite, perché l'IDE era acceso. `instance_id` tolto dopo la copia e rigenerato al primo avvio: dà il client id MQTT, e due IDE con lo stesso id si buttano fuori a vicenda dal broker. Verificata il 25-11-2026: `cargo check`, `pnpm build`, `check_static` 58/58, `cargo test` 2251 passati, `vitest` 3040 passati. **Da casa** si raggiunge con ZeroTier, nella rete «Soligo.net external» (`b0b2da812f331b6f`, controller di casa): il portatile è `10.165.96.10`, con ruolo «dispositivo». Solo gli admin (il PC di casa, `10.165.96.2`) aprono connessioni verso di lui, solo SSH e ping. Su quell'indirizzo `sshd` accetta solo chiavi (`/etc/ssh/sshd_config.d/50-soligo-external.conf`). Non usare la rete «Soligo.net»: annuncia `192.168.1.0/24`, che è dentro la LAN dell'ufficio (`192.168.0.0/23`) |
| `frodo` | **offline** | `pixsys`, `/home/pixsys/sws` | — | Il server su cui il maintainer voleva spostarsi (piano del 31-08-2026, in archivio). **Non è recuperabile per ora**; lo ricostruirà in futuro. Finché è giù, non è una macchina SWS |
| `vps-5ea9b77b.vps.ovh.net` | **VPS OVH**, datacenter UE | `debian` | Internet; i pannelli lo raggiungono **loro**, con una connessione uscente (decisione 38) | **Non è una macchina di sviluppo**: ospita `sws.soligo.net` (IDE) e `tunnel.soligo.net` (pannelli). Preso il 06-10-2026 — vedi sotto |

### Il VPS di `sws.soligo.net` (dal 06-10-2026)

`debian@vps-5ea9b77b.vps.ovh.net`, preso per ospitare l'IDE come servizio. È una **VM KVM**, non un
LXC: podman annidato funziona senza i contorsionismi di un container non privilegiato, ed era la
ragione principale di quella scelta. Piano **VPS-1** (2 vCore, 4 GB, 40 GB NVMe), espandibile fino
al VPS-4; il dimensionamento e il perché stanno nella **decisione 39** del
[piano identità, utenti e istanze](archive/2026-09-18-identita-utenti-istanze.md).

**Vale la regola 5 di `CLAUDE.md`: non ci si entra in SSH senza chiedere.** Non è un dispositivo di
prova ma una macchina che un giorno sarà in servizio, quindi se mai la regola valeva, vale qui.

Quello che serve su quella macchina, e che **non** è ancora stato fatto (dalle decisioni 36, 38, 39):

- ✅ **DNS fatto il 06-10-2026**: `sws.soligo.net` (IDE) e `tunnel.soligo.net` (connessione dei
  pannelli) → **37.187.181.142**, su Cloudflare **con il proxy spento** su entrambi — decisione 41.
- **Let's Encrypt con la sfida HTTP-01**: la 80 è libera perché
  serve solo a reindirizzare, quindi la via semplice è disponibile;
- **Traefik** come porta di casa (80 e 443, certificati, instradamento per nome host) e **Portainer**
  per la GUI sui container — decisione 40. Dopo la decisione 38 il tunnel dei pannelli è HTTPS con
  WebSocket, quindi non serve instradamento TCP: basta un proxy HTTP. **Attenzione ai timeout di
  inattività**, che vanno allungati o tagliano il tunnel;
- **podman rootless** con gli intervalli subuid/subgid per l'utente di servizio: il gateway avvia un
  container per ogni progetto aperto;
- un **relay SMTP sulla 587**, con PTR, SPF e DKIM: sui VPS OVH la porta 25 in uscita è bloccata di
  default, e senza relay le email di verifica della registrazione non partono o finiscono nello spam;
- **non si compila lì**: una `target/` di questo workspace si mangia i 40 GB da sola. Build altrove,
  immagini su ghcr, il VPS fa `pull`. Serve quindi anche l'immagine **amd64** pubblicata, che oggi la
  CI costruisce solo come build di sviluppo (prerequisito della Fase 4 del piano del tronco cloud).

**La regola per sapere se si è a casa** (maintainer, 26-09-2026): la macchina si chiama `ufficio`
**e** il TC620 di casa risponde. Si verifica senza toccare il pannello — un ping, niente ssh
(`CLAUDE.md` regola 5):

```bash
[ "$(hostname)" = ufficio ] && ping -c1 -W2 tc620-a-p3-c6-07aff9.local >/dev/null 2>&1 && echo "a casa"
```

Se il nome è `ufficio` ma il TC620 non risponde, non concludere niente: chiedi.

Una macchina che non è in tabella va aggiunta la prima volta che una sessione ci gira, chiedendo al
maintainer dove sta e cosa raggiunge — non dedotto dal nome.

---

## Architettura porte (T-21)

Il runtime avvia **due server HTTPS** su porte distinte:

| Porta | Ruolo | SPA servita | Auth |
|-------|-------|-------------|------|
| **7443** | Viewer operatori | `dist/index.html` (RuntimeViewer, ~24 kB) | Optional (`optional_auth`): no token → Viewer anonimo |
| **7444** | Admin IDE | `dist/index-admin.html` (App completa, ~310 kB) | Required: token valido oppure 401 |

Il proxy Vite (`5173 → 7444`) permette lo sviluppo senza accettare il cert self-signed
dell'admin IDE. Il cert TLS è **persistente tra i restart** del runtime (T-21 fix):
basta accettarlo una volta per browser.

---

## 1. Casa — Ubuntu desktop con monitor (host `ufficio`)

Un singolo PC desktop Linux con schermo. È l'unico posto in cui il maintainer può vedere
`sws-kiosk` (GTK4 + WebKitGTK6) dal vivo su un display reale, senza Yocto/Wayland.

Cosa testare qui:
- `sws-kiosk` (finestra GTK locale).
- Runtime + IDE in modalità locale.
- Browser di sistema (Firefox/Chrome) per accettare i cert self-signed.

Dopo `./scripts/start_runtime.sh`:
- `https://localhost:7443` → Viewer operatori (accettare cert self-signed una volta)
- `https://localhost:7444` → IDE admin (accettare cert una volta)

Il cert TLS (`tls.crt`/`tls.key` in `.run/config/`) è persistente tra restart.

---

## 2. Ufficio del lavoro — dev server `theobroma`

**Il dev server del lavoro è `theobroma`**: `ut1@theobroma`, repo a `/home/ut1/sws`. Raggiunge il
**WP630** e i dispositivi Yocto della LAN ufficio. È qui che si sviluppa quando il maintainer dice
di «essere al lavoro».

> **Correzione del 09-10-2026.** Questa sezione diceva «dal 2026-08-31 il dev server è `frodo`», e
> dava `theobroma` per una via di ritorno su cui «non ci si costruisce più nulla». Era falso da
> tempo e ha portato fuori strada: il 09-10 una sessione ha proposto al maintainer di controllare
> se un deploy fosse partito da frodo, che **è offline e per ora non recuperabile** — lo
> ricostruirà in futuro. Il trasloco del 31-08 resta come referto in
> `docs/archive/2026-08-31-trasloco-frodo.md`, ma descrive una macchina che non c'è.

Il disco di `theobroma` è quasi pieno per la **build Yocto in `~/yocto`**, che è voluta: non è un
problema da indagare e non si tocca.

**Macchina headless** (nessun monitor diretto).

Flusso tipico:
1. `./scripts/start_runtime.sh` su questa macchina avvia:
   - runtime (7443 viewer + 7444 admin/IDE)
   - stampa la LAN IP del server
2. Il maintainer apre il browser sul **proprio PC**:

| URL | Cosa mostra | Cert |
|-----|-------------|------|
| `https://<server-ip>:7443` | Viewer operatori | self-signed, accettare una volta |
| `https://<server-ip>:7444` | IDE admin diretto | self-signed, accettare una volta |

Cosa NON si può testare qui:
- `sws-kiosk`: richiede un display GTK; questa macchina non ne ha. Per quello, vedi
  sezione 1 (casa) o 3 (Yocto + Wayland).

---

## 3. Ufficio — dispositivi Yocto (PX30, RK3399, RK3588)

Dispositivi industriali Rockchip in LAN ufficio. Deploy tramite **binario nativo Yocto**
(`docs/YOCTO_CROSSCOMPILE.md`); in alternativa il container podman, vedi
`docs/DEPLOY_CONTAINER_AARCH64.md` — che copre anche le board ARM64 generiche non-Yocto,
nella sua §«Percorso generico».

Layout su device:
```
/data/user/sws/
  sws-runtime              binario nativo aarch64
  sws-runtime-launch.sh    env loader + exec wrapper
  runtime.env              overrides per-device (admin password, ecc.)
  config/                  cert TLS (generati al primo avvio, persistenti)
  projects/                progetti operativi
  templates/               template bundled
  www/                     SPA dist (viewer 7443 + admin 7444)
  historian.db             SQLite
```

Porte su device:
```
https://<device-ip>:7443   → viewer operatori
https://<device-ip>:7444   → gestione remota: deploy, pull, backup, utenti,
                             datastore. **Nessun IDE**: dal 2026-09-02 i
                             dispositivi partono con `--no-admin`, quindi quella
                             porta non serve nessuna interfaccia e non permette
                             di modificare il progetto sul posto. Per
                             riaccendere l'IDE completo: `SWS_ENABLE_IDE=1`
                             nell'env del servizio + restart (installazione
                             nativa), oppure togliere `--no-admin` dall'`Exec=`
                             del quadlet (container).
```

Due modi di guardare la UI:
1. Browser remoto dal PC del maintainer (come per il dev server).
2. **Rendering Wayland diretto sul device** (caso d'uso reale del prodotto: SCADA su
   pannello industriale).

| Piattaforma | Note |
|-------------|------|
| PX30 | Reference hardware principale per il PoC. |
| RK3399 | Compatibile via stesso binario arm64. |
| RK3588 | Compatibile (più potente, utile per stress test). |

**Lista dei device fisicamente disponibili = volatile.** Cambia tra sessioni.
Prima di lanciare un test SSH, **chiedere sempre al maintainer** quale device usare e
a quale indirizzo.

### La LAN dell'ufficio è una `/23` — `192.168.0.x` e `192.168.1.x` sono la **stessa** rete

Netmask `255.255.254.0`: `theobroma` è `192.168.0.201/23` e il WP630 è `192.168.1.106`, e si
parlano senza passare da nessun router. Detto dal maintainer il 26-10-2026, e verificato.

Vale la pena saperlo perché due indirizzi che cominciano diversi **sembrano** due reti: quel
giorno avevo segnalato come rischio che il pannello non raggiungesse il broker di prova, e il
rischio non c'era.

### Accesso al WP630 di prova (riconfermato il 2026-10-26)

| | |
|---|---|
| Host | `wp630-a-p3-07a077.local` → **192.168.1.106** (ping da `theobroma`: 0,5 ms) |
| Utente | **`user@`** — è quello indicato dal maintainer il 26-10. `pixsys@` è sudoer ma è di prova (vedi la memoria «credenziali e privilegi») |
| Immagine in esecuzione | **2.24.1** (`rc-arm64`) con OpenPLC v4 e la porta 33333/udp, dal 03-11-2026 (`install-container.sh --pull … --con-openplc`); prima 2.23.4 dal 28-10 (il 26-10 era la 2.21.1, aggiornata da `sws.soligo.net` perché la 2.17 aveva il difetto della tastiera LVGL e dalla UI non si poteva) |
| LogicLab | **LLExec 3.2.49 in demo mode** dall'11-12-2026, senza `LLExec.key`: il PLC gira (nascono `LLSystemTask`, `LLBackgroundTas`, `LLScheduledTask`, `IOTimerHandler`) e il plugin SWS apre `@sws-llx-0`. Dalla 3.2.49 cambiano quattro file: `LLExec`, `tools/AlTracePrint`, `lib/LLXPlugin_EtherCAT.so`, `lib/LLXPlugin_Recipes.so` (le altre librerie e `webdata` sono identiche alla 3.2.46). La cartella prima dell'aggiornamento è in `/data/logiclab.pre-3.2.49-20261211`, quella originale del PLX800 in `/data/logiclab.orig-20261209`. `logiclab.service` è **abilitato** dall'11-12-2026 (`plc.target`, che `pixsys-launcher` avvia al boot): LogicLab parte da solo all'accensione. Con la 3.2.46 (09-12) il demo mode non partiva |
| Orari | **si spegne la sera**: dopo le **17:30** non risponde, e non è un guasto |
| Sistema | **Pixsys OS 2.2.0** dal 26-11-2026, con **firewalld** attivo (zona `public` su `ethernet0`): fino alla 2.28.0-dev.1 le porte 7443 e 7444 erano chiuse dalla LAN. `user` può cambiare firewalld (polkit). HOWTO §34 |

L'indirizzo va **riconfermato ogni sessione**: vedi «Convenzioni» in fondo. Il 26-10 era cambiato
da `.120` a `.106` rispetto alla misura di agosto, e la riga vecchia diceva «risponde da frodo» —
una macchina che non c'è più da settembre.

**Il WP630 si spegne la sera** (detto dal maintainer il 28-10-2026). Dopo le 17:30 un ping che non
torna, un SSH che non risolve il nome o un mDNS muto **sono il comportamento normale**, non un
sintomo: non vanno indagati e non vanno scritti da nessuna parte come anomalia. Il 27-10 sera è
successo esattamente questo — il nome non si risolveva più e la cosa è finita in `STATUS.md` fra le
cose da guardare, dove non doveva stare.

Vale solo per il WP630. Il **TC620** di casa sta acceso, ed è quello che risponde fuori orario.

### Il PLX800 di prova (dal 2026-11-23)

Il controllore compatto della LAN ufficio, raggiungibile da `elitedesk`. È il dispositivo con **LogicLab acceso** e col
**modulo I/O**: ci girano i piani [SWS sul PLX800](archive/2026-11-23-plx800-sws-e-modulo-io.md) e
[LogicLab a memoria diretta](plans/2026-11-23-logiclab-memoria-diretta.md).

| | |
|---|---|
| Host | `plx800-a-p3-l2-a2-0891bc.local` (usare il nome): il 30-11-2026 rispondeva solo a `192.168.1.70` (il nome mDNS no); il 03-12-2026 il nome funziona e l'indirizzo è **`192.168.1.98`**, mentre a `.70` risponde un altro dispositivo (chiave host diversa: ssh si ferma, giustamente) |
| Utenti | **`pixsys@`** (indicato dal maintainer il 23-11, sudoer senza password); `user` uid 1000 per i container rootless |
| Sistema | PLX800-A-P3-L2-A2, RK3399 aarch64, **PixsysOS 2.2.0** dal 30-11-2026 (prima 2.1.3), kernel 6.12 PREEMPT_RT, glibc 2.39, 2 GB, 6 core, podman 5.0.2 |
| PLC | LogicLab: `logiclab.service` (LLExec **3.2.46** dal 30-11-2026, prima 3.2.29, da root, `/data/logiclab`) e `logiclab-opcua.service`; anche atvise (`PlcEngine` di `user`) |
| Modulo I/O | `/dev/shm/qmb800_registers` (176 B, 0666), servizio `qmb800-shm-bridge`; riferimento in `/home/ut1/Git/openplc` |
| SWS | **2.27.0-dev.3** da ghcr (`2.27.0-dev.3-arm64`, versione fissata) dal 25-11-2026; prima la dev.0 da archivio (23-11). Progetto `PLX800_Verticale`, abbinato al cloud |
| Alimentazioni | **due, separate**: quella del sistema e quella della **sezione ingressi e uscite**. Senza la seconda le uscite non si accendono, anche se il modulo le riporta accese (25-11-2026) |
| Schermo | monitor HDMI **1920×1080** dal 25-11-2026 (Chromium in kiosk, `chromium@main-app`). La rotazione di PixsysOS riavvia il dispositivo ma il monitor non gira l'immagine |
| SSH di `pixsys` | `/home/pixsys` è un overlay con la parte scrivibile in `/var/volatile` (RAM): **la chiave si perde a ogni riavvio**, e il maintainer la rimette. Quella di `user` resta. Per leggere dopo un riavvio basta `user@`; il journal di sistema chiede `pixsys` |

### Il PLX800 del banco con l'analizzatore di rete (dal 2026-12-17)

Un secondo PLX800 nella LAN ufficio, raggiunto dal portatile `ut1-HP-EliteBook-850-G6`. Ha sulla seriale un
analizzatore di rete Pixsys **2000.35.021** che misura l'alimentazione **in continua a 24 V** dei prodotti sotto test.
Il maintainer ha dato l'accesso il 17-12-2026; la regola 5 di `CLAUDE.md` resta: si chiede a ogni sessione.

| | |
|---|---|
| Host | `plx800-a-p3-c6-084dcf.local`, `192.168.1.28` il 17-12-2026 (una volta il nome mDNS non si è risolto, al secondo tentativo sì) |
| Utenti | `user@` (nel gruppo `dialout`, ha `mbpoll`) e `pixsys@`, con la chiave del portatile messa dal maintainer il 17-12-2026 |
| Sistema | PixsysOS, kernel 6.12.19 PREEMPT_RT, aarch64 |
| Seriali | `/dev/ttyCOM2` → `ttyS0` (l'analizzatore), `/dev/ttyCOM1` → `ttyS2` |
| SWS | container `sws-runtime` (`ghcr.io/soligolab/sws-runtime:dev-arm64`), progetto `PowerCycleBench_Rev1`; c'è anche `openplc-runtime`. Il 17-12-2026 il maintainer ha tolto il bus `rtu-COM2` dal progetto per liberare la seriale |
| Analizzatore | indirizzo 1, 9600 N 8 1, dip a 0-0. Prove di lettura e di scrittura del 17-12-2026 nel [seme del setup](plans/semi/2026-12-06-configuratore-moduli-legge-e-applica.md) |

**Una scrittura nell'analizzatore chiede il sì del maintainer**, e lui deve essere al banco: dip e alimentazione del
modulo si cambiano a mano. Prima di usare la seriale, `fuser /dev/ttyS0`: SWS non deve tenerla aperta.

### Il broker MQTT di prova (dal 2026-10-26)

| | |
|---|---|
| Dove | il **portatile del maintainer**, `ut1@192.168.0.203` (HP EliteBook, Ubuntu 26.04, wifi con IP statico) |
| Cosa | `mosquitto 2.0.22` da apt, non un container |
| Come | `/etc/mosquitto/conf.d/sws-prova.conf`: `listener 1883 0.0.0.0` + `allow_anonymous true` |
| Verificato | da `theobroma`: porta aperta **e** `CONNACK: accettato` — la porta aperta da sola non basta |

**È un banco di prova, non una configurazione da impianto**: anonimo e senza TLS, in LAN. Si toglie
con `rm` di quel file e `systemctl restart mosquitto`.

Il portatile lo accende il maintainer per il tempo che serve, quindi non contarci come servizio
permanente. L'immagine `eclipse-mosquitto:2` **non va usata**: la 2.1.2 che quel tag serve oggi non
apre nessun file di configurazione, nemmeno quello che si porta dentro (misurato il 26-10).

### Pannelli della serie WP/TC — le particolarità che costano tempo

`WP630` e `TC620` sono **la stessa famiglia**: entrambi devono poter far girare sia il
runtime web sia quello LVGL. Le note qui sotto sono misurate, non dedotte, e valgono
per entrambi salvo dove indicato.

| Cosa | Valore | Perché importa |
|---|---|---|
| Utente SSH | **`user`**, non `pixsys` | `user` **non è sudoer**; per i comandi privilegiati serve `su - pixsys` |
| Socket Wayland | **`wayland-1`**, non `wayland-0` | misurato su TC620 e WP630. `sws-lvgl-viewer.service` ha `WAYLAND_DISPLAY=wayland-0` **cablato e sbagliato**: leggerlo da `ls /run/user/1000/wayland-*` |
| DRM | il device **non è sempre `card0`** — sul TC620 è `card1` | il default della CLI è `card0` |
| Gruppi di `user` | `wayland`, `seat`, `dialout`, `plugdev` — **niente `video`, niente `input`** | e non servono: vedi sotto |
| Accesso ai device | via **`seatd`** (`/run/seatd.sock`) | weston ottiene da lì i descrittori di `card1`, `renderD128` e degli input pur non essendo nei gruppi. È il disegno dell'OS, non una svista |
| Touch | `find-touchscreen.service` crea `/dev/input/ts` (pannello grezzo); `ts-uinput.service` produce `/dev/input/ts_uinput` (**calibrato** con `/etc/pointercal`, che non è identitario) | **weston legge `ts_uinput`**, non il grezzo. Usare sempre i symlink, mai un `/dev/input/eventN`: quel numero cambia |
| Schermo | `weston.service` + `chromium@main-app.service`, entrambi come `User=user` | per una prova LVGL a schermo pieno va fermato Chromium |

**Conseguenza pratica**: sul percorso **SDL2/Wayland** non serve alcun permesso speciale
— gli eventi li consegna weston, che il touch lo legge già calibrato. Il percorso **DRM**
invece apre i device direttamente, quindi non convive con weston (che è già DRM master) e
richiederebbe di passare da `seatd`, non di allargare i gruppi.

### La via di fuga del launcher — non romperla (misurato sul WP630, 2026-08-28)

`pixsys-launcher` gira a `sysinit.target`, **prima di Weston**, e disegna direttamente su DRM/KMS.
Legge il touch e allo scadere di un timer **unico da 10 s** guarda dove sta il dito:

| Dito allo scadere dei 10 s | Cosa parte |
|---|---|
| dentro l'icona **STOP** (225×225 px, angolo in alto a **destra**) | `chromium@wp-control.service` → **Cockpit su `http://127.0.0.1:9443`** |
| premuto altrove sullo schermo | `touch-calibration-from-launcher.service` |
| non premuto | **`desktop.target`** → Weston + `chromium@main-app.service` |

Un tocco rilasciato prima dei 10 s non ha effetto: conta solo dove si trova il dito nell'istante in
cui il timer scade.

**Il fatto che serve a chi scrive codice**: in modalità configurazione il launcher avvia *solo*
`chromium@wp-control.service` e **non raggiunge mai `desktop.target`**. Quindi

```bash
systemctl is-active desktop.target      # active = modalità normale
systemctl is-active chromium@wp-control.service   # active = modalità configurazione
```

distingue le due modalità in modo esatto, con due query che l'utente `user` può fare senza sudo.
È su questo che si regge la commutazione dello schermo (dal 29-09-2026 nel runtime, `display_target.rs`,
che fa le stesse due domande via D-Bus).

**Cosa non fare**, pena rendere il dispositivo non configurabile:

- non prendere lo schermo senza aver prima verificato la modalità;
- non toccare `chromium@wp-control.service`;
- non abilitare `weston.service` al boot: partirebbe prima del launcher e, per il `Conflicts=`,
  ucciderebbe la finestra dei 10 s.

**Comandare il browser: la via giusta è D-Bus.**
`net.pixsys.Config1.WebBrowser.SetEnabled` dice al launcher se abilitare il browser, e il launcher
la rilegge a ogni avvio: è una *politica*, non un comando, quindi sopravvive al riavvio perché è il
launcher stesso a rispettarla. Vale però **dal prossimo avvio** — per la sessione in corso il
browser va comunque fermato con `systemctl stop`.

Disponibile da **PixsysOS 2.1.0**. Sui firmware precedenti il metodo non esiste (`Unknown method`,
misurato sul WP630 il 2026-08-28) e si ripiega su `systemctl disable --now`, che la regola polkit
`17-chromium.rules` concede all'utente senza sudo. In quel ripiego serve `disable` e non `stop`:
altrimenti il symlink in `desktop.target.wants` resta e al riavvio il browser torna su.

**Il ripiego non c'è più** (29-09-2026, decisione 59 del piano dell'aggiornamento): con la
commutazione nel runtime, su PixsysOS < 2.1 lo schermo risulta «non supportato» e non si commuta.

**Da verificare quando 2.1.0 arriva** (oggi non provabile, nessun dispositivo ce l'ha): che
`SetEnabled=false` basti da solo, cioè che il launcher **rimuova** anche il symlink già esistente in
`desktop.target.wants`. Se non lo facesse, il browser tornerebbe su al riavvio nonostante la
politica, e servirebbe tenere il `disable` anche dopo.

### GUI del pannello (Pixsys OS, verificato su un WP620 il 2026-07-28)

Il display del pannello è pilotato da **Chromium su Weston**, non dal runtime:

| Cosa | Dove |
|---|---|
| Unit del browser | `chromium@main-app.service` (system unit, `User=user`) |
| Lanciato da | `/usr/bin/chromium-start main-app` |
| URL mostrato | letto via **D-Bus**, non da un file |

```bash
# quale URL sta mostrando il pannello
busctl --system call net.pixsys.Config1 /net/pixsys/Config1/WebBrowser/MainApp \
    net.pixsys.Config1.WebBrowser GetUrl          # → s "http://127.0.0.1:7443"
# cambiarlo: stessa interfaccia, SetUrl
# ricaricare la pagina sul pannello (funziona senza sudo dall'account `user`)
systemctl restart chromium@main-app.service
```

**Perché serve saperlo**: il browser del pannello non ricarica da sé, e una SPA
già caricata resta quella. Dopo un aggiornamento del **frontend** il pannello
va ricaricato una volta (riavviando quell'unit); dopo un semplice cambio di
**progetto** invece non serve, perché la SPA dalla versione del 2026-07-28
sorveglia il fingerprint e si aggiorna da sola. Diagnosticare questo come "il
deploy non funziona" costa parecchio tempo: il runtime e i file possono essere
perfettamente aggiornati mentre a schermo resta la pagina di ore prima.

### Procedura ricorrente del maintainer (non automatizzata)

Il maintainer esegue **manualmente** sul dev server, prima di ogni sessione di test su un
device:

```sh
# Se l'host key del device è cambiata (ad es. dopo un re-flash):
ssh-keygen -f ~/.ssh/known_hosts -R <host>

# Copia chiave pubblica nel device (richiede password una volta):
ssh-copy-id -i ~/.ssh/id_ed25519.pub pixsys@<host>
```

Se `ssh-copy-id` si ferma su `Too many authentication failures`, l'agente ssh ha troppe chiavi: le prova tutte prima
della password, e il pannello chiude dopo 6 tentativi (visto su `ufficio` il 28-11-2026, con 8 chiavi). Il comando
che prova solo la password:

```sh
ssh-copy-id -o IdentitiesOnly=yes -o PreferredAuthentications=password -i ~/.ssh/id_ed25519.pub pixsys@<host>
```

Perché non torni, in `~/.ssh/config` della macchina (su `ufficio` c'è dal 28-11-2026):

```
Host tc620-* wp630-* plx800-*
    IdentityFile ~/.ssh/id_ed25519
    IdentitiesOnly yes
```

L'agente non esegue questi due comandi: deve aspettare che il maintainer li abbia fatti
e poi può procedere con `ssh pixsys@<host>` per i comandi successivi.

Se il sintomo compare **durante il deploy dell'immagine container dall'IDE** — muro di
`REMOTE HOST IDENTIFICATION HAS CHANGED!` che finisce in `ssh fallito (exit 255)` — non serve il
terminale: l'editor mostra un avviso col pulsante «Dimentica la vecchia chiave e riprova», che fa
il passo 1 da solo. Il passo 2 (`ssh-copy-id`) resta necessario, perché il factory reset cancella
anche `authorized_keys`. Per esteso in
[`HOWTO.md` §9](HOWTO.md#9-il-deploy-dellimmagine-fallisce-dopo-un-factory-reset-del-dispositivo),
compreso perché dalla 2.6.5 il deploy usa `StrictHostKeyChecking=accept-new` e non più `no`.

---

## I quadlet sui pannelli (02-10-2026)

Ogni quadlet porta la sua versione nella `Description` (`[quadlet N]`). Per vederla sul pannello, come utente `user`:
`systemctl --user show -p Description sws-runtime.service sws-lvgl-viewer.service`. Un pannello installato prima del
02-10 ha i quadlet senza numero (= 0): dopo l'aggiornamento alla versione che porta la funzione, l'IDE (Istanza →
Device → Connessione → Configurazione del servizio) o lo schermo propongono di aggiornarli. Log del passaggio:
`journalctl --user -u 'sws-quadlet-aggiorna-*'`. HOWTO §20.

## Convenzioni

- **Username sui device Yocto**: `pixsys` per default.
- **Cert self-signed**: il runtime genera `tls.crt` / `tls.key` in `.run/` al primo avvio
  (`rcgen`). Dalla seconda esecuzione in poi i cert vengono riusati (T-21 fix) — il browser
  non chiede di riaccettarli.
- **Non automatizzare** la distribuzione delle chiavi SSH ai device — è una scelta
  esplicita del maintainer.

## Vedi anche

- `STATUS.md` — handoff session-by-session.
- `docs/YOCTO_CROSSCOMPILE.md` — build e deploy nativo su Pixsys Yocto (percorso preferito).
- `docs/DEPLOY_CONTAINER_AARCH64.md` — deploy in container podman su aarch64 (Pixsys e board generiche).
- `docs/DEPLOY_CONTAINER_X86_64.md` — lo stesso su host x86_64.
- `scripts/README.md` — overview script `start_runtime.sh` / `start_editor.sh` / `kiosk.sh`.

## CODESYS si prende il browser all'avvio (TC620, 27-09-2026)

Sintomo: dopo un riavvio il browser del pannello apre **Cockpit** (`http://127.0.0.1:9443`) invece di SWS, anche
se il runtime è su e la commutazione ha scritto `http://127.0.0.1:7443` pochi secondi prima.

Misurato: `/etc/pixsys/main-config.toml` riscritto alle 19:04:02, **11 s dopo** la commutazione (19:03:51), con
`url = "http://127.0.0.1:9443"`; nella stessa sezione `[web_browser.main_app.codesys] allow_url_override = true`.
Sul pannello girano `codesyscontrol` e `codesysedge`. Il maintainer: è il comportamento predefinito di CODESYS, e si
toglie da una chiave della sua configurazione. Il journal di sistema non è leggibile né da `user` né da `pixsys`,
quindi il colpevole è dedotto dall'orario, non letto nel log.

Da ricordare: sui pannelli con CODESYS, **chi vince il browser è chi scrive per ultimo**. Il launcher Pixsys espone
anche `net.pixsys.Config1.WebBrowser.SetCodesysAllowUrlOverride(b)` via D-Bus.

## Immagine di boot sul launcher Pixsys (T-72 F5, verificato il 2026-09-19)

Dispositivo di prova: `user@tc620-a-p3-c6-07aff9.local` (TC620, PixsysOS 2.1.1, formattato il 19-09).

- `net.pixsys.Config1.Launcher` (servito da `wp-config.service`, root): `GetBackgroundImage`,
  `SetBackgroundImage s`, `ResetBackgroundImage`, `GetVersionText`, `SetVersionText`. Nessun polkit: lo chiama
  `user`.
- `/run/media` è `root:root 755` su tmpfs: **`user` non ci scrive**. Il percorso relativo al mount USB non è
  percorribile; si passa un percorso **assoluto** (comportamento non documentato — vedi il piano).
- Il launcher copia in `/etc/pixsys/pixsys-launcher/assets/<nome originale>` e scrive `background_image_path`
  in `/etc/pixsys/pixsys-launcher.toml`; `GetBackgroundImage` restituisce solo il nome. `Reset` toglie il file e
  torna a `"Default"`. Il launcher legge il TOML all'avvio: niente effetto immediato.
- Il pannello ha display 1280×800 (`/sys/class/graphics/fb0/virtual_size`).
- Le unit utente di `sws-boot-image` partono anche se `/data/user/sws/config` non esiste ancora, e scattano
  alla prima creazione del trigger.
