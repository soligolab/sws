# Stato del VPS — sws.soligo.net

> Riepilogo sintetico di com'è configurata questa macchina e perché.
> Si aggiorna a ogni modifica: se leggi questo file e non corrisponde alla realtà, il file ha torto
> ed è un difetto da correggere subito.
> Le decisioni numerate citate qui stanno nel repo SWS, in
> `docs/archive/2026-09-18-identita-utenti-istanze.md`.

## Cos'è questa macchina

VPS OVH (`vps-5ea9b77b.vps.ovh.net`, 37.187.181.142), piano VPS-1: 2 vCore, 3,7 GiB RAM, 40 GB SSD.
Debian 13 (trixie), kernel 6.12, x86_64. Utente `debian`, sudo senza password.

Ospita **l'IDE SWS come servizio**. Non è una macchina di sviluppo e **non ci si compila nulla**:
una `target/` di SWS si mangia i 40 GB da sola. Le immagini si costruiscono altrove e si scaricano
da ghcr.io (decisione 39).

## Nomi

| nome | a cosa serve |
|---|---|
| `sws.soligo.net` | l'IDE, interfaccia web |
| `tunnel.soligo.net` | la connessione uscente dei pannelli |
| `hmi.sws.soligo.net` | lo schermo dei pannelli su un'origine sua (18-12-2026) — **acceso il 19-12-2026** con la dev.53, vedi sotto |

I nomi accesi stanno su Cloudflare **come solo DNS** (nuvola grigia) → 37.187.181.142. Il proxy è spento di
proposito: terminerebbe il TLS vedendo in chiaro i dati d'impianto dei clienti, imporrebbe la sfida
DNS-01 per i certificati, e chiude le connessioni ferme dopo un centinaio di secondi — cioè
taglierebbe un tunnel che per natura sta zitto per ore (decisione 41).

### `hmi.sws.soligo.net`, lo schermo su un'origine sua (18-12-2026)

Fase L5 del piano «link remoto al sinottico» (`docs/plans/2026-12-17-link-remoto-al-sinottico.md`). Il codice
arriva con il ramo `feat/link-remoto`, dopo la 2.28.0-dev.52 (`--gateway-schermo-host`, `SWS_GATEWAY_SCHERMO_HOST`).
Il nome è `hmi.sws.soligo.net` e non `schermo.sws.soligo.net` (decisione 14 del 18-12-2026): niente italiano in un
nome pubblico. Anche i percorsi pubblici sono in inglese (decisione 15, fase D8): `/screen/<pannello>/` e il link
`/open/<pannello>`. I vecchi `/schermo/…` e `/apri/…` rimandano ai nuovi con un 308.
**Stato al 19-12-2026: acceso.** Mauro ha creato il record il 18-12-2026: un `CNAME` `hmi.sws.soligo.net` →
`sws.soligo.net`, solo DNS (nuvola grigia). Il 19-12-2026, con la dev.53: `sws-hmi.yml` copiato in
`~/sws-vps/traefik/dynamic/`, la riga del quadlet senza cancelletto, il gateway riavviato. Certificato Let's Encrypt
preso al primo accesso; le verifiche qui sotto danno i codici attesi.

- **Perché.** Oggi la pagina di un pannello gira su `sws.soligo.net`, la stessa origine dell'IDE. Un pannello
  manomesso potrebbe leggere il gettone del cloud di chi apre il suo schermo. Su un'origine sua il gettone non c'è.
- **Cosa fa il gateway con l'opzione.** Il biglietto dello schermo è un indirizzo assoluto su
  `https://hmi.sws.soligo.net/screen/<pannello>/`. `/screen/*` (e il vecchio `/schermo/*`) su `sws.soligo.net` e
  `tunnel.soligo.net` rimanda là (307). Su `hmi.sws.soligo.net` risponde solo `/screen/*` e `/schermo/*`: GET e
  HEAD vanno a `sws.soligo.net` (307), gli altri metodi ricevono 404. Uno schermo scaduto torna al link
  `https://sws.soligo.net/open/<pannello>`, che si legge da `SWS_CLOUD_URL` (l'immagine lo mette già). Il cookie
  `sws_schermo` resta host-only, senza `Domain`.
- **I pannelli di prima della D8.** Dentro il tunnel il percorso resta `/schermo`, quindi un pannello della
  2.28.0-dev.52 parla ancora con un gateway nuovo. La sua pagina però conosce solo `/schermo/<pannello>/`: il
  gateway se ne accorge (manca l'intestazione `x-sws-schermo-screen`) e tiene il suo schermo su `/schermo/`.
- **Il limite che resta.** Gli schermi di pannelli diversi stanno sulla stessa origine: un login del pannello fatto
  dentro uno schermo è leggibile dallo schermo di un altro pannello, e il cookie di uno schermo aperto parte anche
  con le chiamate della pagina di un altro pannello. È la strada 1 dell'appendice B del piano, scelta dal
  maintainer (decisione 8).
- **Come si accende**, in quest'ordine:
  1. record DNS: fatto il 18-12-2026 (`CNAME hmi.sws.soligo.net` → `sws.soligo.net`, solo DNS, nuvola grigia);
  2. `getent hosts hmi.sws.soligo.net` sul VPS: deve dare 37.187.181.142;
  3. `traefik/dynamic/sws-hmi.yml` in `~/sws-vps/traefik/dynamic/` (si ricarica a caldo; certificato HTTP-01);
  4. nel quadlet del gateway, togliere il cancelletto a `Environment=SWS_GATEWAY_SCHERMO_HOST=…`;
  5. `systemctl --user daemon-reload && systemctl --user restart sws-gateway`.
- **Verifica.** `curl -sI https://sws.soligo.net/screen/x/` → 307 verso `https://hmi.sws.soligo.net/screen/x/`;
  `curl -sI https://hmi.sws.soligo.net/` → 307 verso `https://sws.soligo.net/`;
  `curl -sI https://sws.soligo.net/apri/x` → 308 verso `/open/x`. Poi Viewer dall'IDE: la scheda si apre su
  `hmi.sws.soligo.net/screen/<pannello>/`.
- **Come si spegne.** Il cancelletto di nuovo davanti alla riga e il riavvio. Il router può restare.

## Fatto finora (06-10-2026)

- **podman 5.4.2**, dai pacchetti di Debian: nessun repository esterno, quindi gli aggiornamenti di
  sicurezza arrivano con quelli del sistema. Scelto perché è lo stesso motore dei pannelli e di
  quello che userà il gateway SWS per avviare un container per progetto — una tecnologia sola da
  conoscere, non due (decisione 40).
- **Senza root**: intervalli UID `100000:65536` per `debian`, già presenti nell'immagine OVH.
  Verificato davvero, non dedotto: dentro il container si è root, fuori si è `debian`.
- **Lingering acceso** (`loginctl enable-linger debian`). Senza, systemd chiude i servizi
  dell'utente quando esce dalla sessione, e i container si spegnerebbero **al logout dall'SSH** —
  un guasto che si manifesta ore dopo, quando nessuno collega più le due cose.

  *Inciampo incontrato, scritto perché non si ripeta*: subito dopo aver acceso il lingering,
  `user@1000.service` risultava **attivo ma vuoto** e `/run/user/1000/bus` non esisteva, quindi
  podman ripiegava su `cgroupfs` lamentandosi di non trovare il bus. Il gestore era partito prima
  di avere un motivo di esistere. Risolto con `sudo systemctl restart user@1000.service`.

- **Porte basse senza root**: `/etc/sysctl.d/99-sws-porte.conf` abbassa
  `net.ipv4.ip_unprivileged_port_start` da 1024 a **80**, così Traefik lega 80 e 443 restando non
  privilegiato. L'alternativa era far girare come root il processo esposto a Internet, cioè mettere
  nella posizione più potente della macchina proprio quello che parla col mondo. Verificato con un
  bind vero, non rileggendo il valore.

- **Traefik v3**, container podman gestito da systemd (quadlet
  `~/.config/containers/systemd/traefik.container`). Comandi:
  `systemctl --user status|restart traefik`, `journalctl --user -u traefik -f`.

  Configurazione in `~/sws-vps/traefik/`, divisa in due di proposito:
  - `traefik.yml` — **statica**, letta solo all'avvio: porte, certificati, provider. Si cambia e si
    riavvia.
  - `dynamic/` — **dinamica**, ricaricata a caldo: un file per servizio, con router e service.
    Aggiungere un servizio non richiede di riavviare il proxy.

  **Le porte 80 e 443 le apre systemd** (08-12-2026): `traefik-web.socket` e `traefik-websecure.socket` in
  `~/.config/systemd/user/` passano i socket a Traefik (socket activation). Così Traefik vede l'indirizzo vero dei
  visitatori e i limiti per indirizzo del gateway agiscono. Con `PublishPort` ogni visitatore era `10.89.0.89`.
  - Per fermare Traefik davvero ferma anche i due socket: da soli lo riavviano.
  - L'ascolto è solo IPv4 (il DNS non ha record AAAA).
  - **Dentro la rete dei container il nome `sws.soligo.net` è Traefik** (`NetworkAlias=` nel quadlet, entrypoint
    `inside` in `traefik.yml`, ogni router su `[websecure, inside]`). I container dei progetti chiamano quel nome per i
    pannelli del tunnel e il deploy. **Un router nuovo va messo su tutti e due gli entrypoint.** Un cambio alle porte si
    prova anche da dentro: `podman exec sws-gateway curl https://sws.soligo.net/health`.
  - Ritorno indietro: `systemctl --user disable --now traefik-web.socket traefik-websecure.socket`, copia
    `~/sws-vps/traefik.container.prima-socket-2026-12-08` sul quadlet, `daemon-reload`, riavvia Traefik.

  Scelta deliberata: **configurazione a file, non a etichette dei container**. Sta in un posto solo
  e versionabile, e soprattutto Traefik **non** ha accesso al socket dei container — che equivarrebbe
  a dargli i poteri di root, e non si dà a un processo esposto su Internet.

- **Rete `sws-rete`** (quadlet `sws-rete.network`). **Solo Traefik pubblica porte sull'host**; gli
  altri servizi vivono lì dentro e il proxy li raggiunge per nome, via DNS interno di podman. Un
  servizio che non pubblica porte non è raggiungibile da fuori: isolamento per costruzione, non per
  regola di firewall.

- **Certificati Let's Encrypt**, sfida HTTP-01 sulla porta 80 (possibile perché la 80 serve solo a
  reindirizzare — decisione 36). Storage in `acme.json`, permessi 600.

  *Metodo da riusare*: il primo giro è stato fatto contro la **CA di prova** di Let's Encrypt, che
  non ha limiti; solo a catena verificata si è passati alla produzione. Il server vero blocca dopo
  poche richieste fallite in un'ora, e restare bloccati mentre si sta capendo è il modo peggiore di
  perdere tempo. Per tornare alla prova: togli il commento a `caServer` **e svuota `acme.json`**, che
  contiene anche l'account presso la CA.

  Stato al 06-10-2026: certificato di produzione per `sws.soligo.net`, emittente Let's Encrypt YR1,
  scadenza 4 gennaio 2027, rinnovo automatico.

- **Timeout lunghi** già impostati sull'entrypoint `websecure` (`readTimeout`/`writeTimeout` a zero,
  `idleTimeout` un'ora): servono al tunnel dei pannelli, che per natura sta zitto per ore.

- **Intestazioni alias** (`aliasHeadersStrategy: delete` su tutti e due gli entrypoint). Senza,
  un client può mandare `X_Auth_User` sperando che a valle venga letto come `X-Auth-User`, cioè
  falsificare le intestazioni che il proxy gestisce. **Non è teorico qui**: il gateway SWS passerà
  l'identità ai container dei progetti con un'intestazione, quindi quella falla sarebbe un modo per
  entrare nel progetto di un'altra azienda. Scelto `delete` e non `reject` perché toglie
  l'intestazione senza rifiutare la richiesta: neutralizza l'attacco senza rompere un client
  legittimo un po' strano. Il nome esatto dell'opzione è stato chiesto a Traefik
  (`traefik --help | grep -i alias`), non indovinato.

- **Portainer** (quadlet `portainer.container`), GUI sui container. Dati in
  `~/sws-vps/portainer-dati`, in chiaro e copiabili, invece che in un volume anonimo.

  **Non è esposto su Internet**: ascolta solo su `127.0.0.1:9000`, verificato da fuori. Ci si arriva
  con un tunnel SSH dalla propria macchina:
  ```sh
  ssh -L 9000:127.0.0.1:9000 debian@37.187.181.142   # poi http://localhost:9000
  ```
  Una GUI che amministra i container è un bersaglio di prima scelta: su un nome pubblico la sua
  pagina di accesso sarebbe raggiungibile da chiunque, per sempre. Partire chiusi e aprire dopo è
  più facile del contrario — bastano un record DNS e un router.

  *Al primo avvio* Portainer vuole che si crei l'amministratore entro pochi minuti, altrimenti si
  blocca: `systemctl --user restart portainer` e la finestra riparte.

- **Socket di podman** acceso (`systemctl --user enable --now podman.socket`), montato in Portainer
  come `/var/run/docker.sock`. Va saputo: **chi controlla quel socket controlla la macchina** — può
  avviare un container privilegiato e uscirne. È inevitabile per uno strumento che gestisce
  container, ed è il motivo per cui a **Traefik quel socket non è stato dato**.

- **`whoami` rimosso**: era il servizio usa e getta che ha dimostrato instradamento e certificati.
  Da quando è sparito, `https://sws.soligo.net` risponde **404** — ed è lo stato giusto: il TLS
  funziona, ma nessun router serve quel nome finché non ci arriva l'IDE.

## Il gateway SWS (09-10-2026)

`sws.soligo.net` **non è più un 404**: ci risponde il gateway, che serve l'IDE e mette ogni
progetto aperto nel suo container.

| | |
|---|---|
| unità | `sws-gateway.service` (quadlet `~/.config/containers/systemd/sws-gateway.container`) |
| immagine | `ghcr.io/soligolab/sws-runtime:<commit>-amd64`, inchiodata al commit; quella in uso è nella «Versione in esecuzione» qui sotto |
| router | `~/sws-vps/traefik/dynamic/sws-gateway.yml` → `http://sws-gateway:8444` |
| progetti | `~/sws-vps/progetti` |
| configurazione | `~/sws-vps/gateway-config` (ci stanno `identita.db`, il segreto del gateway e, dalla rc.21, `container_key`) |

**Perché il quadlet è fatto così.** Tre cose che non si indovinano, e sono scritte anche dentro al
file:

1. **Il socket di podman è montato in `/run/sws/`, non in `/run/user/1000/`.** Il gateway avvia un
   container per ogni progetto, quindi gli serve — e chi controlla quel socket controlla la
   macchina, lo stesso motivo per cui a Traefik non è stato dato. Qui è il mestiere del processo.
   Dentro il container si è uid 0, quindi `/run/user/1000/...` non è il percorso che il programma
   cercherebbe: si monta altrove e si dichiara `XDG_RUNTIME_DIR`.
2. **I progetti stanno allo stesso percorso dentro e fuori** (`/home/debian/sws-vps/progetti` in
   tutti e due i lati). Il gateway controlla che la cartella del progetto esista — controllo fatto
   *dentro* — poi passa quel percorso a podman come sorgente del bind mount del figlio, e podman lo
   risolve *fuori*. Con due percorsi diversi il controllo passa e il container del progetto parte
   vuoto.
3. **Nessuna porta pubblicata, né dal gateway né dai figli.** Traefik raggiunge il gateway per nome
   su `sws-rete`; il gateway raggiunge i figli **per IP** sulla stessa rete. Dall'esterno della
   macchina un progetto non esiste.

**Il TLS lo termina Traefik.** Da lì in poi si parla HTTP dentro `sws-rete`, che non esce dalla
macchina: il runtime accende il TLS da sé solo se trova `tls.crt` nella sua cartella di
configurazione, e lì non c'è apposta. Due terminazioni in fila non aggiungerebbero niente e
toglierebbero il certificato valido di Let's Encrypt.

**Provato il 09-10-2026**, da fuori e da dentro:

```
https://sws.soligo.net/health            → 200
https://sws.soligo.net/api/identita/stato → {"gateway":true,…}
http://sws.soligo.net/                    → 301 verso https
un container di progetto su sws-rete, chiamato dalla rete:
    senza il segreto del gateway          → 401
    con il segreto                        → 200
```

**`https://sws.soligo.net/` risponde 200 con dentro l'IDE**, dalla 2.23.6. Prima rispondeva 404
con la pagina dentro, perché `ServeDir` serviva il guscio della SPA come risposta «non trovato».
Ora una rotta della SPA (una richiesta di navigazione) ha 200, mentre un file davvero mancante
resta 404: così un bundle che manca non torna come HTML con stato 200.

**Il manuale pubblico** (12-11-2026): `sws-manuale` (nginx 1.27.3-alpine, sola lettura) dietro Traefik su
`/manuale/` e `/robots.txt`, 28 pagine; GPTBot e gli altri crawler IA ricevono 403. nginx vede l'indirizzo di Traefik
(`10.89.0.x`): il limite di 20 richieste/s vale per tutti insieme finché non c'è l'indirizzo vero (seme «indirizzo vero
dietro Traefik»). Si aggiorna con `scripts/manuale/pubblica.sh`.

**Versione in esecuzione: `0840ea6e-amd64` (2.28.0-dev.53)** dal 19-12-2026, su richiesta del maintainer («al termine
fai il push e compila l'immagine di tutto e aggiorna il gateway»), per il collaudo della dev.53. Prima del cambio:
copia del quadlet `~/sws-vps/sws-gateway.container.prima-2.28dev53`, copia di `identita.db` con l'API di backup di
SQLite in `gateway-config/identita.db.prima-2.28dev53` (permessi 600, revisione 10, `integrity_check` ok: la dev.53
porta la revisione 11, la quota di spazio). Il quadlet nuovo è quello del repo con il commit su `Image=` e
`--gateway-immagine`, più `SWS_GATEWAY_TESTI_LEGALI=1` e `SWS_GATEWAY_SCHERMO_HOST=hmi.sws.soligo.net`; la quota di 1 GB
resta accesa (l'unica area personale, `u3`, occupa 165 KB). `daemon-reload`, `restart`. Verificato: gateway `healthy`,
`SWS_VERSION` = 2.28.0-dev.53, `/health` 200, `/login` 200, `/accedi` → 308 `/login`, `/apri/x` → 308 `/open/x`,
`/screen/x/` → 307 su `hmi.sws.soligo.net`, `/privacy` e `/condizioni` 200, i tunnel del plx800 e del tc620 riaperti.
Manuale ripubblicato lo stesso giorno (`scripts/manuale/pubblica.sh sws-vps`). **Ripiego**: la copia del quadlet al
suo posto, `daemon-reload`, `restart` (la dev.51 `e5be1266-amd64` è ancora sul VPS); se lo schema è già alla 11, prima
si rimette `identita.db.prima-2.28dev53` a gateway fermo.

La versione di prima: **Versione in esecuzione: `e5be1266-amd64` (2.28.0-dev.51)** dal 16-12-2026, su richiesta del maintainer (sessione A,
`ufficio`), per il collaudo della dev.51. Copia di sicurezza `~/sws-vps/sws-gateway.container.prima-2.28dev51`, `sed`
del commit su tutte e due le righe (`Image=` e `--gateway-immagine`), `daemon-reload`, `restart`. Verificato: gateway
`healthy` su `e5be1266`, `SWS_VERSION` = 2.28.0-dev.51, `/health` 200. Ripiego la dev.50 (`00e29bf5-amd64`); tolte dal
VPS le immagini della dev.49 (`a24ccf9b`) e della dev.48 (`96e6aba1`).

Prima: **Versione in esecuzione: `00e29bf5-amd64` (2.28.0-dev.50)** dal 14-12-2026, ore 02:35 circa, su richiesta del maintainer
alla sessione B («al termine procedi con la build per tutte le architetture e aggiornamento del gateway»): il gauge con
preset e accento, i marker del trend LVGL (T5), il «⬇ CSV» che non copre l'asse, un ordinamento solo dei Progetti
(il gateway ora registra l'apertura di `/p/<progetto>/`), le unità a tendina, il navigatore a riga singola e il deploy a
caldo. Costruita da `main` con `scripts/build_dev.sh --tutte --push` (amd64 14 min, arm64 14 min). Lo schema di
`identita.db` non cambia. `podman pull`, copia `~/sws-vps/sws-gateway.container.prima-2.28dev50`, `sed` del commit in
`Image=` e `--gateway-immagine` (il quadlet è `~/.config/containers/systemd/sws-gateway.container`), `daemon-reload`,
`restart`. Verificato: gateway `healthy`, `SWS_VERSION` = 2.28.0-dev.50, `/health` 200 da dentro il container (in
chiaro, `http://localhost:8444`), radice 200 da fuori, nessun errore nel log dei primi 2 minuti. Ripiego la dev.49
(`a24ccf9b`).

Prima: **Versione in esecuzione: `a24ccf9b-amd64` (2.28.0-dev.49)** dal 13-12-2026, ore 07:40 circa, su richiesta del maintainer
(«Prepara la build e fai push»): la legenda del grafico a barre (B5), qualità per barra, colori, binario e ordinamento
(B6), il riepilogo del progetto con la misura della pagina, la griglia del trend (G1) e il piano del gauge (fasi 1-5:
base comune, parametri di disegno, stili arco, anello, strumento e ISA). Costruita da `main` con `scripts/build_dev.sh
--arm64 --push` (38 min). Né `identita.db` né il codice del gateway cambiano. `podman pull`, copia
`~/sws-vps/sws-gateway.container.prima-2.28dev49`, `sed` del commit in `Image=` e `--gateway-immagine`,
`daemon-reload`, `restart`. Verificato: gateway `healthy`, `SWS_VERSION` = 2.28.0-dev.49, `/health` 200 da dentro il
container, radice 200 da fuori. Ripiego la dev.48 (`96e6aba1`). Tolte le 46 immagini `<commit>-amd64` più vecchie del
ripiego: il disco del VPS è passato da 22 a 17 GB usati.

Prima: **Versione in esecuzione: `96e6aba1-amd64` (2.28.0-dev.48)** dal 12-12-2026, ore 19:10 circa, su scelta del maintainer
(«Sì, amd64 + arm64», poi il gateway): la fase B4 del grafico a barre (nomi a 45° e 90°, valori in verticale) e la
correzione L5a del trend (le tracce tagliate al riquadro). Costruita da `main` con `scripts/build_dev.sh --arm64
--push`. Lo schema di `identita.db` non cambia (resta la revisione 10). `podman pull`, copia
`~/sws-vps/sws-gateway.container.prima-2.28dev48`, `sed` del commit in `Image=` e `--gateway-immagine`,
`daemon-reload`, `restart`. Verificato: gateway `healthy`, `SWS_VERSION` = 2.28.0-dev.48, `/health` 200 da dentro il
container, radice 200 da fuori. Ripiego la dev.47 (`1a2fd292`).

Prima: **Versione in esecuzione: `aa54db52-amd64` (2.28.0-dev.45)** dall'11-12-2026, ore 20:45, su richiesta del maintainer
(«aggiorna il gateway»): la console aziende (numeri nella tabella, scheda in tre parti, schermo stretto, cestino di
aziende e utenti per 30 giorni), costruita dal ramo `feat/company-delete-trash` con `SWS_BUILD_FUORI_RAMO=1`. La dev.44
non è andata sul gateway. **Lo schema di `identita.db` passa alla revisione 10** (tabelle `company_trash` e
`user_trash`, solo aggiunte): prima del cambio, copia con l'API di backup di SQLite in
`gateway-config/identita.db.prima-2.28dev45` (permessi 600, revisione 9). `podman pull`, copia
`~/sws-vps/sws-gateway.container.prima-2.28dev45`, `sed` del commit in `Image=` e `--gateway-immagine`,
`daemon-reload`, `restart`. Verificato: gateway `healthy` dopo circa 30 s, `SWS_VERSION` = 2.28.0-dev.45, `/health`
200 da dentro il container, radice 200 da fuori, `user_version` 10 con le due tabelle. Ripiego la dev.43 (`5b7e1398`).

Prima: **Versione in esecuzione: `5b7e1398-amd64` (2.28.0-dev.43)** dall'11-12-2026, ore 08:20, su scelta del maintainer in
`/finalizza-giornata` («Sì, tutti e due»: gateway e Tiny TY dopo la build): le correzioni del collaudo del trend (A1-A3).
`podman pull`, copia `~/sws-vps/sws-gateway.container.prima-2.28dev43`, `sed` del commit in `Image=` e
`--gateway-immagine`, `daemon-reload`, `restart`. Verificato: gateway `healthy` dopo circa 30 s, `SWS_VERSION` =
2.28.0-dev.43, `/health` 200 da dentro il container (in chiaro sulla 8444: è la porta che risponde dietro Traefik; le
altre porte del controllo dell'immagine danno 000), radice 200 da fuori. Ripiego la dev.42 (`5f9b195c`).

Prima: **Versione in esecuzione: `5f9b195c-amd64` (2.28.0-dev.42)** dall'11-12-2026, su richiesta del maintainer («Aspetta
la dev.42»): le fasi T1 e T2 del trend, la fase 4 dei valori Modbus dal vivo, il banco PLX800 fasi 1-2, le fasi 2b e
2c del canvas. La dev.41 (`91675300`) non è andata sul gateway: il primo cambio è stato fermato dal classificatore dei
permessi. `podman pull`, copia `~/sws-vps/sws-gateway.container.prima-2.28dev42`, `sed` del commit in `Image=` e
`--gateway-immagine`, `daemon-reload`, `restart`. Verificato: gateway `healthy` dopo circa 30 s, `SWS_VERSION` =
2.28.0-dev.42, `/health` 200 da dentro il container, radice 200 da fuori. Il container di CasaDomotica (chiuso dal
maintainer) si è fermato col restart e si ricrea sulla dev.42 alla prossima apertura. Ripiego la dev.40 (`cb81e16e`).

Prima: **Versione in esecuzione: `cb81e16e-amd64` (2.28.0-dev.40)** dal 09-12-2026, su richiesta del maintainer («Puoi
aggiornare il gateway»): copia `~/sws-vps/sws-gateway.container.prima-2.28dev40`, `sed` del commit, `daemon-reload`,
`restart`. L'immagine si chiama `sws-runtime`, non `sws`. Verificato: gateway healthy dopo 40 s, `/health` ok da fuori e da
dentro il container (`podman exec sws-gateway curl https://sws.soligo.net/health`), il progetto `tiny-ty` riparte
healthy.

Prima: **Versione in esecuzione: `9507f7bb-amd64` (2.28.0-dev.37)** dall'08-12-2026: copia `~/sws-vps/sws-gateway.container.prima-2.28dev36`, `sed` del commit,
`daemon-reload`, `restart`. Verificato: gateway sulla 2.28.0-dev.36, nessun errore, `/`, `/health`, `/privacy` e
`/accedi` 200, tc620-garage ricollegato. Applicato `90-sws-journal.conf` (solo 12 mesi; il journal è a 3,8 GB e parte
dall'08-11, quindi oggi il limite vero è lo spazio).

**Prima: `752b4897-amd64` (2.28.0-dev.35)** dal 07-12-2026, su richiesta del maintainer: la pagina
dei progetti nuova, i profili d'uso, la registrazione con approvazione. Solo amd64. Dalla dev.31: porta anche il lavoro
delle dev.32-34. **La registrazione è APERTA** («apri la registrazione intanto, mi serve per qualche utente di prova»):
`--gateway-registrazione`, `SWS_GATEWAY_APPROVAL_EMAIL=mauro@soligo.net`, `--gateway-max-container 10`. Per
richiuderla si toglie `--gateway-registrazione`, `daemon-reload`, `restart`: gli account restano. Verificato: gateway
`healthy`, `/api/identita/stato` con `registrazione: true`, `/condizioni` e `/privacy` 200, il modulo si apre da
«Registrati gratis». Ripiego la dev.31 (`~/sws-vps/sws-gateway.container.prima-2.28dev35`).

Prima: **Versione in esecuzione: `5c5212fd-amd64` (2.28.0-dev.31)** dal 06-12-2026, su richiesta del maintainer («procedi con
la dev»): l'oggetto «Energia» per il web (fase 2 del modulo Energia) e la correzione del contatore proposto. **Dal ramo
`feat/energy-view`** (in cima alla catena annidata, `SWS_BUILD_FUORI_RAMO=1`): amd64 (8 min 27 s) e arm64 (8 min 27 s),
**una gamba alla volta**. Il primo tentativo con le due gambe in parallelo ha esaurito la RAM di `ufficio` e l'OOM
killer ha ucciso VS Code (piano `docs/archive/2026-12-06-build-una-gamba-alla-volta.md`). Da `ufficio`: `podman pull`,
copia `~/sws-vps/sws-gateway.container.prima-2.28dev31`, `sed` del commit, `daemon-reload`, `restart`. Verificato:
gateway `healthy` su `5c5212fd`, `SWS_VERSION` = 2.28.0-dev.31, radice 200, `/health` «ok». Ripiego la dev.30
(`abbe037e-amd64`).
**Correzione dello stesso giorno:** il `sed` aveva cambiato solo `Image=`, non `--gateway-immagine`. I container di
progetto ripartivano sulla dev.30 (CasaDomotica alle 10:50, senza l'oggetto «Energia»). Corretta la seconda riga sul VPS
e riavviato il gateway: CasaDomotica è ripartita sulla dev.31. Nel quadlet del repo la riga era ferma alla dev.23
(`95bce436`). **Le due righe vanno cambiate insieme**, come dice il commento alla riga 35: il `sed` giusto sostituisce
il commit vecchio ovunque, non la sola riga `Image=`.

Prima: **Versione in esecuzione: `abbe037e-amd64` (2.28.0-dev.30)** dal 05-12-2026, su richiesta del maintainer: la chiave IA
rinnovata a chat aperta, il catalogo in bozza fino al Save, i tag persistenti, il modulo Energia (fase 1). **Dal ramo
`feat/energy-engine`** (in cima alla catena annidata, `SWS_BUILD_FUORI_RAMO=1`): amd64 (15 min 39 s) e arm64 (15 min
43 s; serve ai pannelli per i tag persistenti e l'energia). Da `ufficio`: `podman pull`, copia
`~/sws-vps/sws-gateway.container.prima-2.28dev30`, `sed` del commit, `daemon-reload`, `restart`. Verificato: gateway
`healthy` su `abbe037e`, `SWS_VERSION` = 2.28.0-dev.30, radice 200, `/health` «ok». Ripiego la dev.29 (`f6187226-amd64`).

Prima: **Versione in esecuzione: `f6187226-amd64` (2.28.0-dev.29)** dal 05-12-2026, su richiesta del maintainer («fai la
dev.29 e push e aggiorna il gateway»): la scheda Git aperta sulle modifiche non committate, «Togli il punto» ed estremità
del tubo, Canc su punti e segmenti (il lavoro della dev.28, mai andata sul gateway), la colonna «Variabile» Modbus a
larghezza dinamica, la colonna «Valore» dal vivo con la lettura di prova Modbus. **Dal ramo `feat/device-live-values`**
(annidato su `feat/modbus-test-read` → `feat/tag-column-width` → `feat/header-assistant`, `SWS_BUILD_FUORI_RAMO=1`):
amd64 (17 min 13 s) e arm64 (13 min 52 s; serve a tc620-garage per la lettura di prova). Da `ufficio`: `podman pull`,
copia `~/sws-vps/sws-gateway.container.prima-2.28dev29`, `sed` del commit, `daemon-reload`, `restart`. Verificato:
gateway `healthy` su `f6187226`, `SWS_VERSION` = 2.28.0-dev.29, radice 200, `/health` «ok». Ripiego la dev.27
(`b52da8c7-amd64`).

Prima: **Versione in esecuzione: `b52da8c7-amd64` (2.28.0-dev.27)** dal 05-12-2026, su richiesta del maintainer («fai la
dev.27 e push», poi «Adesso» per il riavvio): il pulsante «Assistente IA» nella testata, il pulsante 🧪 «Test funzioni»
spento di default (`page_layout.show_function_tester`), l'innesto di una diramazione che scivola lungo il tubo.
**Dal ramo `feat/header-assistant`** (annidato su `feat/project-settings-page`, `SWS_BUILD_FUORI_RAMO=1`): amd64
(19 min 39 s) e arm64 (18 min 35 s), una gamba alla volta. Da `ufficio`: `podman pull`, copia
`~/sws-vps/sws-gateway.container.prima-2.28dev27`, `sed` del commit, `daemon-reload`, `restart`. Verificato: gateway
`healthy` su `b52da8c7`, `SWS_VERSION` = 2.28.0-dev.27, radice 200, `/health` «ok»; CasaDomotica ripartito sulla
dev.27 col gateway. Ripiego la dev.26 (`89b89af5-amd64`).

Prima: **Versione in esecuzione: `89b89af5-amd64` (2.28.0-dev.26)** dal 04-12-2026, su richiesta del maintainer («sì a tutte e
due, aggiorna il gateway»): le correzioni del collaudo della dev.25 (il «+» tiene la selezione, il bordo giallo
dell'etichetta in mano, `nav_lines_reversed`). **Dal ramo `feat/project-settings-page`** (`SWS_BUILD_FUORI_RAMO=1`):
amd64 e arm64, 19 min 36 s. Da `ut1-HP-EliteBook-850-G6`, sequenza solita, copia
`~/sws-vps/sws-gateway.container.prima-2.28dev26`. Verificato: gateway `healthy` su `89b89af5`, `SWS_VERSION` =
2.28.0-dev.26, radice 200, `/health` «ok»; `sws-validator_V2` ripartito sulla dev.26. Ripiego la dev.25
(`5c18654d-amd64`).

Prima: **Versione in esecuzione: `5c18654d-amd64` (2.28.0-dev.25)** dal 04-12-2026, su richiesta del maintainer («sì, fai la
dev.25 e aggiorna il gateway»): la pagina unica «Project settings», le preferenze dell'IDE nell'account (tabella
`ide_preferences` in `identita.db`, creata all'avvio), il pannello nella finestra del deploy, i nomi tradotti nella
finestra «Risoluzione». **Costruita dal ramo `feat/project-settings-page`** (annidato su `feat/validator-dev23`,
`SWS_BUILD_FUORI_RAMO=1`): amd64 e arm64, 9 min 59 s. Da `ut1-HP-EliteBook-850-G6`, sequenza solita, copia
`~/sws-vps/sws-gateway.container.prima-2.28dev25`. Verificato: gateway `healthy` su `5c18654d`, `SWS_VERSION` =
2.28.0-dev.25, radice 200, `/health` «ok»; il container di `sws-validator_V2` è ripartito sulla dev.25 col gateway.
Ripiego la dev.24 (`07d52c9c-amd64`).

Prima: **Versione in esecuzione: `07d52c9c-amd64` (2.28.0-dev.24)** dal 04-12-2026, su richiesta del maintainer («fai la dev.24
e aggiorna il gateway»): il validatore sulla dev.23 (menu per livelli, raccordi, ore del pannello, calcolati senza
ingresso) e la correzione di clippy. **Costruita dal ramo `feat/validator-dev23`, non da `main`**
(`SWS_BUILD_FUORI_RAMO=1`): amd64 e arm64 in parallelo, 16 min 44 s. Da `ut1-HP-EliteBook-850-G6`, sequenza solita,
copia `~/sws-vps/sws-gateway.container.prima-2.28dev24`. Verificato: gateway `healthy` su `07d52c9c`, `SWS_VERSION` =
2.28.0-dev.24, radice 200, `/health` «ok»; nessun container di progetto acceso in quel momento. Ripiego la dev.23
(`95bce436-amd64`).

Prima: **Versione in esecuzione: `95bce436-amd64` (2.28.0-dev.23)** dal 04-12-2026, su richiesta del maintainer («sì, aggiorna
anche il gateway»): le correzioni della dev.22, le ore in ora del pannello, il navigatore su più righe, i calcolati con
ingressi inesistenti, deploy/utenti/connessione. Sequenza solita da `ufficio`, copia
`sws-gateway.container.prima-2.28dev23`. Verificato: gateway `healthy` su `95bce436`, `SWS_VERSION` = 2.28.0-dev.23,
radice 200, `/health` «ok»; nessun container di progetto acceso in quel momento. Ripiego la dev.22 (`bfa69050-amd64`).

Prima: **Versione in esecuzione: `bfa69050-amd64` (2.28.0-dev.22)** dal 03-12-2026, su richiesta del maintainer («una dev22
unica di tutto»): LogicLab fase 2 (le scritture) e la catena B1-C3 (tubi, foglie, validatore). Build amd64 e arm64,
una gamba alla volta (11 min 07 s + 10 min 58 s). Da `ut1-HP-EliteBook-850-G6`, sequenza solita, copia
`~/sws-vps/sws-gateway.container.prima-2.28dev22`. Verificato: gateway e `PLX800_Orizzontale` `healthy` su
`bfa69050`, `SWS_VERSION` = 2.28.0-dev.22, radice 200, `/health` «ok». Ripiego la dev.21 (`d49b39b8-amd64`).

Prima: **Versione in esecuzione: `d49b39b8-amd64` (2.28.0-dev.21)** dal 02-12-2026 mattina, su richiesta del maintainer
(«Squash, dev.21 e push»): le fasi A2, A3 e A2b del piano unico (l'assistente dei simboli chiude con una domanda, il
valore nella scheda «Prova», gli stati della proposta, una parte che segue un altro ingresso). Build amd64 sola. Da
`ufficio`: `podman pull`, copia `~/sws-vps/sws-gateway.container.prima-2.28dev21`, `sed` del commit,
`daemon-reload`, `restart`. PLX800_Orizzontale è ripartito sulla dev.21 col gateway; quello di CasaDomotica si rifà
alla prossima apertura. Verificato: gateway `healthy`, `SWS_VERSION` = 2.28.0-dev.21, radice 200, `/health` «ok».
Ripiego la dev.20 (`a5d39bae-amd64`). Nessuna immagine arm64: nessun pannello la deve provare.

Prima: **Versione in esecuzione: `a5d39bae-amd64` (2.28.0-dev.20)** dal 01-12-2026 sera, su richiesta del maintainer
(«Squash, dev.20 e push»): la chat dell'assistente in JSON e «chi risponde» (fase A1 del piano unico). Build amd64
(16 min 21 s). Da `ufficio`, sequenza solita, copia `~/sws-vps/sws-gateway.container.prima-2.28dev20`. Il container di
PLX800_Orizzontale è ripartito sulla dev.20 col gateway; quello di CasaDomotica si rifà alla prossima apertura.
Verificato: gateway `healthy`, `SWS_VERSION` = 2.28.0-dev.20, radice 200, `/health` «ok». Ripiego la dev.19
(`7396ddf0-amd64`). L'immagine arm64 della dev.20 non è costruita: nessun pannello la deve provare.

Prima: **Versione in esecuzione: `7396ddf0-amd64` (2.28.0-dev.19)** dal 01-12-2026 pomeriggio, su richiesta del maintainer
(«procedi con la dev.19»): LogicLab fase 2a (tutti i tipi, la discovery, `array_start` e `value_labels`). Build amd64 e
arm64, una gamba alla volta (10 min 58 s + 4 min 59 s). Da `ut1-HP-EliteBook-850-G6`, sequenza solita, copia
`~/sws-vps/sws-gateway.container.prima-2.28dev19`. I container di CasaDomotica e PLX800_Orizzontale sono ripartiti
sulla dev.19 col gateway. Verificato: `SWS_VERSION` = 2.28.0-dev.19, radice 200, `/health` «ok». Ripiego la dev.18
(`3bbeaab0-amd64`).

Prima: **Versione in esecuzione: `3bbeaab0-amd64` (2.28.0-dev.18)** dal 01-12-2026 mattina, su richiesta del maintainer («sì,
confermo la fase 1: squash e dev.18»): la sorgente LogicLab a memoria diretta, fase 1. Build amd64 e arm64, una gamba
alla volta (11 min 36 s + 18 s: il Rust arm64 era già compilato). Da `ut1-HP-EliteBook-850-G6`: copia maestra e
macchina uguali, `podman pull`, copia `~/sws-vps/sws-gateway.container.prima-2.28dev18`, `sed` del commit,
`daemon-reload`, `restart`. Il container di CasaDomotica è ripartito da solo sulla dev.18 col gateway. Verificato:
gateway e CasaDomotica su `3bbeaab0`, `SWS_VERSION` = 2.28.0-dev.18, radice 200, `/health` «ok». Ripiego la dev.17
(`4dc7e2c8-amd64`).

Prima: **Versione in esecuzione: `4dc7e2c8-amd64` (2.28.0-dev.17)** dal 30-11-2026 sera, su richiesta del maintainer («Fai
pure squash, push e aggiorna tutto»): gli allarmi in corso che sopravvivono al riavvio e alla rinomina del deploy. Build
amd64 e arm64, una gamba alla volta (10 min 47 s + 12 min 15 s). Sequenza solita da `ufficio`, copia
`sws-gateway.container.prima-2.28dev17`, `podman rm -f` di `sws-p---CasaDomotica`. Verificato: gateway e CasaDomotica
`healthy` su `4dc7e2c8`, `SWS_VERSION` = 2.28.0-dev.17, radice 200, `/health` «ok». Ripiego la dev.16 (`20adb5f9-amd64`).

**Prima: `20adb5f9-amd64` (2.28.0-dev.16)** dal 30-11-2026, su richiesta del maintainer («procedi» a
squash, dev.16, push e gateway): la scheda Git come un browser di file e le quattro correzioni del collaudo della dev.13
sul WP630. Build amd64 e arm64, una gamba alla volta (11 min 30 s + 11 min 23 s). Sequenza solita da
`ut1-HP-EliteBook-850-G6`, copia `sws-gateway.container.prima-2.28dev16`, `podman rm -f` di `sws-p---CasaDomotica`
(il suo stop ha superato i 10 s di podman ed è finito con SIGKILL: girava ancora la dev.15). Verificato: gateway
`healthy` su `20adb5f9`, `SWS_VERSION` = 2.28.0-dev.16, radice 200, `/health` «ok», nessun errore nel journal. Ripiego
la dev.15 (`545ee85e-amd64`).

Prima: **Versione in esecuzione: `545ee85e-amd64` (2.28.0-dev.15)** dal 30-11-2026, su richiesta del maintainer («sì» alla
dev.15): la scheda Git per flusso di lavoro. Build della sola gamba amd64. Sequenza solita, copia
`sws-gateway.container.prima-2.28dev15`, `podman rm -f` di `sws-p---CasaDomotica`. Verificato: gateway `healthy` su
`545ee85e`, `SWS_VERSION` = 2.28.0-dev.15, radice 200, `/health` «ok». Ripiego la dev.14 (`d400a1d5-amd64`).

Prima: **Versione in esecuzione: `d400a1d5-amd64` (2.28.0-dev.14)** dal 30-11-2026, su richiesta del maintainer («ok» al
push e alla dev.14): l'assistente dei simboli che disegna sempre con `disegna_simbolo`. Build della sola gamba amd64
(la dev.13 aveva esaurito la RAM con due gambe insieme). Sequenza solita, copia `sws-gateway.container.prima-2.28dev14`,
`podman rm -f` di `sws-p---CasaDomotica` (era aperto). Verificato: gateway e CasaDomotica `healthy` su `d400a1d5`,
`SWS_VERSION` = 2.28.0-dev.14, radice 200, `/health` «ok». Ripiego la dev.13 (`7cdf2e5a-amd64`).

Prima: **Versione in esecuzione: `7cdf2e5a-amd64` (2.28.0-dev.13)** dal 30-11-2026, su richiesta del maintainer («sì» al
gateway dopo la build): le anomalie della dev.12 e il valore nei simboli. Build ripresa da `ufficio` (la prima si era
fermata a metà). Sequenza solita, copia `sws-gateway.container.prima-2.28dev13`. Verificato: gateway `healthy` su
`7cdf2e5a`, `SWS_VERSION` = 2.28.0-dev.13, radice 200, `/health` «ok»; nessun container di progetto acceso in quel
momento. Ripiego la dev.12 (`0fc748cc-amd64`).

Prima: **Versione in esecuzione: `0fc748cc-amd64` (2.28.0-dev.12)** dal 29-11-2026, su richiesta del maintainer («sì, squash,
dev.12, push e gateway»): le foto del simbolo nella chat dell'assistente (sessione 3 del piano dell'assistente dei
simboli). Copia del quadlet di prima in `sws-gateway.container.prima-2.28dev12`, poi `daemon-reload` e `restart`.
Verificato: gateway e `katodo-Pompa` `healthy` su `0fc748cc`, `SWS_VERSION` = 2.28.0-dev.12, radice 200, `/health`
«ok». Ripiego la dev.11 (`0a382540-amd64`).

**Prima:** `0a382540-amd64` (2.28.0-dev.11) dal 29-11-2026, su richiesta del maintainer («Ok» a
squash, dev.11, push e gateway): le correzioni del collaudo della dev.10 (lo schermo che ripiega su LVGL, il dito sul
trend, il falso conflitto di Protocols, le frasi di «Connetti»). Copia del quadlet di prima in
`sws-gateway.container.prima-2.28dev11`, poi `daemon-reload` e `restart`. Verificato: gateway e container dei progetti
su `0a382540`, `SWS_VERSION` = 2.28.0-dev.11, radice 200, `/health` «ok». Ripiego la dev.10 (`1e1075a2-amd64`).

**Prima:** `1e1075a2-amd64` (2.28.0-dev.10) dal 29-11-2026, su richiesta del maintainer («sì,
squash, dev.10, push e gateway»): la media pesata nella KPI (`show_mean`) e le correzioni del collaudo del 29-11 (il
trend col dito, la rampa da 0, la scheda Protocols prima del progetto, «Più tardi»). Copia del quadlet di prima in
`sws-gateway.container.prima-2.28dev10`, poi `daemon-reload` e `restart`. Verificato: gateway, `katodo-Pompa` e
`collaudo-2911-rinominato` `healthy` su `1e1075a2`, `SWS_VERSION` = 2.28.0-dev.10, radice 200, `/health` «ok». Ripiego
la dev.9 (`f7580543-amd64`).

**Prima:** `f7580543-amd64` (2.28.0-dev.9) dal 28-11-2026, su richiesta del maintainer («Si» a
squash, dev.9, push e gateway): l'uscita entro 8 s, lo storico su cambio, le medie pesate sul tempo. Sequenza solita da
`ufficio`, copia `sws-gateway.container.prima-2.28dev9`. Verificato: gateway, `katodo-Pompa` e `CasaDomotica
(TC620_Verticale)` `healthy` su `f7580543`, `SWS_VERSION` = 2.28.0-dev.9, radice 200, `/health` «ok». Ripiego la dev.8
(`8d9a6b27-amd64`). Stesso giorno: `history_min_interval_ms: 60000` sui tag host dei 12 progetti con una sorgente host
(copia `project.yaml.prima-host-intervallo-20261128` accanto a ognuno).

Prima: **Versione in esecuzione: `8d9a6b27-amd64` (2.28.0-dev.8)** dal 28-11-2026, su richiesta del maintainer («sì, pusha e
porta il gateway alla dev.8»): le correzioni del collaudo della dev.7 (il Bad sui faceplate, il «?» vicino alle lettere,
la conferma del canale con la versione, niente falso «non riuscito»). Sequenza solita da `ufficio`: copia maestra e
macchina uguali, `podman pull`, copia `sws-gateway.container.prima-2.28dev8`, `sed` del commit, `daemon-reload`,
`restart`. Verificato: gateway, `katodo-Pompa` e `CasaDomotica (TC620_Verticale)` `healthy` su `8d9a6b27`,
`SWS_VERSION` = 2.28.0-dev.8, radice 200, `/health` «ok». Ripiego la dev.7 (`325860b5-amd64`).

Prima: **Versione in esecuzione: `325860b5-amd64` (2.28.0-dev.7)** dal 28-11-2026, su richiesta del maintainer («sì, esatto»
dopo «porto anche il gateway alla dev.7?»): il Bad visibile di default (grigio, «?» e pallino rosso). Sequenza solita da
`ufficio`, copia `sws-gateway.container.prima-2.28dev7`. Verificato: gateway, `katodo-Pompa` e `CasaDomotica
(TC620_Verticale)` `healthy` su `325860b5`, `SWS_VERSION` = 2.28.0-dev.7, radice 200, `/health` «ok». Ripiego la dev.6
(`f17278e5-amd64`).

Prima: **Versione in esecuzione: `f17278e5-amd64` (2.28.0-dev.6)** dal 27-11-2026, su richiesta del maintainer («a build finita
aggiorna anche il gateway alla dev.6»): la prima immagine sulla base `sws-base:2026.11.1` (i primi due strati sono
quelli della base) e la scelta della versione a tendina. Sequenza solita da `ufficio`: copia maestra e macchina uguali,
`podman pull`, copia `sws-gateway.container.prima-2.28dev6`, `sed` del commit, `daemon-reload`, `restart`. Verificato:
gateway, `katodo-Pompa` e `CasaDomotica (TC620_Verticale)` `healthy` su `f17278e5`, `SWS_VERSION` = 2.28.0-dev.6,
radice 200, `/health` «ok». Ripiego la dev.5 (`4d3a2687-amd64`).

Prima: **Versione in esecuzione: `4d3a2687-amd64` (2.28.0-dev.5)** dal 27-11-2026, su richiesta del maintainer («sì squash,
dev.5, push e gateway»): le due anomalie del collaudo della dev.4 (la casella degli utenti che ricorda il «no», il
testo di «stesso impianto»). Sequenza solita da `ut1-HP-EliteBook-850-G6`, copia `sws-gateway.container.prima-2.28dev5`.
Verificato: gateway e container dei progetti su `4d3a2687`, `SWS_VERSION` = 2.28.0-dev.5, radice 200, `/health` «ok».
Ripiego la dev.4 (`f270f587-amd64`).

Prima: **Versione in esecuzione: `f270f587-amd64` (2.28.0-dev.4)** dal 27-11-2026, su richiesta del maintainer («sì aggiorna il
gateway»): l'identità d'impianto e il deploy con un altro nome, il Save nella testata, il tema chiaro dell'IDE. Sequenza
solita da `ut1-HP-EliteBook-850-G6`: copia maestra e macchina uguali, `podman pull`, copia
`sws-gateway.container.prima-2.28dev4`, `sed` del commit, `daemon-reload`, `restart`. Verificato: gateway,
`katodo-Pompa` e `CasaDomotica (TC620_Verticale)` su `f270f587`, `SWS_VERSION` = 2.28.0-dev.4, radice 200, `/health`
«ok». Ripiego la dev.3 (`183e33d4-amd64`).

Prima: **Versione in esecuzione: `183e33d4-amd64` (2.28.0-dev.3)** dal 26-11-2026, 18:59, su richiesta del maintainer («ok a
squash push e gateway»): la versione fissata e il blocco di versione della console (rotte
`/api/amministrazione/pannelli/:nome/blocco` e `/api/amministrazione/versioni`), più le correzioni del collaudo sul
PLX800. La dev.2 non è mai andata sul gateway. Sequenza solita da `ut1-HP-EliteBook-850-G6`: copia maestra e macchina
uguali, `podman pull`, copia `sws-gateway.container.prima-2.28dev3`, `sed` del commit, `daemon-reload`, `restart`.
Verificato: gateway e `katodo-Pompa` `healthy` su `183e33d4`, `SWS_VERSION` = 2.28.0-dev.3, radice 200, `/health` «ok»,
tunnel di `tc620-garage` riaperto; WP630 e PLX800 erano spenti (ufficio, sera). Ripiego la dev.1 (`cdc0e8bd-amd64`).

Prima: **Versione in esecuzione: `cdc0e8bd-amd64` (2.28.0-dev.1)** dal 26-11-2026, 12:52, su richiesta del maintainer («aggiorna
il gateway alla dev.1»): il firewall dei dispositivi, con il proxy `/api/remote/firewall` per l'IDE del cloud. Sequenza
solita, la prima dal portatile `ut1-HP-EliteBook-850-G6` (alias `sws-vps` in `~/.ssh/config`): copia maestra e macchina
uguali, `podman pull`, copia `sws-gateway.container.prima-2.28dev1`, `sed` del commit, `daemon-reload`, `restart`.
Verificato: gateway e i due progetti `healthy` su `cdc0e8bd`, `SWS_VERSION` = 2.28.0-dev.1, radice 200, `/health` «ok», i
tre tunnel riaperti (plx800, wp630-ufficio, tc620-garage). Subito dopo il riavvio, per meno di un minuto, il journal ha
segnato `ws verso il progetto non aperto: 404` per WP630_DemoTY570: una scheda dell'IDE aperta con il token di prima,
poi più niente. Ripiego la 2.27.0 (`17d41858-amd64`).

Prima: **Versione in esecuzione: `17d41858-amd64` (2.27.0, release)** dal 25-11-2026, 21:15: la prima release dopo la 2.25.2,
con il lavoro della 2.26 e della 2.27 e il cambio di canale dall'IDE. Sequenza solita da elitedesk: `diff` fra la copia
maestra e la macchina (uguali), `podman pull`, copia `sws-gateway.container.prima-2.27.0`, `sed` del commit in `Image=` e
`--gateway-immagine`, `daemon-reload`, `restart sws-gateway`. Verificato: gateway `healthy`, `SWS_VERSION` = 2.27.0,
radice 200, `/health` «ok», nessun errore nel journal, `check_gateway_immagine` verde. Ripiego la dev.4
(`a570b64b-amd64`). Tiny TY: `latest.txt` = 2.27.0 (sha256 `2cc653ad…`).

Prima: **Versione in esecuzione: `a570b64b-amd64` (2.27.0-dev.4)** dal 25-11-2026: le correzioni del collaudo della dev.3 sul
PLX800 (pagina del pannello ferma dopo «Elimina», faceplate stirati da «Cambia risoluzione», rinomina nel cloud). Sequenza
solita, copia `sws-gateway.container.prima-dev4`; gateway `healthy`, `SWS_VERSION` = 2.27.0-dev.4, radice 200, `/health`
«ok», `check_gateway_immagine` verde. Ripiego la dev.3 (`8a257875-amd64`). La build è partita da un worktree fermo sul
tag (`tmp/wt-dev4`), perché un'altra sessione aveva già committato su `main` dopo il tag.

Prima: **Versione in esecuzione: `8a257875-amd64` (2.27.0-dev.3)** dal 24-11-2026: la prima dev costruita da `main` dopo lo
squash dell'assistente dei simboli e dei residui della rc.30. Sequenza solita, copia `sws-gateway.container.prima-dev3`;
gateway `healthy`, `SWS_VERSION` = 2.27.0-dev.3, radice 200, `/health` «ok». Ripiego la dev.2 (`c0c640ab-amd64`).

Prima: **Versione in esecuzione: `c0c640ab-amd64` (2.27.0-dev.2)** dal 24-11-2026, su richiesta del maintainer («Fai push
e dev2»): costruita dal ramo `fix/rc30-leftovers` (annidato sui due rami dell'assistente dei simboli) prima dello
squash. Contiene i residui della rc.30, le scelte riviste e l'assistente dei simboli, sessioni 1 e 2. Sequenza solita,
copia `sws-gateway.container.prima-dev2`; gateway `healthy`, `SWS_VERSION` = 2.27.0-dev.2, radice 200, `/health` «ok».
Ripiego la dev.1 (`b6061e89-amd64`).

Prima: **Versione in esecuzione: `b6061e89-amd64` (2.27.0-dev.1)** dal 24-11-2026 mattina, su richiesta del maintainer
(«fai il push e aggiorna sws.soligo.net»): la prima dev della 2.27, **costruita dal ramo
`feat/symbol-assistant-interview` prima dello squash** (`SWS_BUILD_FUORI_RAMO=1`), per collaudare l'assistente dei
simboli nell'IDE del cloud. Contiene tutta la rc.30 (riportata in `main`). Da qui il cloud **non segue più le rc
della 2.26**, finché non lo si riporta. Sequenza solita, copia `sws-gateway.container.prima-dev1`; gateway `healthy`,
`SWS_VERSION` = 2.27.0-dev.1, radice 200, `/health` «ok». Ripiego la rc.30 (`a0bff2eb-amd64`).

Prima: **Versione in esecuzione: `a0bff2eb-amd64` (2.26.0-rc.30)** dal 23-11-2026, 22:55: le correzioni dei collaudi del 23-11
(WP630: qualità dei tag calcolati, trend con il Bad, barra «progetto cambiato», doppio deploy, editor dei simboli;
PLX800: la rotazione e la sessione del progetto chieste prima del deploy, pagina Utenti, registro delle scritture dal
viewer). Chiesto dal maintainer: «se fai una rc30 aggiorna anche sws.soligo.net». Sequenza solita da elitedesk: `diff`
fra la copia maestra e la macchina (uguali), `podman pull`, copia `sws-gateway.container.prima-rc30`, `sed` del commit in
`Image=` e `--gateway-immagine`, `daemon-reload`, `restart sws-gateway`. Verificato: gateway `healthy`, `SWS_VERSION` =
2.26.0-rc.30, radice 200, `/health` «ok», nessun errore nel journal. Tolte la rc.28 (`2976b407-amd64`) e la rc.27
(`f863349f-amd64`); ripiego la rc.29. Tiny TY: `latest.txt` = rc.30 (sha256 `0163012e…`).

Prima: **Versione in esecuzione: `02f6de07-amd64` (2.26.0-rc.29)** dal 23-11-2026, notte: le correzioni del collaudo della
rc.28, l'utente corrente, gli effetti dei simboli rifatti, l'editor dei simboli in una finestra sua. Sequenza solita,
copia `sws-gateway.container.prima-rc29`; gateway `healthy`, `SWS_VERSION` = 2.26.0-rc.29, radice 200, `/health` «ok».
Ripiego la rc.28. **CasaDomotica modificata a mano** (benvenuto nella cornice, ruolo della funzione delle tapparelle, la
stufa con fiamma e fumo): copie in `~/sws-vps/backup-prima-di-rc29/`. Tiny TY: `latest.txt` = rc.29 (sha256 `f1d26a87…`).

Prima: **Versione in esecuzione: `2976b407-amd64` (2.26.0-rc.28)** dal 22-11-2026, sera: le anomalie piccole del collaudo
della rc.23 (Modbus e la sessione che cade, il registro, il parametro `state` tradotto, la scadenza dell'IA nel cloud).
Copia `sws-gateway.container.prima-rc28`; gateway e CasaDomotica `healthy`, `SWS_VERSION` = 2.26.0-rc.28, radice 200,
`/health` «ok». Tolta la rc.26 (`c3180ab9-amd64`); ripiego la rc.27. Tiny TY: `latest.txt` = rc.28 (sha256 `aa19cfdf…`).

Prima: **Versione in esecuzione: `f863349f-amd64` (2.26.0-rc.27)** dal 22-11-2026, 13:35: le correzioni dell'editor dei
simboli (la tela vuota con la foto, lo strato di destinazione, le colonne, il perché di Kimi muto), la prima rc
costruita con `build_rc.sh` da `release/2.26` e la prima che legge la versione da fuori del binario (`SWS_VERSION`:
gateway e CasaDomotica dichiarano 2.26.0-rc.27, verificato). Sequenza solita, copia `sws-gateway.container.prima-rc27`.
Gateway e CasaDomotica `healthy`, radice 200, `/health` «ok». Tolta la rc.25 (`e4167f8f-amd64`); ripiego la rc.26.
Tiny TY: `latest.txt` = rc.27 (sha256 `2a9195e8…`). **Da qui `sws.soligo.net` segue le rc della 2.26** (da
`release/2.26`), non le dev della 2.27, finché non c'è il portale di sviluppo.

Prima: **Versione in esecuzione: `c3180ab9-amd64` (2.26.0-rc.26)** dal 22-11-2026, 09:25: l'editor dei simboli nello stile
dell'IDE (intestazione, barra, icone, sezioni richiudibili). Sequenza solita (`podman pull`, copia
`sws-gateway.container.prima-rc26`, `sed` del commit in `Image=` e `--gateway-immagine`, `daemon-reload`, `restart
sws-gateway`). Verificato: gateway `healthy`, CasaDomotica ripartita sull'immagine nuova, radice 200, `/health` «ok».
Tolta l'immagine della rc.23 (`3e9e1d6c-amd64`); resta la rc.25 come ripiego. Pacchetto del Tiny TY: `latest.txt` =
rc.26 (sha256 `1481e012…`).

Prima: **Versione in esecuzione: `e4167f8f-amd64` (2.26.0-rc.25)** dal 21-11-2026, 23:20: le anomalie del collaudo della
rc.23 (maniglie degli angoli, simbolo nuovo con nome e misura, «Genera foto» con `gpt-image-2`, il clic sul disegno
vecchio che faceva crollare l'IDE). La rc.24 (`32e372fb`) è stata pubblicata ma il gateway non l'ha mai fatta girare:
si è passati direttamente alla rc.25 per non interrompere due volte il maintainer, che lavorava nell'IDE del cloud.
Sequenza solita: `diff` fra la copia maestra e la macchina (uguali), `podman pull`, copia
`sws-gateway.container.prima-rc25`, `sed` del commit in `Image=` e `--gateway-immagine`, `daemon-reload`, `restart
sws-gateway`. Verificato: gateway e CasaDomotica `healthy`, radice 200, `/health` «ok», `check_gateway_immagine` verde.
Tolta l'immagine della rc.22 (`1d4d5e380-amd64`); resta la rc.23 come ripiego.

Prima: **Versione in esecuzione: `3e9e1d6c-amd64` (2.26.0-rc.23)** dal 21-11-2026 pomeriggio: i sedici rami del 20-22-11
(gruppi 1 e 2: lock, «Salva come», sorgenti, sandbox, foto e libreria dei simboli, 2FA, LDAP, effetti). Questa riga
mancava: la sessione di allora non aveva aggiornato il file. Copia del quadlet `.prima-rc23`.

Prima: **Versione in esecuzione: `1d4d5e380-amd64` (2.26.0-rc.22)** dal 20-11-2026, 17:45: l'editor dei simboli (fasi 1 e
2), la libreria immagini, l'assistente che chiede prima di lavorare, gli sfondi alla misura della pagina. Sequenza
solita, nessun cambio di configurazione: `diff` fra la copia maestra e la macchina (uguali), `podman pull` dell'immagine
nuova, copia `sws-gateway.container.prima-rc22-2026-11-20`, `sed` del commit in `Image=` e `--gateway-immagine`, `scp`,
`daemon-reload`, `restart sws-gateway`. Verificato: gateway `healthy`, radice 200, `/health` «ok»,
`check_gateway_immagine` verde. Tolta l'immagine della rc.20 (`83ea9555-amd64`); resta la rc.21 come ripiego.

Prima: **Versione in esecuzione: `fe8c71338-amd64` (2.26.0-rc.21)** dal 18-11-2026, 19:52: le sessioni 1-3 del CRA e l'IA a
scelta del cliente. Tre cambi insieme, con un solo riavvio (fermo di un secondo):
- **l'immagine**, nella copia maestra del quadlet e poi sulla macchina (`Image=` e `--gateway-immagine`);
- **il segreto del gateway cambiato** (CRA, D10): fino alla rc.20 stava nell'ambiente di ogni container di progetto, e
  chi lo leggeva da dentro un progetto poteva farsi passare per il gateway. Il vecchio è in
  `gateway-config/segreto_gateway.vecchio-2026-11-18`; all'avvio il gateway ha creato il nuovo e `container_key`, da cui
  ricava il segreto di ogni container. I token dei pannelli abbinati sono un HMAC di quel segreto: **i tre pannelli
  vanno riabbinati** (procedura in `docs/archive/2026-11-18-cra-2-isolamento-cloud-e-sandbox.md`, «Il rilascio»). Il
  file vecchio si cancella a riabbinamento finito; rimetterlo al suo posto e riavviare riporta tutto com'era;
- **il tetto di CPU dei progetti** (CRA, D21): `~/.config/systemd/user/user.slice.d/50-sws-projects.conf`
  (`CPUQuota=150%`, copia maestra in `deploy/vps/user-systemd/`), poi `systemctl --user daemon-reload`. I container
  dei progetti stanno nella `user.slice` del gestore utente, gateway e Traefik nella `app.slice`: tutti i progetti
  insieme hanno al massimo 1,5 core dei 2, e al gateway resta sempre mezzo core. Ogni progetto ha poi il suo tetto di un
  core, messo dal gateway. Verifica: `cpu.max` della `user.slice` → `150000 100000`.

Copia di prima (quadlet e tutta `gateway-config`) in `~/sws-vps/backup-prima-di-rc21-2026-11-18/`, file nuovi passati
da `~/sws-vps/staging-rc21/`. Verificato: gateway `healthy`, radice e `/health` 200, `check_gateway_immagine` verde,
`segreto_gateway` e `container_key` nuovi in `0600`, il container di progetto vecchio non più in giro. Le rc.18, 19 e 20
sono passate di qui con la sequenza solita senza una riga in questo file (i commit `chore(vps)`). Ripiego
`83ea9555-amd64` (rc.20), che però vuole il segreto vecchio.

Prima: **Versione in esecuzione: `a0c11846-amd64` (2.26.0-rc.17)** dal 13-11-2026 mattina: la catena del Tiny TY, il
quadlet 8 dei pannelli, G1, il QR di abbinamento (il gateway lascia abbinare ogni membro a una sua azienda, `GET
/api/pannelli/in-attesa/:codice`). Stessa sequenza (copia `.prima-rc17-2026-11-13`, `podman pull`, `sed` del sha in
`Image=` e `--gateway-immagine`, `scp`, `daemon-reload`, `restart sws-gateway`). Verificato: gateway `healthy`, radice
200, la rotta nuova risponde 401 senza sessione, quadlet uguale al repo (`md5sum`). Ripiego `671f67fd-amd64` (rc.16).

Prima: **Versione in esecuzione: `671f67fd-amd64` (2.26.0-rc.16)** dal 12-11-2026 sera: «mai ricevuto» sui due motori,
segnaposto `{{sys:…}}`, battito su `/ws/tags`, «Commuta» su ON/OFF, manuale pubblico. Stessa sequenza della rc.15 (copia
del quadlet `.prima-rc16-2026-11-12`, `podman pull`, `sed` del sha in `Image=` e `--gateway-immagine`, `scp`,
`daemon-reload`, `restart sws-gateway`). Verificato: gateway `healthy`, radice 200, quadlet uguale al repo (`md5sum`).
Ripiego `100b952c-amd64` (rc.15).

Prima: **Versione in esecuzione: `100b952c-amd64` (2.26.0-rc.15)** dal 12-11-2026 mattina: «Aggiorna ora» staccato dalla
richiesta, parità LVGL (due giri), comandi critici su LVGL, zip 9, «Disabilita TLS», le etichette vecchie fuori
dall'immagine. La rc.14 è solo un tag, mai costruita. Stessa sequenza della rc.13; nessun progetto aperto. Verificato:
gateway `healthy`, radice 200, copia del quadlet uguale al repo (`md5sum`). Ripiego `125cec0f-amd64` (rc.13); tolta la
rc.12.

Prima: **Versione in esecuzione: `125cec0f-amd64` (2.26.0-rc.13)** dal 11-11-2026 sera: le anomalie del collaudo della rc.12
(assistente con finestre e testi, pallino di qualità, chat staccata), script Python più leggeri, la chat che pensa,
selezione e gruppi sul canvas, Ctrl+G. Sequenza: copia del quadlet (`.prima-rc13-…`), `podman pull`, `sed` del sha
(`Image=` e `--gateway-immagine` insieme), `daemon-reload`, `restart sws-gateway`; nessun container di progetto
attivo. Verificato: gateway `healthy`, radice 200, copia del quadlet uguale al repo (`md5sum`). Ripiego
`847ccd3f-amd64` (rc.12); tolta la rc.11 `e5f58031-amd64`.

Prima: **Versione in esecuzione: `847ccd3f-amd64` (2.26.0-rc.12)** dal 10-11-2026 sera (gateway riavviato alle 21:16 UTC): le
correzioni del collaudo della rc.11 (banco della chat per conversazione, foto della pagina col motore del progetto e
viewer LVGL nell'immagine x86_64 — +28 MB, fasce della cornice, viewer e IDE che aspettano il runtime, anteprima delle
foto), il cron nell'ora del pannello, la posta per azienda, la licenza doppia. Stessa sequenza della rc.11 (pull, `scp`
del quadlet, `daemon-reload`, restart). Verificato: gateway e Montagna `healthy`, radice 200, tunnel di `tc620-garage`
riaperto (il WP630 a quell'ora è spento), `check_gateway_immagine.sh` verde. Ripiego `e5f58031-amd64` (rc.11); tolta la
`be8066eb-amd64` (rc.10); disco 12 GB usati, con le copie giornaliere dei dati.

Prima: **Versione in esecuzione: `e5f58031-amd64` (2.26.0-rc.11)** dal 10-11-2026, 10:10 (09:10 UTC nel journal): la rc.10 più
«Aggiorna ora» che non parte due volte (il runtime prenota l'aggiornamento e risponde 409 al secondo clic) e `rusqlite` 0.41.
Quadlet aggiornato da `deploy/vps/quadlet/` (`Image=` e `--gateway-immagine` insieme), copia sul server identica al repo
prima e dopo (`md5sum`). Sequenza: `podman pull` dell'immagine, `scp` del quadlet, `systemctl --user daemon-reload`,
`systemctl --user restart sws-gateway.service`. Verificato: gateway `healthy` in 45 s, radice 200, il gateway ha rifatto
da sé il container di CasaDomotica sulla stessa immagine («container di progetto su un'immagine vecchia: lo rifaccio»),
tunnel di `tc620-garage` e `wp630-ufficio` riaperti da soli in un secondo, `check_gateway_immagine.sh` verde. Tenuta come
ripiego la `be8066eb-amd64` (rc.10); tolta la `17ae0a1f-amd64` (rc.9); disco a 8,9 GB usati.

Prima: **Versione in esecuzione: `be8066eb-amd64` (2.26.0-rc.10)** dal 09-11-2026, 20:42: il viewer leggero (mini tendenze
a secchielli, ridisegno mirato, valori una volta per fotogramma), la fascia «Dati in ritardo», le attese del login,
l'occhio sui campi password. Quadlet aggiornato da `deploy/vps/quadlet/` (`Image=` e `--gateway-immagine` insieme),
dopo un `diff` con la copia sul server, che era uguale alla rc.9. Verificato: gateway `healthy`, radice 200, tunnel di
`tc620-garage` riaperto da solo, `check_gateway_immagine.sh` verde. Tenuta come ripiego la `17ae0a1f-amd64` (rc.9);
tolte la `288b6e4e-amd64` (rc.8) e la `2.25.1-amd64`; disco a 9,0 GB usati.

Fra il 06-11 e il 08-11-2026 il VPS ha seguito le `2.26.0-rc.2` … `rc.9` (`f4627806`, `57af9904`, `288b305e`,
`9a7fcd98`, `fb36fa4f`, `288b6e4e`, `17ae0a1f`): i passaggi stanno in `STATUS.md` del repo, qui non erano stati
annotati.

Prima: **Versione in esecuzione: `2.25.1-amd64`** dal 05-11-2026, 08:20: le anomalie del collaudo 2.25.0 (chat e registro in
una finestra a parte che nel cloud parlano col progetto, menù di pagina col nome tradotto), le regole R6/R7/R8 su tutti
i template, il lucchetto col ruolo che serve. Quadlet, `identita.db` e `audit.jsonl` di prima in
`~/sws-vps/backup-prima-di-2.25.1/`; immagine scaricata prima del riavvio (ID `01e4377d94c3`, lo stesso costruito su
theobroma). Verificato: gateway `healthy` sulla 2.25.1 (log «SWS runtime starting, version 2.25.1»), radice, `/health`
e `/api/identita/stato` 200, tunnel di `tc620-garage` riaperto da solo. Tenuta come ripiego la `2.25.0-amd64`, tolta
la `2.24.1-amd64`; disco a 8,9 GB usati.

Prima: **Versione in esecuzione: `2.25.0-amd64`** dal 04-11-2026, 16:50: l'assistente IA che disegna i simboli e compone il
sinottico, il menù IA con un modello per scopo, gli sfondi in due passi, le foto negli `image` anche su LVGL, il template
«Montagna — fotovoltaico e idroelettrico». Quadlet, `identita.db` e `audit.jsonl` di prima in
`~/sws-vps/backup-prima-di-2.25.0/`; immagine scaricata prima del riavvio. Verificato: gateway `healthy` sulla 2.25.0
(log «SWS runtime starting, version 2.25.0»), radice, `/health` e `/api/identita/stato` 200, tunnel di `wp630-ufficio` e
`tc620-garage` riaperti da soli, `montagna-rinnovabile` fra i template del container. Tenuta come ripiego la
`2.24.1-amd64`, tolta la `2.24.0-amd64`; disco a 8,9 GB usati.

Prima: **Versione in esecuzione: `2.24.1-amd64`** dal 02-11-2026 sera: la release di correzioni dopo la 2.24.0. Quadlet di prima
in `~/sws-vps/backup-prima-di-2.24.1/`; verificato: radice e /health 200, gateway healthy, CasaDomotica rifatto sulla
nuova immagine. Tenuta come ripiego la `2.24.0-amd64`; tolte tutte le altre immagini di SWS (le commit del 02-11 e le
release fino alla 2.23.8), il disco è passato da 11 a 9,1 GB usati.

Prima: **Versione in esecuzione: `03919934-amd64`** dal 02-11-2026 pomeriggio: la `0b7d2135` più il ramo `feat/unita-dal-tag`
(membri delle variabili strutturate in Tag, Tipi nella colonna Tag, unità del tag precompilata negli oggetti).
Verificato: radice 200, gateway healthy, CasaDomotica rifatto, tunnel di `tc620-garage` e `wp630-ufficio` riaperti.

Prima: **Versione in esecuzione: `0b7d2135-amd64`** dal 02-11-2026, 13:05: la `c1e5e728` più il template «Slider — stili e modi»
(ramo `feat/template-demo-slider`). Verificato: radice 200, gateway healthy, `demo-slider` fra i template del
container, tunnel di `tc620-garage` e `wp630-ufficio` riaperti da soli.

Prima: **Versione in esecuzione: `c1e5e728-amd64`** dal 02-11-2026, 11:40: la 2.24.0 più il ramo `fix/riabbinare-dal-cloud`
(un pannello con utenti si riabbina dal cloud, la console segna chi è da riabbinare, istruzioni di aggiornamento coi
menù giusti, Installazione nel cloud coi comandi per il pannello). Quadlet della 2.24.0 in
`~/sws-vps/backup-prima-di-f66fd7ba/`; verificato: radice 200, gateway healthy, CasaDomotica e collaudo-slider-compresso
rifatti sull'immagine nuova, tunnel di `tc620-garage` e `wp630-ufficio` riaperti da soli. Prima `f66fd7ba-amd64`
dalle 10:40, e prima ancora la `2.24.0-amd64`.

Prima: **Versione in esecuzione: `2.23.8-amd64`** dal 01-11-2026: la release con l'IDE in stile VS Code e il pannello proprietà
riordinato. Quadlet di prima in `~/sws-vps/backup-prima-di-2.23.8/`; verificato: radice e /health 200, un file mancante 404,
CasaDomotica rifatto sulla nuova immagine. Tenuta come ripiego la `8f204595-amd64`, tolte le immagini di commit più vecchie.
Prima `8f204595-amd64` dal 31-10-2026, 20:46: il bordo del pannello proprietà segue il mouse.
Prima `f8724665-amd64` dalle 19:08: lo slider senza tag è inerte.
Prima `aa5317d8-amd64` dalle 18:20: il «-» da tastiera nei campi numerici.
Prima `985edd4e-amd64` dalle 17:05: Ctrl+Z per modifica e non per tasto, la
molla dello slider senza scatto. Prima `82209793-amd64` dalle 12:30: lo stesso freno su tutti i selettori
colore dell'editor. Prima `bf9843ea-amd64` da mezzogiorno: la `76aecffb` più il selettore
colore che scrive al massimo ogni 100 ms. La `76aecffb-amd64` (2.23.8-rc.1 più la lettura degli ZIP compressi), dal
31-10-2026 mattina: lo slider nuovo (fasi 1-6), il resto del ramo C (schema identità 6, chiusura
dell'account, inattività, registro a 12 mesi). Prima del cambio: copia di `identita.db`,
`audit.jsonl` e del quadlet in `~/sws-vps/backup-prima-di-76aecffb/`. Verificato dopo il riavvio:
gateway `healthy`, radice 200, tunnel di `tc620-garage` riaperto da solo.

Prima `2.23.7-amd64`, dal 29-10-2026 sera: lo schermo del pannello dal
cloud (`/schermo/<pannello>/`, col biglietto monouso e il cookie `sws_schermo`) e la disponibilità
delle sorgenti. Verificato dopo il riavvio: radice e `/health` 200, `/schermo/<pannello>/` senza
cookie 401, il tunnel di `tc620-garage` riaperto da solo, il container di CasaDomotica rifatto
sulla nuova immagine. Prima `2.23.6-amd64` dal 28-10-2026 sera, `2.23.5-amd64` dal 28-10,
`195e8c72-amd64` dalla notte del 27-10, `ed9d47b5-amd64` dalla sera del 26-10 e `2.23.0-amd64`
dallo stesso giorno.

> **Il gateway si tiene sempre all'ultima immagine costruita**, senza aspettare che qualcuno lo
> chieda: il maintainer lavora sempre da `sws.soligo.net`, e un IDE indietro mostra difetti che
> non esistono. Il 26-10 ha segnalato frasi italiane in un'interfaccia inglese: era la 2.21.0 sul
> VPS contro la correzione uscita nella 2.21.1.

**Prima**, `2.21.1-amd64` per poche ore lo stesso 26-10-2026; prima ancora dal 23-10-2026
(`2.16.2-amd64`, e prima `2.16.0-rc.1-amd64`).

Con la 2.16.2 il gateway aveva preso il cambio di porte del pannello — che però **non lo tocca**:
il gateway e i container dei suoi progetti restano sulla 8444, interna alla rete del VPS.
L'`HEALTHCHECK` dell'immagine, passato a 7443/7444 con tutto il resto, da quella versione prova
anche la 8444: senza, l'immagine usata come gateway sarebbe risultata «unhealthy» per sempre. Dalla
2.20.0 quel controllo prova **anche HTTPS** su tutte e tre le porte, il che qui non cambia niente
(il gateway parla in chiaro dietro Traefik) ma non fa danno.

**Col salto alla 2.20.0 la macchina ha preso anche una correzione che aveva saltato.** Il 23-10 si
è scoperto che il quadlet sul server era rimasto indietro rispetto alla copia maestra: gli
mancavano le sei righe `Label=net.soligo.sws.…=` aggiunte il 22-10, quelle che tolgono dal
container le etichette delle Novità. Sono 4 717 byte di testo che podman riscrive dentro **ogni**
evento mandato al journal, e il controllo di salute ne produce due ogni 30 secondi: misurato,
il 71 % di journal in meno per ciclo. Da questo giro il file sulla macchina è di nuovo una copia
esatta di quello nel repo, ed è il modo in cui va tenuto.

**Come si aggiorna.** L'immagine è inchiodata al commit, quindi `podman-auto-update` **non** la
tocca: è voluto, perché il gateway e i container dei progetti devono essere la stessa versione e
un tag mobile li farebbe divergere a metà aggiornamento. Si cambia `Image=` **e**
`--gateway-immagine` insieme nel quadlet, poi `systemctl --user daemon-reload` e
`restart sws-gateway`.

## La stabilità del tunnel, misurata (23-10-2026)

Quattro giorni di journal del gateway, due pannelli collegati. **La misura va fatta per pannello**:
letti insieme, gli eventi dei due si mescolano in una storia che non è di nessuno dei due — ci sono
cascato la prima volta, e il risultato sembrava l'opposto di quello che è.

| | `tc620-garage` | `wp630-ufficio` |
|---|---|---|
| finestra | 19-10 17:58 → 23-10 18:46 | 19-10 13:26 → 23-10 11:02 |
| tempo aperto | **3 g 6h09m** | 23h44m |
| tratta più lunga | 22h45m | 8h55m |
| interruzioni | **7, tutte < 5 min** | 9: cinque brevi, **quattro lunghe** |
| mediana delle brevi | 50 s | 29 s |
| la peggiore breve | 2m13s | 46 s |

**Il TC620 è stabile, e il test si chiude lì.** Sette interruzioni in quattro giorni, tutte
richiuse da sole, nessuna oltre 2m13s, nessun intervento. Era aperto **ininterrottamente da 18h32m**
quando l'aggiornamento alla 2.20.0 ha riavviato il gateway — e si è ricollegato in **2 secondi**.
L'unica chiusura non spontanea di tutta la finestra è stata quella.

**Il WP630 ha quattro interruzioni lunghe** (23h06m, 16h16m, 15h21m, 15h05m) e tutte e quattro
vanno da metà pomeriggio al mattino dopo. La lettura semplice è che il pannello fosse spento; le
sue cinque interruzioni *brevi* hanno la stessa mediana di quelle del TC620, quindi il meccanismo
di riconnessione si comporta uguale. **Ma dal lato del gateway le due cose non si distinguono**, e
questo è un difetto: vedi il seme
[il gateway non dice chi bussa](../../docs/plans/semi/2026-10-24-il-gateway-non-dice-chi-bussa.md).

## Il tunnel dei pannelli (10-10-2026)

`tunnel.soligo.net` risponde: è lo **stesso** container del gateway, con un router Traefik suo
(`~/sws-vps/traefik/dynamic/tunnel.yml`). Un nome diverso per la stessa macchina non è pignoleria:
l'indirizzo del gateway sta **dentro l'immagine del pannello** (decisione 13), e tenerlo separato
da `sws.soligo.net` vuol dire poter spostare un giorno i pannelli su un'altra macchina cambiando
un record DNS, senza toccare i pannelli già installati — che sono esattamente quelli che non si
possono toccare.

I pannelli ammessi stanno in `~/sws-vps/gateway-config/pannelli.yaml` (permessi 600, **contiene
segreti**), una voce per pannello con token e **azienda**. L'azienda decide chi può parlargli: chi
non è di quella prende 404 e non lo vede nemmeno nell'elenco. Il file si legge all'avvio, quindi
dopo averlo cambiato: `systemctl --user restart sws-gateway`.

Provato il 10-10-2026, dal dev server verso la produzione:

```
wss://tunnel.soligo.net/tunnel/v1   senza token            → 401
                                    con token sbagliato    → 401
                                    con token giusto       → «tunnel aperto» sui due lati
https://sws.soligo.net/dev/<pannello>/health  senza sessione → 401
https://sws.soligo.net/dev/mai-visto/health   senza sessione → 401
```

**I timeout lunghi dell'entrypoint `websecure` servono a questo.** Una connessione di pannello per
natura sta zitta per ore, e coi valori predefiniti Traefik la chiuderebbe. Erano già impostati dal
06-10 proprio in previsione.

## Sicurezza dell'accesso (06-10-2026)

Trovato guardando, non sospettato: la macchina riceveva **22 063 tentativi di accesso falliti in
24 ore** — rumore di fondo di Internet, lo subisce qualunque IP pubblico — **e le password erano
attive**, con una password impostata per `debian`. Quindi quel rumore stava davvero provando a
entrare, invece di rimbalzare.

L'inganno da conoscere: `/etc/ssh/sshd_config` diceva `PasswordAuthentication no`, ma
`/etc/ssh/sshd_config.d/50-cloud-init.conf` diceva `yes` — **e vince quello**. Correggere il file
principale avrebbe dato l'illusione di aver risolto. Il valore vero si legge con `sudo sshd -T`,
mai dai file.

- **Password spente**, nel file di cloud-init (quello che vince). Verificato nei due versi: con la
  chiave si entra, con la password «Permission denied (publickey)».
- **L'ordine conta**: prima la chiave del maintainer sul VPS, poi la chiusura. Non si chiude una
  porta restando fuori — prima c'era una sola chiave autorizzata, quella del dev server in ufficio.
- **Prima di ricaricare**: `sudo sshd -t` valida la sintassi. Un errore lì, su una macchina
  raggiungibile solo via SSH, significa console di emergenza. E `reload`, non `restart`: le
  connessioni aperte sopravvivono e restano la rete di sicurezza.

- **Firewall `ufw`**: `deny` in ingresso, aperte solo **22, 80, 443** (IPv4 e IPv6). Scelto `ufw` e
  non nftables grezzo perché `ufw status` si legge in tre righe.
  *Accortezza*: le regole di permesso **prima** dell'accensione. `ufw enable` con la 22 non ancora
  permessa taglia la connessione con cui lo stai dando.
  Verificato da fuori: 22, 80 e 443 rispondono; 9000 e 8000 (porte di Portainer) sono chiuse.

- **`fail2ban`** con `backend = systemd` (Debian 13 tiene i log nel journal) e `banaction = ufw`,
  così i blocchi si vedono in `ufw status` e non in un posto separato. Tre fallimenti in dieci
  minuti → un'ora di blocco.
  *Cosa aggiunge davvero*: con le password spente quegli attacchi non possono riuscire. Serve a non
  sprecare CPU per 22.000 connessioni al giorno, a **tenere i log leggibili** — con quel rumore, il
  giorno che cercherai chi si è collegato davvero non lo troverai — e a coprire i servizi futuri che
  avranno una loro pagina di accesso. Nei primi otto secondi aveva già bloccato un indirizzo.

- **Il journal si tiene 12 mesi** (30-10-2026, **da applicare**): `sistema/90-sws-journal.conf`,
  `MaxRetentionSec=12month` e un tetto di 2 GB. È la metà del «registro delle attività per 12 mesi»
  dell'informativa che il gateway non può fare da sé; l'altra metà, il registro di SWS, si pota nel
  giro quotidiano del gateway. Le due righe per applicarlo stanno in testa al file.

## La copia giornaliera dei dati (10-11-2026)

**Ogni giorno alle 03:15 UTC** `backup-dati.timer` lancia `~/sws-vps/backup-dati.sh` (in git: `deploy/vps/backup-dati.sh` e
`deploy/vps/sistema/backup-dati.*`): copia `gateway-config` (account, audit, posta, pannelli) e `progetti` in
`~/sws-vps/backup-dati/AAAA-MM-GG/`, e **tiene 30 giorni**. Decisione del maintainer del 10-11-2026, dichiarata
nell'informativa privacy. Prima c'era solo `salva-stato.sh` (certificati e Portainer, 14 giorni), che resta.

- I file non cambiati sono link fisici al giorno prima (`rsync --link-dest`). Misurato il 10-11: la prima copia 2,3 GB in
  13 s, la seconda **138 MB** in più (i database vivi). Trenta giorni ≈ 6,5 GB su 27 liberi.
- I 19 database SQLite vivi (quelli col `-wal`: `identita.db` e gli storici dei progetti) si copiano con l'API di backup di
  SQLite (python3), non col file: un'istantanea coerente senza fermare nessuno. `identita.db` copiato: `integrity_check` ok.
- Si scrive in `AAAA-MM-GG.parziale` e si rinomina alla fine; via le cartelle più vecchie di 30 giorni, per nome.
- **Ripristinare**: fermare il gateway (`systemctl --user stop sws-gateway`), copiare la cartella del giorno scelto al posto
  di `gateway-config` o del singolo progetto (`cp -a`), riavviare. Un progetto solo si ripristina anche da fermo il suo
  container.
- **Verifica**: `journalctl --user -u backup-dati.service -o cat | tail -1` dice giorni tenuti e spazio;
  `systemctl --user list-timers | grep backup`.
- La copia sta **sulla stessa macchina**: protegge da errori e cancellazioni, non dalla perdita del VPS. La seconda copia
  remota è il piano `docs/archive/2026-11-10-backup-su-un-secondo-server.md` (fatto il 09-12-2026).

### Correzione e copia esterna (08-12-2026)

- Sul VPS girava ancora lo script del 10-11: l'esclusione di `chiave_segreti`, scritta in git il 15-11, non era mai stata
  copiata sulla macchina. **Una modifica a `backup-dati.sh` vale solo dopo la copia sul VPS**: si verifica con
  `ssh <vps> cat sws-vps/backup-dati.sh | cmp - deploy/vps/backup-dati.sh`. Script aggiornato; quello di prima è in
  `~/sws-vps/backup-dati.sh.prima-2026-12-08`.
- Le cartelle dal 21-11 all'08-12 contengono ancora `chiave_segreti` (18 nomi dello stesso file, uguale all'originale).
  La cancellazione aspetta la conferma del maintainer.
- In `authorized_keys` c'è una chiave in più, per la copia esterna: **sola lettura di `backup-dati`**
  (`rrsync -ro` e `restrict`). Il file di prima è in `~/.ssh/authorized_keys.prima-2026-12-08`.

### La copia esterna dipende da questo: non cambiarlo senza avvisare il maintainer (08-12-2026)

Una copia esterna legge `backup-dati` ogni giorno alle 06:00 italiane. Prima di cambiare una di queste cose, avvisa il
maintainer:

1. il percorso `~/sws-vps/backup-dati` e i nomi delle cartelle, `AAAA-MM-GG`;
2. una cartella prende quel nome solo quando è completa (oggi: `.parziale`, poi `mv`);
3. l'orario, 03:15 UTC: d'estate la copia esterna parte alle 04:00 UTC, quindi restano 45 minuti (oggi la copia dura
   circa 6 secondi);
4. l'utente `debian` legge tutti i file delle cartelle;
5. in ogni cartella c'è almeno un file `*.db`: senza, la copia esterna fallisce;
6. il nome `chiave_segreti`: l'esclusione va per nome. **Un nuovo file segreto nelle cartelle si dichiara**;
7. la riga della chiave di sola lettura in `authorized_keys`, la chiave host SSH, l'indirizzo e la porta del VPS.

Se il **valore** di `chiave_segreti` cambia, avvisa: le copie della chiave fuori dal VPS vanno rifatte.

Finché il maintainer non conferma una copia e un ripristino riusciti, **non fare operazioni irreversibili sui dati del
VPS contando sulla copia esterna**.

## La posta in uscita (26-10-2026)

Configurata dal maintainer dalla console, **Posta**. Vive in
`~/sws-vps/gateway-config/smtp.yaml`, `0600 debian`, e **non sta in git**: contiene una password.

| campo | valore |
|---|---|
| host | `mail.infomaniak.com` |
| porta | `587`, STARTTLS |
| mittente | `login@soligo.net` |
| utente | `mauro@soligo.net` |

È l'SMTP **dell'installazione**, cioè quello che manderà il PIN monouso e la verifica della
registrazione quando ci saranno — vedi
[aprire sws.soligo.net a utenti esterni](../../docs/archive/2026-10-26-aprire-sws-soligo-net.md).
Mittente e utente differiscono, e va bene: sono lo stesso dominio, quindi l'allineamento DMARC
regge.

**Il DNS di `soligo.net` è a posto** (misurato il 26-10-2026, non dedotto):

- SPF `v=spf1 a mx ptr include:spf.infomaniak.ch -all` — Infomaniak autorizzato, e `-all` rifiuta
  tutto il resto;
- DKIM pubblicato, selettore `dkim`;
- DMARC `p=none` con i rapporti a Cloudflare: **solo osservazione**, nessuna imposizione. È una
  scelta, non una dimenticanza — alzarla è una decisione del maintainer, non una pulizia.

**Quello che non è ancora provato**: il maintainer ha verificato che le e-mail arrivano. Resta da
vedere dove arrivano **fuori dal dominio** — una prova verso una casella Gmail o Outlook, per
sapere se finiscono in Posta in arrivo o nello spam. È lì che vivono gli utenti esterni, ed è il
solo posto dove la risposta conta.

**Il piano cloud (decisione 39) dava la porta 25 in uscita bloccata sui VPS OVH.** Misurato il
26-10-2026: 25, 587 e 465 sono tutte aperte su questa macchina. Con il 587 di Infomaniak non
cambia niente, ma la decisione 39 va corretta dove sta scritta.

## Da fare

- [ ] **Aggiornamenti automatici**: `unattended-upgrades` per il sistema e
      `podman-auto-update.timer` per le immagini (i quadlet hanno già `AutoUpdate=registry`).
- [ ] **Copia di sicurezza** di `~/sws-vps/` (configurazione, `acme.json`, dati di Portainer) fuori
      dalla macchina. L'istantanea giornaliera di OVH copia il disco, non è un dump da cui ripartire.
- [x] ~~Aggiornamenti automatici~~ — fatti, vedi sopra.
- [x] ~~Copia di sicurezza~~ — fatta, vedi sopra: configurazione in git, stato in archivio datato.
- [ ] **Relay SMTP sulla 587**: OVH blocca la 25 in uscita, e senza relay le email di verifica della
      registrazione non partono o finiscono nello spam.
- [x] ~~Immagine amd64 su ghcr~~ — c'era già dal 06-10 (`2.12.0-amd64`, `latest-amd64`); dal 09-10
      anche `2.13.0-rc.1-amd64`, `rc-amd64` e i tag di commit.
- [x] ~~Il gateway SWS~~ — **acceso il 09-10-2026**, vedi sotto.

## Decisioni prese, non dimenticanze (06-10-2026)

Queste due cose **non** sono nell'elenco di cosa manca, perché sono state guardate e decise.

- **La password dell'utente `debian` resta impostata.** Per SSH non serve più (si entra solo con
  chiave, verificato), ma il maintainer la tiene. Conseguenza da conoscere: se un domani si
  riaccendesse l'autenticazione a password — per esempio un aggiornamento di cloud-init che
  riscrive `50-cloud-init.conf` — quella password tornerebbe utilizzabile. Vale la pena ricontrollare
  `sudo sshd -T | grep -i passwordauthentication` dopo aggiornamenti grossi del sistema.
- **Il database di Portainer resta in chiaro**, in `~/sws-vps/portainer-dati`. Si cifra più avanti:
  la cifratura vuole un file di chiave, che diventa una cosa in più da custodire e da ricordare in
  un ripristino. Nel frattempo quei dati finiscono nell'archivio datato, quindi **l'archivio
  contiene credenziali** e va trattato come tale.

## Come si verifica che la base è a posto

```sh
podman info --format "{{.Host.CgroupManager}} rootless={{.Host.Security.Rootless}}"
#   atteso: systemd rootless=true

loginctl show-user debian | grep Linger
#   atteso: Linger=yes

ss -tlnp | grep -E ":80 |:443 "
#   dice chi ascolta davvero, che non sempre è chi credi

curl -s -o /dev/null -w "%{http_code} tls=%{ssl_verify_result}\n" https://sws.soligo.net/health
#   atteso: 200 tls=0   (0 = certificato verificato)
#   sulla radice "/" lo stato e' 404 col corpo giusto: vedi «Il gateway SWS»

systemctl --user --no-pager list-units "*.service" | grep -E "traefik|portainer"
#   quali servizi girano davvero

sudo sshd -T | grep -i passwordauthentication     # atteso: no  (i FILE possono mentire)
sudo ufw status verbose                            # cosa e' aperto davvero
sudo fail2ban-client status sshd                   # quanti indirizzi bloccati
```
