# Il sinottico da un URL remoto, protetto da un login

> **Stato: verifica.** Il codice è fatto (fasi L0-L6 e D7-D9, 18-12-2026); resta il collaudo LR-1…LR-12. Piano
> approvato dal maintainer il 17-12-2026 (`tmp/link-remoto/piano.md`, copiato qui sotto così com'è; cambiano solo i
> rimandi ai due semi). Nasce da due semi, che sono in fondo a questo file con il testo
> originale:
>
> - appendice A: il seme dell'08-12-2026, «un link al pannello (e a una pagina) usabile dal telefono». Il file è
>   passato qui con `git mv`;
> - appendice B: il seme del 29-10-2026, «lo schermo del pannello su un'origine sua». Il testo è spostato qui e il file
>   è tolto con `git rm`.
>
> Il ramo è `feat/link-remoto`. Parte dalla cima di `fix/sito-pagine` (`40173a60`), che contiene già
> `feat/assenza-prevista`, `feat/avvisi-dipendenze` e `fix/sito-legale`. Il passo «il seme diventa piano» della fase L6
> è fatto nella fase L0 (18-12-2026).

## Stato delle fasi (18-12-2026)

| Fase | Cosa | Stato |
|---|---|---|
| L0 | ramo `feat/link-remoto`, i due semi diventano questo piano, indici e rimandi | fatta il 18-12-2026 (`fc04f79a`) |
| L1 | il pannello: «da fuori» e la spunta «Accesso remoto» | fatta il 18-12-2026 (`1e14d210` sul ramo) |
| L2 | l'identità che arriva dal cloud, con il suo ruolo | fatta il 18-12-2026 (`36fdbd0e`) |
| L3 | il link `/apri/<pannello>#pagina=<id>` sul cloud (dalla D8 `/open/<pannello>`) | fatta il 18-12-2026 (`f0230bf8`) |
| L4 | «Copia link» e QR | fatta il 18-12-2026 (`dbcca5f0`) |
| L5 | lo schermo su un nome suo, `hmi.sws.soligo.net` dalla D8 | fatta il 18-12-2026 (`7d9b086a`); il record DNS c'è (D8), sul VPS l'opzione resta spenta finché la sessione principale non la accende |
| L6 | documenti, validatore, chiusura | fatta il 18-12-2026 (`fd6aa9a8`): manuale (capitoli 09, 13, 18, T10, T11), pagina `v_p39` del validatore, voci LR-1…LR-10. La chiusura in `docs/archive/` aspetta il collaudo |
| D7 | un solo messaggio su `/apri` prima del login cloud (decisione 13) e i punti aperti di L1-L4 | fatta il 18-12-2026 (`66e404e8`): voci LR-5, LR-6 (prove 11-12) e LR-7 (prova 8); quattro semi |
| D8 | percorsi pubblici in inglese (`/open/`, `/screen/`) e il nome `hmi.sws.soligo.net` (decisioni 14 e 15) | fatta il 18-12-2026 (`f15c33e0`): rimandi 308 dai vecchi percorsi, percorso nel tunnel invariato, voce LR-11 |
| D9 | il login del cloud su `/login` (decisione 16) | fatta il 18-12-2026 (`4266f4b4`): `/accedi` dà 308 verso `/login` con la query, l'e-mail «account attivo» porta `/login`, voce LR-12 |
| Z4 | controlli completi sulla cima della pila e i piani aggiornati | fatta il 18-12-2026 (`1eed96b3`) |

Il piano resta in **verifica** fino al collaudo delle voci LR-1…LR-12 (`docs/COLLAUDI_IN_SOSPESO.md`). Poi va in
`docs/archive/`. Sullo stesso ramo ci sono anche le voci del sito pubblico (SI-1…SI-7, SI-2b) e della quota (QS-1…QS-6)
di `fix/sito-pagine`: non sono di questo piano, ma si collaudano con la stessa dev.53.

La fase D7 (18-12-2026) ha chiuso la decisione 13 e alcuni punti aperti delle fasi L1-L4: lo schermo dal link dice
chi è entrato, «Copia link» in rete locale controlla prima il viewer, `check_no_admin.sh` accetta `/ws/logs`. Quattro
punti sono diventati semi: [utenti LDAP da fuori](semi/2026-12-18-utenti-ldap-da-fuori.md),
[socket dello schermo dopo il logout dal cloud](semi/2026-12-18-socket-dello-schermo-dopo-il-logout-cloud.md),
[link-local IPv6 e scope](semi/2026-12-18-link-local-ipv6-e-scope.md),
[rotte pre-auth di `schermo_dal_gateway()`](semi/2026-12-18-rotte-preauth-schermo-dal-gateway.md).

### Le decisioni del 18-12-2026, durante lo sviluppo

Le domande nate nelle fasi L1-L3, con le risposte del maintainer:

| N. | Decisione | Stato |
|---|---|---|
| 10 | La regola «da fuori serve la spunta» vale anche sulla porta di gestione 7444 | fatta in L1; confermata dal maintainer il 18-12-2026 |
| 11 | Nello schermo remoto, un token del pannello senza la spunta, con l'utente cloud firmato, entra come `cloud:<email>` col ruolo dell'azienda | fatta in L2 (scelta del revisore); confermata dal maintainer il 18-12-2026 |
| 12 | Un comando critico dallo schermo remoto, per un utente cloud: conferma e motivo nell'audit, niente password | fatta in L2 (com'era); confermata dal maintainer il 18-12-2026 |
| 13 | La pagina pubblica `/apri/<pannello>`, prima del login: un solo messaggio generico per pannello che non c'è, spento, non collegato e credenziali errate. Gli errori chiari restano dopo il login cloud | fatta in D7 (18-12-2026): 401 e un solo testo senza una sessione cloud che può parlare col pannello; il motivo vero nel log e nell'audit del gateway |
| 14 | L'host dello schermo è `hmi.sws.soligo.net`, non `schermo.sws.soligo.net`. Il record DNS lo crea il maintainer | fatta in D8 (18-12-2026): il record c'è (`CNAME` → `sws.soligo.net`, solo DNS); `deploy/vps/traefik/dynamic/sws-hmi.yml`, quadlet, STATO.md e documenti. Le chiavi `--gateway-schermo-host` e `SWS_GATEWAY_SCHERMO_HOST` restano |
| 15 | I percorsi pubblici in inglese: `/apri/<pannello>` diventa `/open/<pannello>`, `/schermo/<pannello>/` diventa `/screen/<pannello>/`. I vecchi percorsi rimandano ai nuovi | fatta in D8 (18-12-2026): 308 con la query; il cookie di uno schermo aperto si posa di nuovo sotto `/screen/`; nel tunnel il percorso resta `/schermo`; un pannello della dev.52 senza la marca `x-sws-schermo-screen` resta su `/schermo/` |
| 16 | La pagina di accesso del cloud `/accedi` diventa `/login`, con un rimando permanente dal vecchio percorso | fatta in D9 (18-12-2026): `/login[/]` serve l'IDE; `/accedi[/]` dà 308 verso `/login[/]` con la query, percorso fisso, `no-store`; home, «Chiudi progetto», «Esci» ed e-mail «account attivo» usano `/login` |

Le sezioni delle fasi qui sotto descrivono il lavoro com'era nel giorno della fase: `/apri` e `/schermo` sono i
percorsi di prima della D8, e `/accedi` è il login di prima della D9.

---

## Context

- Il maintainer, 17-12-2026: «mi capita di voler aprire la pagina dell'impianto da browser senza fare il login
  dall'IDE. Potresti introdurre una funzione di richiesta login specifica per proteggere il sinottico quando l'accesso
  arriva da un url remoto». E: «metti in sviluppo anche questa funzione».
- È la strada 1 del seme [link al pannello dal telefono](#appendice-a--il-seme-del-08-12-2026-testo-originale) (appendice A),
  più il seme [dell'origine dello schermo](#appendice-b--il-seme-del-29-10-2026-testo-originale) (appendice B).
- Oggi:
  - lo schermo remoto si apre solo dal pulsante dell'IDE o della console. Un link salvato, a sessione scaduta, dà il
    401 di testo «sessione non valida» (`sws-web/src/schermo.rs:299-307`);
  - il token cloud sta solo in `localStorage`. Una navigazione semplice non porta nessuna credenziale;
  - il pannello vede l'utente cloud come anonimo Viewer: per comandare serve il login del pannello;
  - il viewer non legge la pagina dall'URL. Lo scambio biglietto→cookie perde la query (`schermo.rs:343`);
  - il viewer 7443 raggiunto da Internet è anonimo, come in rete locale.

## Le decisioni del maintainer (17-12-2026)

1. **Il login vale in due posti:** il link del cloud e il viewer del pannello raggiunto da fuori.
2. **Chi entra:** gli utenti dell'IDE (account cloud) e gli utenti del pannello abilitati.
3. **Comandi secondo il ruolo.** Il ruolo di un utente cloud viene dall'azienda:
   - Amministratore → Admin;
   - Sviluppatore → Operator;
   - amministratore di piattaforma → Admin.
4. **«Abilitati»:** una spunta «Accesso remoto» per ogni utente del progetto, spenta di default.
5. **«Da fuori»:** ogni richiesta che non viene dal loopback né dalle sottoreti delle schede di rete del pannello.
   Una VPN su un'altra sottorete conta come «da fuori».
6. **Sempre attivo, anche nei progetti che esistono.**
7. **Il link si ottiene con «Copia link» e un QR.**
8. **Lo schermo passa su un'origine sua, `hmi.sws.soligo.net`.** Il codice la usa solo se è configurata.

## Ramo

- `feat/link-remoto`, annidato su `feat/assenza-prevista`. Parte quando il workflow in corso finisce, perché usa
  lo stesso albero di lavoro.
- Entra nella dev.53 con gli altri rami. Il deploy sul VPS è già autorizzato.
- Il modo di lavorare è lo stesso: un workflow a fasi, ogni fase con chi implementa e un revisore avversario che fa
  il commit.

## Fase L1 — il pannello: «da fuori» e la spunta «Accesso remoto»

- **Utente del progetto** (`crates/sws-auth`, `users.yaml`): un campo `remote_access: bool` con `serde(default)`. I
  progetti vecchi si caricano così come sono. La scheda Utenti dell'IDE ha la spunta «Accesso remoto» (it/en).
  L'Admin creato all'abbinamento entra anche da fuori, ed è scritto nel manuale.
- **Indirizzo di chi chiama:** il server del viewer parte con `into_make_service_with_connect_info::<SocketAddr>()`.
  Il container gira con `Network=host`, quindi l'IP che arriva è quello vero.
- **Le reti del pannello:** un aiuto puro `richiesta_esterna(peer, reti_locali)`.
  - Le reti locali vengono da `sws-web/src/netif.rs`. La lista si rilegge ogni 60 s, perché un DHCP può cambiarla.
  - Il loopback è dentro.
  - IPv6: dentro solo il loopback e i link-local sulle schede del pannello.
- **La regola in `optional_auth`** (`router.rs:3518-3598`), per una richiesta esterna:
  - senza un token valido: 401 su `/api/*` e `/ws/*`. Non c'è più l'anonimo Viewer;
  - con un token di un utente senza `remote_access`: 403;
  - i file statici della SPA restano liberi, perché la pagina di login deve caricarsi.
- **Il login** (`login`, `router.rs:3784`): da fuori rifiuta un utente senza `remote_access`, con un messaggio
  chiaro. Il lockout del login resta quello che c'è.
- **Il viewer** (`RuntimeViewer.tsx`): un 401 all'avvio apre il `LoginScreen` del viewer come schermata obbligata,
  non come finestra che si può chiudere.
- **Test:**
  - Rust: IP esterno senza token → 401; utente senza spunta → 403; utente con spunta → 200; IP in rete locale →
    anonimo come oggi; loopback → come oggi;
  - vitest: la schermata obbligata e la spunta nella scheda Utenti.

## Fase L2 — l'identità che arriva dal cloud, con il suo ruolo

- **Gateway** (`schermo.rs:385-406`): oltre a `x-sws-remote-user` aggiunge `x-sws-remote-role`, ricavato dal ruolo
  nell'azienda del pannello:
  - Amministratore → Admin;
  - Sviluppatore → Operator;
  - amministratore di piattaforma → Admin.

  La firma del gateway deve coprire anche questo valore. Vedi `firma_per`, `tunnel/gateway.rs:1233`: se oggi la firma
  non copre le intestazioni, la si estende.
- **Pannello, `dal_gateway`** (`schermo.rs:62-100`):
  - controlla la firma;
  - inoltra al viewer via loopback con un **segreto interno**: un valore casuale per ogni processo, creato
    all'avvio;
  - porta con sé chi è e il ruolo.
- **Viewer, `optional_auth`:** crede a `x-sws-remote-*` solo se il segreto interno è giusto **e** il peer è il
  loopback. Allora l'utente è `cloud:<nome>`, col ruolo ricevuto.
  - Oggi la porta 7443 è aperta sulla LAN, quindi queste intestazioni mandate da fuori senza segreto non devono
    contare niente. C'è un test che lo prova.
- **Effetti:**
  - le soglie dei tag, `min_role`, le conferme e l'audit di `tag.write` usano `cloud:<nome>`;
  - il reset completo resta vietato dal cloud (`from_the_cloud`).
- **Login del pannello dentro lo schermo:** un utente del pannello che entra nello schermo segue la regola di L1. Per
  il pannello lo schermo remoto conta sempre «da fuori», quindi serve la spunta.

## Fase L3 — il link `/apri/<pannello>#pagina=<id>` sul cloud

- **Gateway:**
  - una rotta pubblica `/apri/:pannello` in `gateway_aperto` (`router.rs:1846-1850`). Serve la shell
    `index-admin.html`, come `/accedi`;
  - `scripts/check_rotte_preauth.sh` impara a leggere anche `gateway_aperto` e `tunnel_aperto`, che oggi non vede, e
    dichiara la rotta nuova con il suo motivo.
- **SPA** (`App.tsx`, vicino al controllo `!authToken`, righe 932-951):
  - se il percorso è `/apri/<p>`: senza token mostra il `LoginScreen`. Questo porta PIN, «ricordami» 30 giorni e la
    verifica in due passaggi;
  - con il token chiede `api.bigliettoSchermo(p)` e fa `location.replace(url + '#pagina=…')` nella stessa scheda;
  - niente `WelcomeScreen`, niente URL di ritorno libero: l'indirizzo lo dà il server.
  - Gli errori del biglietto (404, 409, 403, 503) diventano una pagina chiara: «pannello non tuo», «schermo spento
    dalla console», «pannello non collegato».
- **Utenti del pannello senza account cloud:** nella pagina `/apri` c'è la scelta «Entra con un utente del pannello».
  - Una rotta pubblica nuova `POST /api/pannelli/:nome/schermo/accesso` manda il login al pannello attraverso il
    tunnel, marcato come remoto, quindi conta la spunta.
  - Se il login riesce, il gateway apre la sessione dello schermo legata al token del pannello. Se il browser non
    manda `Authorization`, il gateway la aggiunge alle richieste inoltrate.
  - Il gateway ha un limite di tentativi per IP. Si somma al lockout del pannello.
  - Contano anche qui il pannello abbinato, lo schermo acceso dalla console e il tunnel collegato.
- **La pagina:** il frammento `#pagina=` passa il 303 dello scambio, perché il `Location` non ha frammenti.
  - Il viewer (`RuntimeViewer.tsx:126-149`, prima di `pickInitialPageId`) cerca la pagina per `id`, poi per `name`
    grezzo.
  - La pagina del link vince sulla forzatura «telefono» (`RuntimeView.tsx:206-217`). Dopo, la navigazione è normale.
  - Se la pagina non c'è, il viewer apre la home e mostra un avviso breve.
- **Test:**
  - Rust: la rotta `/apri` è pubblica e senza segreti; il login del pannello dal cloud senza spunta → rifiutato; il
    limite dei tentativi;
  - vitest: il percorso `/apri` senza e con token, gli errori, la lettura di `#pagina`.

## Fase L4 — «Copia link» e QR

- **IDE, Viewer** (`ViewerLink.tsx`, vicino a `SchermoRemoto`, riga 208):
  - pannello del cloud: «Copia link» copia `https://<host>/apri/<pannello>#pagina=<id della pagina aperta>`;
  - pannello in rete locale: copia `https://<pannello>:7443/#pagina=<id>`.
- **Console** (`console/Pannelli.tsx:249-255`): lo stesso pulsante accanto a ↗.
- **Il QR:** una piccola finestra col QR del link e il link in chiaro. Usa `qrcode-generator`, che è già una
  dipendenza (`package.json`).
- **Test:** vitest del link e del QR. i18n it/en.

## Fase L5 — lo schermo su `hmi.sws.soligo.net`

- **Gateway:** una configurazione nuova `--gateway-schermo-host` (con l'ambiente `SWS_GATEWAY_SCHERMO_HOST`). Se c'è:
  - `biglietto()` e l'accesso del pannello danno un URL assoluto `https://<host>/schermo/<p>/?biglietto=…`;
  - le rotte `/schermo/*` rispondono solo su quell'host. Sull'host principale rimandano là;
  - il cookie resta host-only sull'host dello schermo;
  - CSP e `frame-ancestors` restano coerenti.

  Senza la configurazione tutto resta come oggi. Ci sono i test di tutte e due le strade.
- **VPS** (`deploy/vps/`):
  - un router Traefik `Host(hmi.sws.soligo.net)` verso il gateway, con lo stesso certresolver HTTP-01;
  - la variabile nel quadlet;
  - `deploy/vps/STATO.md`.

  Si accende solo quando il record DNS esiste: prima del deploy lo controllo con `getent`. Se manca, lascio la
  variabile spenta e te lo dico.
- Il seme `2026-10-29-schermo-su-un-origine-sua.md` va con questo piano e si archivia insieme. Dal 18-12-2026 il
  suo testo è l'appendice B di questo file.

## Fase L6 — documenti, validatore, chiusura

- **Il seme diventa piano:** `git mv` del seme del telefono in `docs/plans/2026-12-17-link-remoto-al-sinottico.md`,
  con queste decisioni. Si aggiornano gli indici.
- **Manuale:**
  - capitolo 18: lo schermo, il link, l'origine, i ruoli dal cloud;
  - capitolo degli utenti: la spunta «Accesso remoto» e la regola «da fuori»;
  - API reference: le rotte nuove.
- **Il validatore** (`examples/templates/sws-validator`): un utente con «Accesso remoto» e una sezione del README per
  le prove da fuori e del link.
- **COLLAUDI_IN_SOSPESO** (voci LR-x), CHANGELOG, NOVITA (it+en). NOVITA ha anche una voce in `compatibilita`: «da
  fuori la rete locale il viewer chiede il login».
- **CasaDomotica:** non si tocca. Prima dell'aggiornamento del TC620 ti avviso: se apri CasaDomotica da Internet, ti
  serve un utente con «Accesso remoto».

## Rischi e limiti

- **Un viewer LVGL su un altro dispositivo, fuori dalla rete del pannello, non ha un login:** sarà rifiutato. Il
  viewer LVGL sul pannello stesso usa il loopback, quindi non cambia niente. È scritto nel manuale.
- **Un reverse proxy davanti al pannello, nella LAN,** fa sembrare locali tutte le richieste. `X-Forwarded-For` non
  si usa: si potrebbe falsificare. È scritto nel manuale.
- **La firma del gateway deve coprire il ruolo.** Altrimenti chi vede il traffico del tunnel non deve poterlo
  cambiare: il tunnel è cifrato, ma lo si verifica nel codice.

## Verifica

- **Ogni fase:** `cargo check`, `cargo clippy -D warnings`, `cargo test`, `cargo fmt --check`, `tsc`, `pnpm lint`,
  `vitest`, `pnpm build`, `check_static.sh` (con la guardia delle rotte pre-auth estesa).
- **Alla fine:** i controlli completi sulla cima della pila, poi gli squash in `main` con il controllo degli alberi,
  la dev.53 (amd64+arm64, immagine e tag) e il gateway del cloud sulla dev.53.
  - Il router `hmi.sws.soligo.net` si accende solo se il DNS c'è.
- **Collaudo, voci LR-x:**
  - dal telefono, fuori casa: `sws.soligo.net/apri/<pannello>#pagina=<id>`, poi il login cloud con la verifica in
    due passaggi, poi la pagina giusta e i comandi secondo il ruolo dell'azienda;
  - un utente del pannello con la spunta entra dal link, uno senza è rifiutato;
  - il viewer del pannello da un IP fuori dalle sue reti chiede il login; dalla LAN non lo chiede;
  - «Copia link» e il QR;
  - lo schermo su `hmi.sws.soligo.net`.

---

## Appendice A — il seme del 08-12-2026 (testo originale)

### Seme — un link al pannello (e a una pagina) usabile dal telefono

> **Seme — decisione.** Quando questo lavoro comincia, il primo passo è **una sessione di plan approfondita**,
> dedicata, per sviscerarne tutti i dettagli. Qui c'è solo l'idea e quello che si è misurato oggi.

#### La richiesta (maintainer, 08-12-2026)

«Mi serve spesso accedere ad un pannello specifico e, alle volte, anche ad una pagina specifica. Sarebbe utile avere
la possibilità di generare un link dall'IDE che sia usabile da telefono. Ovviamente il link deve essere autenticato,
possiamo farlo con utente e password o, forse ancora meglio, autenticando il dispositivo specifico se è possibile.»

#### Cosa c'è oggi

- Lo schermo remoto (`sws-web/src/schermo.rs`, capitolo 18 del manuale): `POST /api/pannelli/<p>/schermo` dà un
  biglietto di 60 secondi; il cookie `sws_schermo` vale al massimo 8 ore ed è legato alla sessione cloud.
- Si apre solo col pulsante, dall'IDE (Viewer) o dalla console (Pannelli). Un indirizzo salvato nei preferiti, a
  sessione scaduta, mostra solo «sessione non valida».
- La sessione cloud dura 8 ore, o 30 giorni con «ricordami».

#### Strade già visibili (da valutare, non decise)

1. **Link che chiede l'accesso**: `sws.soligo.net/apri/<pannello>?pagina=…`. Se non sei entrato, login e poi lo
   schermo di quel pannello sulla pagina giusta. Con «ricordami» basta una volta al mese. È il passo più piccolo, e il
   link non contiene segreti.
2. **Dispositivo autenticato con passkey (WebAuthn)**: il telefono si registra una volta; poi si entra con impronta o
   volto. Nessuna password, e una lista dei dispositivi da revocare.
3. **Gettone di dispositivo nel link o nel QR**: più semplice, ma chi copia il link entra. Sconsigliata se i comandi
   arrivano al campo.

#### Da decidere nella sessione di plan

- Solo guardare, o anche comandare, dal link.
- Come si indica la pagina (nome o id), e cosa succede se non c'è più.
- Il rapporto con gli utenti del progetto sul pannello.
- Il legame col problema aperto dell'origine dello schermo remoto (`hmi.sws.soligo.net`).

---

## Appendice B — il seme del 29-10-2026 (testo originale)

Il testo stava in `docs/plans/semi/2026-10-29-schermo-su-un-origine-sua.md` fino al 18-12-2026. La decisione 8 e la
fase L5 qui sopra scelgono la strada 1, «un nome per tutti gli schermi».

### Lo schermo del pannello su un'origine sua

> **Seme — decisione.** Nato chiudendo il piano
> [lo schermo del pannello dal cloud](../archive/2026-10-29-schermo-remoto.md), validato dal maintainer
> il 29-10-2026 sera. **Quando questo lavoro comincia, il primo passo è una sessione di plan
> approfondita per sviscerarne tutti i dettagli**: qui ci sono l'idea e le misure di oggi, non un
> disegno.

#### L'idea

Lo schermo remoto mostra la pagina operatore **del pannello** (decisione 5 del piano), servita
attraverso il tunnel sotto `https://sws.soligo.net/schermo/<pannello>/`. Quindi HTML e script
scritti dal pannello girano sull'**origine del cloud**, la stessa dell'IDE.

Con un pannello nostro, che serve la nostra immagine, è la stessa pagina che gira in rete locale e
non c'è niente da temere. Un pannello **manomesso** (accesso fisico, root) invece potrebbe servire
uno script che legge il `localStorage` di `sws.soligo.net`, dove sta il gettone cloud di chi apre
il suo schermo (chiave `sws.auth`). Anche quello di chi amministra la piattaforma, che lo apre dal
link della console.

La strada che chiude il problema è un'**origine separata** per gli schermi, dove il gettone del
cloud non c'è.

#### Misurato il 29-10-2026

| Cosa | Dove | Perché conta |
|---|---|---|
| Il gettone del cloud sta in `localStorage`, chiave `sws.auth` | `sws-editor/src/store/index.ts` (`AUTH_KEY`) | Ogni script della stessa origine lo legge. La chiave separata dello schermo (`sws.auth@/schermo/<p>`) evita solo gli incidenti, non uno script ostile |
| Il cookie `sws_schermo` ha `Path=/schermo/<p>/`, `HttpOnly` | `sws-web/src/schermo.rs` | Il cookie è al sicuro; il problema è il `localStorage`, che il `Path` non divide |
| Il biglietto si chiede a `POST /api/pannelli/:nome/schermo` e si scambia con `?biglietto=` | `schermo.rs`, `ViewerLink.tsx`, `console/Pannelli.tsx` | Lo scambio funziona già fra due richieste separate: spostarlo su un altro nome non cambia il meccanismo |
| Certificati Let's Encrypt con la sfida **HTTP-01** | `deploy/vps/STATO.md`, `traefik.yml` | Un nome fisso si aggiunge come `sws.soligo.net`; un nome per pannello vuole un certificato per nome, o un jolly con la sfida DNS-01 (token API di Cloudflare) |
| DNS su Cloudflare, solo DNS (nuvola grigia) | `deploy/vps/STATO.md` | Un record in più, nessun proxy da configurare |

#### Le strade che si vedono oggi

1. **Un nome per tutti gli schermi** (`hmi.sws.soligo.net`): un record DNS e un certificato
   HTTP-01. Il gettone del cloud non c'è più; restano insieme gli schermi dei pannelli diversi, che
   potrebbero leggersi i login fatti nello schermo l'uno dell'altro.
2. **Un nome per pannello** (`<pannello>.hmi.sws.soligo.net`): isolamento completo, ma serve
   il certificato jolly (DNS-01 con un token Cloudflare sul VPS) oppure un certificato per pannello.
3. **Lasciare com'è** finché i pannelli collegati sono solo i nostri e quelli dei due clienti di
   prova, dichiarandolo nelle condizioni d'uso.

Da decidere **prima che lo schermo esca dalla prova** con i due clienti di oggi.
