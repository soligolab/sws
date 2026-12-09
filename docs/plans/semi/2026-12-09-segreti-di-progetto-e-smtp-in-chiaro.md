# Seme — le credenziali di progetto e la password SMTP stanno in chiaro sul disco

> **Seme, non piano.** Quando questo lavoro comincerà, il primo passo è **una sessione di plan approfondita e dedicata**
> per sviscerare ogni dettaglio. Qui c'è solo l'idea e quello che si è misurato.

## Come è nato

Il 09-12-2026 la copia di casa dei dati del cloud ha funzionato e la sessione che la gestisce ha chiesto se la copia
contiene segreti. La risposta, misurata sul VPS e nel codice: **sì, in chiaro**.

## Misure del 09-12-2026

- `gateway-config/smtp.yaml` (permessi 0600) tiene la password SMTP del servizio in chiaro. Il codice la scrive così
  (`sws-web/src/amministrazione.rs`, funzione che apre `<config_dir>/smtp.yaml`).
- `progetti/<nome>/secrets.yaml` tiene in chiaro le password delle sorgenti del progetto (MQTT, Modbus, database…). Il
  codice non lo cifra (`git_deploy.rs` lo tiene solo fuori da git). Sul VPS la prova era sul formato dei valori:
  nessuno sembrava cifrato. Sei progetti su sei.
- Quello che **è** cifrato con `chiave_segreti` oggi: le chiavi IA degli utenti e i segreti della 2FA
  (`sws-identita`, `ai_keys.rs`).
- Le copie giornaliere del VPS (30 giorni) e la copia di casa contengono questi file. `chiave_segreti` resta fuori
  dalle copie per scelta, quindi per questi due file non protegge niente.
- Anche i backup di progetto (`progetti/<nome>/backups/…/secrets.yaml`) ripetono il file a ogni salvataggio.

## Cosa non si sa ancora

- Il pannello legge `secrets.yaml` da solo all'avvio, senza l'IDE. Una cifratura con `chiave_segreti` del cloud non
  vale sul pannello: serve una chiave per dispositivo, o un altro schema.
- Come passa il file dal cloud al pannello al deploy, e cosa succede a chi porta un progetto da un'istanza all'altra.
- La password SMTP si può togliere dal disco: variabile d'ambiente o file del container, fuori dalla copia.

## Le opzioni visibili

1. Cifrare `smtp.yaml` e `secrets.yaml` a riposo nel cloud, con una chiave che non entra nelle copie.
2. Togliere i segreti dalle copie (come `chiave_segreti`) e rifarli a mano dopo un ripristino.
3. Non fare niente e dichiararlo: archivi, password e chiavetta di casa valgono come segreti.

La terza è lo stato di oggi. Nell'informativa privacy non c'è niente da cambiare per questo: il testo parla di
password degli utenti, che sono impronte Argon2.

**Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita e dedicata** per sviscerare ogni
dettaglio.
