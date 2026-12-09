# Incarico: la copia di casa dei dati del cloud SWS

Sei un assistente con un terminale su un PC della rete di casa. Da quel PC raggiungi un server **Proxmox** e un
**NAS** via SSH. Devi creare una copia automatica, cifrata, dei dati di un servizio che gira su un VPS.
Rispondi in italiano, con frasi corte.

## Il fine

Il VPS (OVH, datacenter di Strasburgo) fa già una copia al giorno dei dati, ma la tiene sul suo stesso disco. Se si
perde il VPS, si perdono i dati e le copie. Serve una seconda copia a casa.

## Le decisioni già prese (non cambiarle)

1. **Casa tira, il VPS non spinge.** Nessuna porta aperta sul router. Niente VPN.
2. Un **container LXC non privilegiato** su Proxmox esegue la copia. Il NAS conserva l'archivio.
3. L'archivio è un repository **restic** (cifrato). Ritenzione: **30 giorni**, non di più (lo dice l'informativa
   privacy).
4. Il container legge dal VPS con una chiave SSH **a sola lettura**. **Tu non entri mai nel VPS.**
5. Un'e-mail a `mauro@soligo.net` se la copia fallisce, o se l'ultima copia buona ha più di **36 ore**.
6. Una copia di `chiave_segreti` sta sul container, fuori dal repository. La mette il maintainer.

## I fatti del VPS

- Utente e indirizzo: `debian@37.187.181.142`.
- Le copie giornaliere: `/home/debian/sws-vps/backup-dati/AAAA-MM-GG/`. Contengono gli account (database SQLite) e i
  progetti. I database sono istantanee coerenti.
- La copia del VPS parte alle **03:15 UTC**. La tua deve partire dopo: alle **06:00** ora italiana.
- Tutta la cartella occupa 6,8 GB. I giorni condividono i file non cambiati con link fisici.
- La chiave che installerà il maintainer sarà limitata con `rrsync -ro /home/debian/sws-vps/backup-dati`. Quindi la
  radice remota **è** `backup-dati`: `debian@37.187.181.142:/` elenca le cartelle dei giorni. Funziona solo `rsync`,
  non una shell.

## Regole

- Prima guarda, poi proponi, poi fai. **Chiedi un sì** prima di creare il container, una cartella condivisa o un
  utente sul NAS, e prima di cambiare la configurazione del nodo Proxmox.
- Non toccare le altre macchine virtuali, i container, le condivisioni e le copie che trovi.
- Non cancellare niente che non hai creato tu.
- **Non chiedere password in chat e non stamparle.** Prepara il file di configurazione con il posto vuoto e di' al
  maintainer quale file aprire. File dei segreti: permessi 600, proprietario root.

## I passi

1. **Ricognizione, solo lettura.** Marca, modello e sistema del NAS; protocolli attivi (NFS, SMB, SFTP); spazio
   libero. Versione di Proxmox, storage disponibili, ID dei container liberi. Riporta e proponi nomi e dimensioni.
2. **NAS.** Una cartella dedicata `sws-backup`, con un utente dedicato che vede solo quella. Preferisci NFS limitato
   all'indirizzo del nodo Proxmox. Servono almeno 50 GB.
3. **Container.** Debian stabile, non privilegiato, 1 core, 1 GB di RAM, 30 GB di disco. Monta la cartella del NAS
   sul nodo e passala al container. Installa `rsync`, `restic`, `openssh-client`, `sqlite3`, `msmtp`. Avvio
   automatico col nodo. Aggiornamenti di sicurezza automatici.
4. **Chiave SSH.** Genera nel container una chiave `ed25519` senza frase, solo per questo. **Stampa la chiave
   pubblica e fermati.** Il maintainer la porta alla sessione che gestisce il VPS e ti dice quando è installata.
5. **`chiave_segreti`.** Di' al maintainer di eseguire, dal suo PC, la copia di
   `debian@37.187.181.142:sws-vps/gateway-config/chiave_segreti` in `/etc/sws-backup/chiave_segreti` del container
   (600, root). Scrivi tu i comandi esatti. Non leggere il contenuto del file.
6. **Repository.** Genera una password lunga in `/etc/sws-backup/restic.pass`. `restic init` sulla cartella del NAS.
   **Di' al maintainer di copiare quella password nel suo gestore di password**: senza, un container perso rende
   l'archivio illeggibile.
7. **Lo script di copia** (`/usr/local/bin/sws-backup.sh`, `set -euo pipefail`):
   1. Trova l'ultima cartella `AAAA-MM-GG` remota. Ignora le cartelle `.parziale`.
   2. Se ha più di 36 ore, è un errore: il VPS non sta facendo le copie.
   3. `rsync -a --delete` di quella cartella in `/var/lib/sws-backup/ultima/` (permessi 700).
   4. `restic backup` di `ultima/`, con l'etichetta del giorno.
   5. `restic forget --keep-within 30d --prune`.
   6. `restic check` ogni domenica.
   7. Solo alla fine, scrivi l'ora in un file «ultima copia buona».
8. **Pianificazione.** Un timer systemd alle 06:00 `Europe/Rome`, con `Persistent=true`.
9. **Allarmi.** E-mail con `msmtp` se lo script fallisce (`OnFailure=`). Il controllo delle 36 ore deve girare **sul
   nodo Proxmox**, non nel container: così avvisa anche se il container è spento. Chiedi al maintainer quale server
   SMTP usare; la password la scrive il maintainer nel file. Manda un'e-mail di prova e chiedi se è arrivata.
10. **Prima copia e prova di ripristino.** Esegui lo script. Poi `restic restore latest` in una cartella temporanea
    del container. Verifica: `PRAGMA integrity_check` su ogni file `*.db` risponde `ok`; il numero dei file è uguale a
    quello di `ultima/`. Cancella la cartella temporanea.
11. **Prova dell'allarme.** Fai fallire lo script apposta una volta (indirizzo remoto sbagliato). Controlla che
    l'e-mail arrivi. Rimetti l'indirizzo giusto.
12. **Documento.** Scrivi `/etc/sws-backup/LEGGIMI.md`: cosa c'è, dove, come si ripristina, passo per passo.

## Il resoconto finale

Riporta al maintainer, in un blocco da copiare: modello del NAS; ID e indirizzo del container; percorso del
repository; dimensione e durata della prima copia; esito del ripristino; esito della prova dell'allarme; cosa resta
da fare a mano.
