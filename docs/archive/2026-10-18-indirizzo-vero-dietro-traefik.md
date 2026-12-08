# L'indirizzo vero dei visitatori del cloud, dietro Traefik

> **Stato: concluso (08-12-2026).** VPS fatto e codice in `main`. Il riavvio del VPS e il rinnovo del certificato
> stanno in `docs/COLLAUDI_IN_SOSPESO.md`. Nasce come seme il 18-10-2026; sessione di plan l'08-12-2026.

## Il difetto

Il cloud non sa chi lo chiama. Traefik vede ogni visitatore con lo stesso indirizzo interno. Le conseguenze sono due.

1. I limiti per indirizzo (`sws-web/src/limiti.rs`) sul gateway non contano gli indirizzi privati. Quindi il cloud
   non ha limiti.
2. I registri di Traefik non dicono chi ha fatto una richiesta.

## Misure

| Cosa | Valore (08-12-2026) |
|---|---|
| VPS | podman 5.4.2 rootless, netavark 1.14.0, systemd 257, Traefik 3.8.1 |
| Porte 80 e 443 | le tiene `rootlessport` |
| Rete | `sws-rete` 10.89.0.0/24: Traefik, gateway, manuale, Portainer |
| DNS | `sws.soligo.net` ha solo IPv4. Il VPS ha anche un indirizzo IPv6 globale |

Il 18-10-2026: 1.238 richieste su 1.238 con l'indirizzo `10.89.0.89`. La causa è `rootlessport`: apre lui la
connessione verso il container, e l'indirizzo d'origine si perde.

## La scelta: socket activation di systemd

systemd apre le porte 80 e 443 sull'host e passa i socket a Traefik. Traefik accetta le connessioni da solo e vede
l'indirizzo vero. Traefik lo sa fare dalla versione 3.1. Il container resta su `sws-rete`: le rotte verso il gateway e
il manuale non cambiano. `rootlessport` non serve più.

Le altre strade del seme, e perché no:

| Strada | Motivo |
|---|---|
| Rete `pasta` per Traefik | Traefik esce da `sws-rete` e non raggiunge i servizi per nome |
| `slirp4netns:port_handler=slirp4netns` | stesso problema: non si combina con la rete bridge |
| Traefik di sistema (root) | un processo esposto su Internet con più poteri |
| PROXY protocol | serve un secondo proxy davanti |

## Passo 1: prova in locale

1. Scarica `docker.io/library/traefik:v3.8.1` (Docker Hub). **Chiedi prima il sì.**
2. Avvia un Traefik di prova con `systemd-socket-activate`, due socket con nome `web` e `websecure`, su porte alte.
3. Metti il container su una rete bridge di prova, con un servizio piccolo dietro.
4. Fai una richiesta da un secondo indirizzo della macchina (non il loopback).
5. **Passa se** il registro di Traefik e `X-Forwarded-For` mostrano quell'indirizzo, e il servizio dietro risponde.
6. Ferma il container di prova e togli la rete di prova.

La prova locale usa podman 5.7.0, il VPS ha 5.4.2. La conferma finale si fa sul VPS.

### Esito (08-12-2026): passata

Fatta con le unità vere (due `.socket` e un quadlet), su porte alte, e non con `systemd-socket-activate`.

| Controllo | Esito |
|---|---|
| Registro di Traefik, `X-Forwarded-For`, `X-Real-Ip` | l'indirizzo vero del client |
| `X-Forwarded-For` inventato dal client | tolto: Traefik scrive il suo |
| Servizio dietro, sulla rete bridge, raggiunto per nome | risponde |
| Porta 80 | 301 verso HTTPS |
| Stessa prova con `PublishPort`, come oggi | indirizzo interno `10.89.x.x`: il difetto si riproduce |
| Riavvio del servizio con i socket aperti | 19 richieste su 20 a buon fine; fallisce quella in corso |

## Passo 2: codice (ramo `fix/real-client-ip`, in una dev)

1. La lista bianca del login perde il ripiego su `X-Forwarded-For` (`router.rs`, `SWS_IP_ALLOWLIST`). Il binario mette
   sempre l'indirizzo della connessione (`main.rs:2052` e `:2077`), quindi il ripiego non si usa mai.
2. Il commento in `limiti.rs` punta a questo piano.
3. La regola «privato = non si conta» **resta**. Con l'indirizzo vero non si attiva più per i visitatori di Internet.
   Protegge ancora se la rete torna come prima: nessun secchio unico per tutti.

Non serve un cambio di codice per accendere i limiti: `limiti.rs` legge già l'ultimo elemento di `X-Forwarded-For`.
Traefik non si fida dell'intestazione che arriva da fuori e la riscrive. La prova lo deve confermare.

## Passo 3: l'intervento sul VPS

Prima aggiorna le copie in `deploy/vps/`, poi il server.

1. Due unità utente: `traefik-web.socket` (`ListenStream=0.0.0.0:80`, `FileDescriptorName=web`) e
   `traefik-websecure.socket` (`ListenStream=0.0.0.0:443`, `FileDescriptorName=websecure`), con
   `Service=traefik.service`.
2. In `quadlet/traefik.container`: togli le due righe `PublishPort`; aggiungi i due socket con `Sockets=` e
   `Requires=`/`After=`.
3. Copia di sicurezza di `traefik.container` sul server.
4. `daemon-reload`, ferma Traefik, avvia i socket, avvia Traefik.
5. Controlla (elenco sotto). Se un controllo fallisce, torna indietro.

I nomi dei socket devono essere uguali ai nomi degli entrypoint di `traefik.yml`.

L'ascolto è **solo IPv4**. Oggi `rootlessport` ascolta anche in IPv6, ma il DNS non ha record AAAA. Un limite per
indirizzo IPv6 singolo si aggira cambiando indirizzo: l'IPv6 si aggiunge insieme a un limite per prefisso /64.

**Fermo:** pochi secondi. I pannelli riaprono il tunnel da soli. **Orario proposto:** quando nessuno lavora nel cloud,
lontano dalle 03:15 UTC (la copia giornaliera).

**Ritorno indietro:** `systemctl --user disable --now` dei due socket, ripristina `traefik.container`,
`daemon-reload`, riavvia Traefik. Ferma sempre anche i socket: da soli riavviano il servizio.

La copia di casa non dipende da queste porte (usa SSH): non cambia.

### Esito sul VPS (08-12-2026, 11:41 UTC): fatto

| Controllo | Esito |
|---|---|
| Fermo | circa 2 secondi (il tunnel di `tc620-garage` chiuso e riaperto) |
| `/`, `/health`, `/privacy`, `/accedi`, `/manuale/`, `/robots.txt`, `tunnel.soligo.net/health` | 200; porta 80 → 301 |
| Registro di Traefik | indirizzi veri, nessun `10.89.x.x` dopo il cambio |
| 300 scritture rapide, ognuna con un `X-Forwarded-For` inventato | 195 risposte 429: conta l'indirizzo vero |
| IDE nel cloud: apri un progetto di prova e salva | riuscito, nessun 429 |
| Riavvio del VPS | fatto dopo: sito di nuovo su in 33 s, i socket tornano da soli |
| Rinnovo del certificato | da guardare al prossimo rinnovo |

Copia di sicurezza sul server: `~/sws-vps/traefik.container.prima-socket-2026-12-08`.

### Il guasto trovato dopo: i container non raggiungevano più il nome pubblico

Trovato dal maintainer alle 15:24 UTC: «Find runtime» nell'IDE del cloud non trovava il TC620. Dalle 11:41 alle 15:26
UTC i container del VPS ricevevano «connessione rifiutata» su `https://sws.soligo.net`. Con `PublishPort`, netavark
girava anche le chiamate interne verso Traefik; con i soli socket no. I controlli di quella mattina guardavano solo da
fuori. Correzione: `NetworkAlias` per i due nomi e l'entrypoint `inside` sulla 443 della rete dei container. Copia
dei file di prima: `~/sws-vps/traefik.prima-inside/`.

## Controlli dopo l'intervento

1. `https://sws.soligo.net/`, `/health`, `/privacy`, `/accedi`, `/manuale/` rispondono 200; la porta 80 rimanda.
2. Il registro di Traefik mostra l'indirizzo vero del browser.
3. Una richiesta con `X-Forwarded-For` inventato: il gateway conta l'indirizzo vero.
4. I pannelli abbinati tornano in linea.
5. L'IDE nel cloud apre un progetto (container figlio) e lo salva.
6. Dopo un riavvio del VPS le porte tornano da sole (da fare solo se il maintainer lo vuole subito).
7. Il rinnovo del certificato usa la porta 80: controlla il registro di Traefik al prossimo rinnovo.

## Cosa cambia quando i limiti si accendono

Per indirizzo, solo le API: letture raffica 500 e 75 al secondo, scritture raffica 100 e 25 al secondo. Un ufficio
dietro un NAT divide lo stesso secchio. I WebSocket (tunnel compreso) non si contano. I container di progetto non si
contano. Dopo l'intervento: usa l'IDE e lo schermo remoto di un pannello, e cerca risposte 429 nel registro.

I registri contengono da quel momento gli indirizzi veri. L'informativa privacy li elenca già e il limite di 12 mesi
del journal è applicato.

## Fuori dal piano

Limiti per prefisso IPv6; limiti diversi per il login; elenco di indirizzi bloccati.
