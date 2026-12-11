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

## Fase C — l'azienda nel cestino (fatta l'11-12-2026)

Come è stata fatta (il testo di prima proponeva colonne in `aziende` e `DELETE`; l'implementazione ha preso tabelle a
parte e rotte `/trash`):

- Schema 10 di `identita.db`: tabella `company_trash (company_id, since_ms, by_user, with_user)`. Lo `stato` non
  cambia, così il ripristino riporta l'azienda com'era. Codice in `sws-identita/src/trash.rs`.
- `appartenenze_di` salta le aziende nel cestino: i membri non le vedono. Il gateway (`assicura_aperto`) risponde 410
  per un'azienda nel cestino e 409 per un progetto nel cestino.
- Rotte, solo piattaforma (`sws-web/src/admin_trash.rs`):
  - `GET /api/amministrazione/aziende/:id/trash`: utenti, progetti, pannelli abbinati, progetti aperti;
  - `POST` la stessa rotta con `{conferma: "<nome>", sposta_in?: <id>}`: chiude i progetti aperti, poi (se chiesto)
    sposta le cartelle dei progetti e gli abbinamenti dei pannelli nell'altra azienda, poi mette l'azienda e i suoi
    progetti nel cestino (il segno `.cestino` di ogni progetto, con `with_company`). Un nome già presente nella
    destinazione ferma tutto con 409 `names_taken` e i nomi: niente si sposta a metà;
  - `POST …/aziende/:id/restore`.
- I pannelli restano abbinati per 30 giorni. Lo spostamento li porta con i progetti.
- `trash::purge`, ogni ora: un'azienda nel cestino da 30 giorni si elimina con la sua cartella, gli abbinamenti dei
  pannelli e gli utenti registrati da sé senza altre aziende.
- Console: scheda «Delete», solo per la piattaforma e mai sull'azienda implicita (`console/Cestino.tsx`). La tabella
  mostra «cestino · N gg» al posto dello stato.
- Audit: `amministrazione.azienda_cestinata`, `…_ripristinata`, `…_eliminata`, `amministrazione.progetti_spostati`.
- Test: Rust in `admin_trash.rs`, `trash.rs` (web e identità); vitest `tests/cestinoConsole.test.tsx`.

## Fase D — l'utente nel cestino (fatta l'11-12-2026)

- Schema 10: tabella `user_trash (user_id, since_ms, by_user)`, separata da `chiuso_ms` (la scelta dell'interessato).
- `GET` e `POST /api/amministrazione/utenti/:id/trash` (`{conferma: "<mail>"}`, maiuscole indifferenti): l'utente è
  disattivato subito e perde le sessioni. Mai un amministratore di piattaforma, mai sé stessi.
- Le aziende in cui è il solo membro vanno nel cestino con lui (`with_user`), con i loro progetti, e tornano con lui.
- `POST …/utenti/:id/restore`. Dopo 30 giorni la `purge` lo elimina.
- Console «People»: in fondo alla scheda «Delete the user», con le aziende che vanno con lui e la mail da scrivere;
  la riga dice «cestino · N gg».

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
