# Console: i numeri delle aziende, la scheda in quattro parti, e il cestino di aziende e utenti

> Piano dell'11-12-2026. Ramo `feat/company-delete-trash`, da `main`. Quattro fasi, un commit per fase.
> Ultracode: spento. Le fasi sono in sequenza e toccano gli stessi file.

## Contesto

L'11-12-2026 il maintainer ha messo `edp@pixsys.net` nell'azienda Pixsys e ha guardato la pagina «Companies» della
console di `sws.soligo.net`. Le sue richieste:

- «aggiungi qualche informazione sul numero di utenti e di progetti e un controllo nel caso cercassi di cancellare una
  azienda con progetti»;
- «se elimino una azienda o un utente che ha progetti fai un passaggio per il cestino + 30gg di retention, giusto per
  sicurezza»;
- la scheda dell'azienda «è troppo lungo, non è responsive e molte funzioni non sono implementate».

## Misure dell'11-12-2026

- **La console non elimina né aziende né utenti.** `console/Aziende.tsx` cambia nome, stato, marchio, limiti e posta.
  `console/Persone.tsx` ha «deactivated» e la «×» che toglie un'appartenenza.
- Le cancellazioni vere sono tre, in `sws-identita`: `reject_sign_up` (registrazione rifiutata), e in
  `ciclo_di_vita.rs` l'account chiuso da sé e quello inattivo, tutti e due con 30 giorni (`PREAVVISO`). Valgono solo
  per chi si è registrato da sé (`da_se`).
- **Il cestino dei progetti esiste** (`sws-web/src/trash.rs`, 13-11-2026): un file `.cestino` nella cartella del
  progetto, `RETENTION_DAYS = 30`, `purge` ogni ora.
- `GET /api/amministrazione/risorse` dà già, per azienda: `progetti`, `progetti_byte`, `storico_byte`, `pannelli`,
  `pannelli_collegati`. La misura del disco ha una cache di 60 s. **Manca il numero degli utenti.**
- I progetti di un'azienda stanno in `<radice>/<cartella>/<nome>`; quelli dell'azienda implicita in `<radice>/<nome>`.
- `appartenenze_di` (`projects.rs`) dice quali aziende vede un utente: è il solo posto da cui passa la visibilità.
- `membri` ha `ON DELETE CASCADE` verso `aziende` e `utenti`. Lo schema di `identita.db` è alla revisione 9.
- Nessuna funzione sposta un progetto da un'azienda a un'altra.
- La scheda dell'azienda è una colonna sola con 9 campi e 4 avvisi. Elenco e scheda stanno affiancati a ogni larghezza.

## Decisioni del maintainer (11-12-2026)

| Punto | Scelta |
|---|---|
| Pannelli di un'azienda nel cestino | restano abbinati per i 30 giorni |
| Utente eliminato | disattivato per 30 giorni, ripristinabile |
| Chi elimina un'azienda | solo l'amministratore di piattaforma |
| Progetti di un'azienda eliminata | la conferma offre il cestino, oppure lo spostamento in un'altra azienda |
| Scheda dell'azienda | quattro schede: Generale, Limiti, Posta, Eliminazione; un solo Save nella testata fissa |
| Campi senza effetto (versione, progetti aperti) | restano come sono, con i loro avvisi |
| Schermo stretto | prima l'elenco, poi la scheda a tutta larghezza con «← Aziende»; anche per «People» |
| Tabella «Companies» | utenti, progetti, pannelli abbinati, spazio usato; la colonna «Version» si toglie |

## Fase A — i numeri nella tabella

- `sws-identita`: `conta_membri()` → mappa azienda → numero di membri.
- `risorse` (`amministrazione.rs`): il campo `utenti` per azienda, fuori dalla cache del disco.
- `Aziende.tsx`: la tabella legge anche `risorse` e mostra quattro colonne nuove. Un numero non ancora arrivato è «…»,
  non «0». La colonna «Version» esce dalla tabella; il campo resta nella scheda.
- Test: Rust per `conta_membri`; vitest per le colonne.

## Fase B — la scheda in quattro parti, e lo schermo stretto

- `Aziende.tsx`: testata fissa con nome, schede e Save (regola UI 4); sotto scorre solo il contenuto.
  - **Generale**: nome, stato, marchio, i numeri della fase A.
  - **Limiti**: versione predefinita, spazio, progetti aperti, progetti in tutto, pannelli.
  - **Posta**: i campi SMTP e la prova.
  - **Eliminazione**: vuota fino alla fase C; la vede solo l'amministratore di piattaforma.
- Il Save resta uno e salva tutte le schede con modifiche. Una scheda con modifiche non salvate ha un segno.
- Sotto 900 px: si vede l'elenco; un tocco apre la scheda a tutta larghezza, con «← Aziende». Stessa regola in
  `Persone.tsx`. Un componente comune `console/ElencoEScheda.tsx` fa la scelta per le due pagine.
- Test: vitest per le schede, per il Save unico e per il passaggio elenco → scheda.

## Fase C — l'azienda nel cestino

- Schema 10: `aziende.cestino_ms INTEGER`, `aziende.cestino_da TEXT`. Lo `stato` non cambia, così il ripristino
  riporta l'azienda com'era.
- `sws-identita`: `cestina_azienda`, `ripristina_azienda`, `aziende_scadute(ora)`, `elimina_azienda`. Mai l'azienda
  implicita.
- `appartenenze_di` salta le aziende nel cestino: i membri non le vedono e i loro progetti non si aprono.
- `DELETE /api/amministrazione/aziende/:id` (solo piattaforma):
  - senza conferma risponde 409 con utenti, progetti e pannelli: è il controllo chiesto;
  - con `conferma: "<nome>"` e `progetti: "cestino"` mette l'azienda nel cestino e spegne i suoi container aperti;
  - con `progetti: {"sposta_in": <id>}` prima sposta le cartelle dei progetti nell'altra azienda. Un nome già
    presente là ferma tutto con 409 e l'elenco dei nomi: niente si sposta a metà.
- `POST /api/amministrazione/aziende/:id/ripristina`.
- `trash::purge`: un'azienda nel cestino da 30 giorni si elimina con la sua cartella. Gli utenti che si erano
  registrati da sé e non hanno altre aziende vanno con lei, come in `reject_sign_up`. Gli abbinamenti dei pannelli si
  tolgono qui, non prima.
- Console: scheda «Eliminazione» con i numeri, la scelta cestino o sposta, e il nome da scrivere. La tabella mostra
  «nel cestino, ancora N giorni» e «Ripristina».
- Audit: `amministrazione.azienda_cestinata`, `…_ripristinata`, `…_eliminata`, `…_progetti_spostati`.
- **Da misurare all'inizio della fase**: come il registro dei progetti e gli abbinamenti dei pannelli nominano un
  progetto (`project_registry::riferimento`), perché lo spostamento cambia quel nome.
- Test: Rust per cestino, ripristino, scadenza, spostamento con e senza collisione; vitest per la conferma.

## Fase D — l'utente nel cestino

- Schema 10 (con la fase C): `utenti.cestino_ms`, `utenti.cestino_da`. Separati da `chiuso_ms`, che è la scelta
  dell'interessato e ha le sue regole (`da_se`).
- `DELETE /api/amministrazione/utenti/:id`: l'utente è disattivato subito e perde le sessioni. Mai l'ultimo
  amministratore di piattaforma, mai sé stessi.
- Le aziende in cui è il solo membro vanno nel cestino con lui (fase C), e tornano con lui.
- `POST …/utenti/:id/ripristina`. Dopo 30 giorni la `purge` lo elimina.
- Console «People»: «Elimina» con la conferma che dice quali aziende e quanti progetti vanno nel cestino; riga «nel
  cestino, ancora N giorni» e «Ripristina».
- Test: Rust e vitest come per la fase C.

## Chiusura

- `CHANGELOG.md`, `NOVITA.yaml` (it/en), `docs/HOWTO.md`: un capitolo «Eliminare un'azienda o un utente dal cloud».
- `docs/COLLAUDI_IN_SOSPESO.md`: le voci del collaudo, da provare su `sws.soligo.net` dopo una dev.
- CasaDomotica: niente da adeguare, la console è del cloud.

## Verifica

1. `cargo check`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
2. `pnpm build`, `pnpm lint`, `pnpm type-check`, `pnpm exec vitest run`.
3. `./scripts/check_static.sh`.
4. A mano sul gateway locale (HOWTO §23): due aziende, un progetto ciascuna; cestino, ripristino, spostamento.
5. Collaudo del maintainer con `/test-changes`, poi squash in `main`.
