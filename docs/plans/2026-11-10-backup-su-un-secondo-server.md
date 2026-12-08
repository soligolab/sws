# La copia dei dati del cloud anche su un secondo server

> **Stato: pronto.** Nato come seme il 10-11-2026; deciso il 07-12-2026. Il lavoro a casa lo fa un altro assistente,
> con il [prompt](allegati/2026-12-07-prompt-backup-di-casa.md).

## Deciso il 07-12-2026

- **A casa**, su Proxmox e NAS, «momentaneamente». kDrive è scartato: il piano non ha il WebDAV.
- Casa tira dal VPS con una chiave SSH a sola lettura (`rrsync -ro` su `backup-dati`). Nessuna porta aperta.
- Repository `restic` cifrato sul NAS, 30 giorni. E-mail se fallisce o se l'ultima copia buona ha più di 36 ore.
- `chiave_segreti`: una copia sul container di casa (scelta del maintainer; chi ruba quel server ha dati e chiave).
- La chiave pubblica la installa **questa sessione** sul VPS, quando il maintainer la porta.
- L'informativa (§4 e §6) dice della seconda copia **solo dopo** la prima copia e un ripristino provato.

## Cosa c'è (10-11-2026)

`backup-dati.sh` sul VPS (`deploy/vps/backup-dati.sh`, `deploy/vps/STATO.md` «La copia giornaliera dei dati»): ogni
giorno alle 03:15 UTC copia account e progetti in `~/sws-vps/backup-dati/AAAA-MM-GG/`, 30 giorni, link fisici per i file
non cambiati (prima copia 2,3 GB, poi ~140 MB al giorno), istantanee coerenti dei 19 database SQLite vivi. **Tutto sulla
stessa macchina**: se si perde il VPS (guasto, account OVH, errore di chi lo amministra) si perdono anche le copie.

## L'idea

Una seconda copia, cifrata, su un server remoto diverso da OVH. Le domande per la sessione di plan:

- **Dove**: un altro VPS, uno spazio a oggetti (S3 compatibile: Infomaniak Swiss Backup, Backblaze B2, Hetzner Storage
  Box), il PC di casa del maintainer. Fornitore nell'UE o in Svizzera, perché va scritto nell'informativa (§4-5).
- **Come**: `restic` o `borg` (deduplicazione, cifratura lato client, potatura per età) invece di `rsync`; la chiave di
  cifratura dove sta, e chi la tiene se il VPS sparisce.
- **Quanto**: stessa ritenzione (30 giorni) o più lunga per la copia remota; l'informativa va allineata.
- **Prova di ripristino**: un ripristino vero, periodico, su una macchina vuota, scritto in `deploy/vps/STATO.md`.
- **Costi** e la banda in uscita del VPS.
- Si collega al seme [backup per azienda](semi/2026-11-10-backup-per-azienda.md): quello è la copia che l'utente scarica, questa è
  quella di chi gestisce il servizio.
