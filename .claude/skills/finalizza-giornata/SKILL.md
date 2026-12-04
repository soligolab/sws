---
name: finalizza-giornata
description: Chiusura di fine sessione — fa tutte le domande subito, in un passo solo, poi lavora fino in fondo senza supervisione. Verifica rami aperti e lavoro non committato, esegue i controlli della CI, scrive il riepilogo in STATUS.md, aggiorna CHANGELOG.md, committa i meta file e fa push su origin, così che /riprendi possa ripartire da un'altra macchina. Usala a fine giornata, quando il maintainer chiede esplicitamente di chiudere e pushare.
---

# Finalizza giornata — chiusura e push di fine sessione

Questa skill **non sostituisce** il ciclo per-task di `CLAUDE.md` (branch → sviluppa → verifica →
squash-merge → elimina ramo): presuppone che quel ciclo sia già stato seguito durante la sessione
per ogni pezzo di lavoro. Il suo compito è chiudere la *giornata*, non un singolo task — e fare da
sola l'unica cosa che il resto del flusso lascia sempre in sospeso: il push.

Invocare questa skill **è** l'istruzione esplicita richiesta dalla regola 1 di `CLAUDE.md` ("mai
`git push` senza un'istruzione esplicita nella sessione corrente") per la sessione in corso. Non
generalizza in un'abitudine di push automatico: la prossima sessione richiede una nuova
invocazione, esplicita quanto questa.

## La regola: tutte le domande subito, poi nessuna (04-12-2026)

Richiesta del maintainer, 04-12-2026: «vorrei modificare la skill finalizza-giornata in modo che chieda tutte le
autorizzazioni e faccia tutte le domande subito e poi possa essere sicuro che faccia il suo lavoro fino in fondo
anche senza supervisione. Ora mi succede che la avvio, esco dall'ufficio e al rientro stava aspettando una risposta,
ma nel frattempo ho fatto riprendi su un pc diverso e ho lavorato».

Quindi:

1. **Il passo 0 è l'unico che fa domande**, con **una sola** chiamata a `AskUserQuestion` (al più 4 domande, a
   risposta multipla, la scelta sicura per prima). Se la ricognizione non trova niente da decidere, non si chiede
   niente.
2. **Dopo il passo 0 non si chiede più niente** e non si aspetta nessuna risposta: né `AskUserQuestion`, né una
   domanda nel testo seguita dalla fine del turno. Ogni caso che il passo 0 non ha coperto prende la **scelta
   sicura** scritta nel passo che lo incontra, e finisce nel riepilogo.
3. **La scelta sicura non perde lavoro e non pubblica niente di rosso**: si committa su un ramo invece di buttare via,
   si pusha un ramo invece di `main`, si scrive in `STATUS.md` cosa è rimasto da decidere. Mai `--force`, mai un
   merge o un rebase sulla storia di un'altra macchina.
4. **La skill finisce sempre**: anche quando un passo non riesce, i passi dopo che si possono fare si fanno, e il
   riepilogo dice cosa non è andato.
5. **Nessuna conferma di permesso** (04-12-2026, il maintainer: «la skill mi chiede ancora queste conferme»). Un
   comando fuori dalle regole di `.claude/settings.json` ferma la skill su una richiesta di permesso, come una domanda.
   Quindi:
   - **un comando per chiamata**, nella forma esatta di una regola: `cargo …`, `pnpm …` (dentro `sws-runtime/` o
     `sws-editor/` con `cd <cartella> && …`), `./scripts/…`, `git fetch|status|log|branch|add|commit -s|tag …`;
   - **niente comandi composti** con `;`, `{ … }`, `for`, `if`, pipe o redirezioni verso file, e **niente script
     `python3`**: un controllo per chiamata, e i file (`STATUS.md`, `CHANGELOG.md`, `NOVITA.yaml`) si scrivono con
     Edit e Write;
   - **i push** sono solo quelli che le regole consentono: `git push origin main`,
     `git push origin main:refs/heads/finalizza/<host>-<data>`, `git push origin wip/<…>` (o con `-u`). Un ramo aperto
     (`feat/…`, `fix/…`) da pushare si copia prima in un ramo locale `wip/<host>-<data>-<nome>`
     (`git branch wip/<host>-<data>-<nome> <ramo>`), e si pusha quello: `git push origin wip/<host>-<data>-<nome>`.
     Il riepilogo dice il nome, così `/riprendi` lo trova;
   - uno strumento che non è una shell (la notifica, `ListAgents`) può chiedere il permesso alla prima chiamata: se lo
     chiede, si salta e il riepilogo lo dice.

## 0. La ricognizione e le domande

Solo lettura, pochi secondi:

- `git branch -v` (i rami diversi da `main`, da `backup/main-pre-riscrittura-2026-09-09` e da `release/X.Y`);
- `git status --short` (il lavoro non committato, diviso in meta — `STATUS.md`, `CHANGELOG.md`, `NOVITA.yaml`,
  `docs/**`, `CLAUDE.md`, `.claude/**` — e il resto);
- `git fetch --quiet origin` e `git log --oneline main..origin/main` (lavoro pushato da un'altra macchina);
- `ListAgents`, se c'è: un'altra sessione sws attiva **nella stessa cartella** si nomina nel riepilogo, e non si
  toccano i suoi rami.

Poi **una** `AskUserQuestion` con le sole domande che servono:

| Se c'è | Domanda | Opzioni (la prima è la scelta sicura) |
|---|---|---|
| un ramo aperto | «Il ramo `<nome>`: cosa ne faccio?» (un ramo per domanda; con più di due rami, una domanda sola per tutti) | **Push del ramo com'è, come `wip/<host>-<data>-<nome>`** (resta aperto, `/riprendi` lo trova) · Squash in `main` se i controlli sono verdi, poi elimina il ramo · Lascialo solo su questa macchina |
| codice non committato fuori dai meta | «Ci sono modifiche non committate a `<file>`: cosa ne faccio?» | **Commit su un ramo `wip/<host>-<data>` e push del ramo** · Lasciale come sono, non le tocco |
| `main` indietro rispetto a origin | «Origin ha N commit che qui non ci sono (`<primo>`…): come pusho?» | **Push dei miei commit su un ramo `finalizza/<host>-<data>`** · Fast-forward di `main` se i miei commit non toccano gli stessi file, poi push |
| sempre, se c'è qualcosa da pushare | «Se un controllo resta rosso anche dopo le correzioni meccaniche?» | **Push su un ramo `finalizza/<host>-<data>`, `main` non si pusha** · Nessun push, solo il riepilogo |

Con le risposte, scrivi in una riga il piano di quello che farai, poi esegui i passi da 1 a 9 **senza fermarti**.

## 1. I rami aperti

- Un ramo già mergiato (`main^{tree}` coincide con `<ramo>^{tree}`): si elimina con lo stesso controllo del ciclo
  per-task, senza chiedere.
- Gli altri: come ha risposto il maintainer al passo 0. Lo squash si fa solo dopo i controlli verdi (passi 3 e 3b) sul
  ramo; se un controllo è rosso, lo squash **non** si fa e il ramo si pusha com'è.
- Un ramo nato dopo il passo 0 (non dovrebbe succedere): scelta sicura, push del ramo com'è.
- `backup/main-pre-riscrittura-2026-09-09` non è un ramo di lavoro e non si tocca. I rami `release/X.Y` si pushano come
  `main`, nominandoli.

### Quello che `git branch -v` non può vedere (2026-09-17)

La notte fra il 16 e il 17-09-2026 questa skill ha chiuso una giornata dicendo «nessun ramo
aperto, working tree pulito, niente da committare né da pushare». Tutte e tre le affermazioni
erano **vere in quel checkout e false nel repo**: su un'altra macchina era in corso una release,
e il tag `2.8.0` non è mai arrivato su origin.

Un checkout non vede i commit locali di un checkout sorella, e nessuna guardia può cambiarlo.
Quello che si può fare è **guardare origin invece che solo sé stessi**, ed è quello che ora fa
`check_release_coerente.sh` (passo 3, dentro `check_static.sh`): se un tag di versione esiste solo
qui, o se una versione del `CHANGELOG.md` non ha un tag, la giornata non è chiusa. Il passo 0 guarda
anche `main..origin/main`: è il caso del 04-12-2026, una skill ferma su una domanda mentre il
maintainer lavorava già su un altro PC.

## 2. Il lavoro non committato

- Solo file meta: si finalizzano al passo 7.
- Codice o contenuto (template, sinottici, sorgenti): come ha risposto il maintainer al passo 0. La scelta sicura è
  un ramo `wip/<host>-<data>` con un commit `wip: lavoro non finito del <data> su <host>` e il push del ramo: **non**
  si committa su `main` codice che non è passato dalla definition of done.

## 3. Definition of done

`cargo check` verde **e** `pnpm build` verde **e** `./scripts/check_static.sh` verde. Se il lavoro della sessione è
già stato verificato passo per passo durante il ciclo per-task, questo è un ricontrollo, non una sorpresa attesa.

## 3b. I controlli della CI, prima che li faccia lei (richiesta del maintainer, 04-11-2026)

La CI di GitHub (`.github/workflows/ci.yml`) gira sui push a `main` e fa cose che la definition of done non fa.
Il 04-11-2026 è arrivata la mail con tre job rossi — Rust lint, TS lint, Rust audit — rossi da settimane senza che
nessuno lo sapesse da qui: `cargo fmt --check` non era mai passato (2506 blocchi), clippy con `-D warnings` aveva
una ventina di errori, eslint quattro, e `cargo audit` sedici avvisi nuovi. Parole del maintainer: «queste
operazioni nelle operazioni di fine giornata».

Quindi, prima del push, gli stessi comandi della CI:

```
cd sws-runtime && cargo fmt --check && cargo clippy -- -D warnings && cargo audit
cd sws-editor  && pnpm lint && pnpm type-check
```

**Le correzioni meccaniche si fanno senza chiedere**, ciascuna in un commit a parte su un ramo di lavoro (mai
direttamente su `main`; se il lavoro è già in `main`, su un ramo `fix/finalizza-<data>` poi squashato):

- `cargo fmt --check` rosso: `cargo fmt`, commit di sola formattazione;
- una fixture o uno schema generati e vecchi (`gen_synoptic_schema.py`, `check_fixture_template.sh --aggiorna`):
  si rigenerano, guardando che il diff sia quello atteso;
- `cargo audit` rosso: `cargo update -p <crate>@<versione>` per le correzioni compatibili.

**Non si fanno da sole**, e il controllo resta rosso: un `#[allow(...)]`, una riga nuova in
`sws-runtime/.cargo/audit.toml`, un errore di clippy o di eslint che chiede di cambiare il comportamento, un test
rosso. Allora vale la risposta del passo 0 (la scelta sicura: ramo `finalizza/<host>-<data>`, `main` non si pusha),
e il rilievo va nel riepilogo di `STATUS.md` con il comando e la riga d'errore.

Se `cargo audit` non c'è: `cargo install cargo-audit --version 0.22.2 --locked` (la versione della CI).

## 4. Il riepilogo in STATUS.md

Scrivi (o aggiorna) in cima a `STATUS.md` una sezione nello stesso stile già in uso:

```
## ▶ Riprendere da qui — <breve titolo> (YYYY-MM-DD, `<host>`)

- cosa è stato fatto in questa sessione, con riferimento agli hash di commit dove utile
- cosa resta aperto, se qualcosa è stato lasciato a metà
- il prossimo passo suggerito
- cosa ha deciso questa skill da sola (rami pushati invece di mergiati, controlli rossi, `main` non pushato)
```

Questo è **esattamente** ciò che `/riprendi` legge per primo su un'altra macchina (passo 2 di
quella skill: "Guarda `docs/plans/README.md`... proponi di ripartire da lì"; e più a monte, il
rituale di inizio sessione di `CLAUDE.md` legge `STATUS.md` come secondo file). Deve bastare a
ricostruire il contesto senza dover rileggere la conversazione originale. Se il push va su un ramo
`finalizza/…` invece che su `main`, il riepilogo lo dice nella prima riga: `/riprendi` deve trovarlo.

## 5. CHANGELOG.md

Se in questa sessione sono stati aggiunti, corretti o rimossi comportamenti visibili non ancora
loggati sotto `[Unreleased]`, aggiungili ora. E per quelli che nota chi usa il pannello, una voce
breve in `NOVITA.yaml`, **italiano e inglese**: è quella che il pannello mostra prima di aggiornare
(dal 28-09-2026; il CHANGELOG resta per chi sviluppa).

## 6. Niente decisioni architetturali prese qui

Se durante la sessione è emersa una decisione architetturale mai presa, verifica che esista già
il suo **seme** in `docs/plans/semi/`; se non c'è, scrivilo (idea, misure, la frase della sessione di plan) — non
deciderla in questo passaggio (regola 3 di `CLAUDE.md`).

## 7. Commit dei meta file

Solo i file meta toccati (`STATUS.md`, `CHANGELOG.md`, `NOVITA.yaml`, eventuali `docs/**`):

```
git add STATUS.md CHANGELOG.md ...
git commit -s -m "docs: chiusura sessione del <data> — <breve riepilogo>"
```

## 8. Push

Prima del push, di nuovo `git fetch --quiet origin`: fra il passo 0 e adesso un'altra macchina può avere pushato.

- **`main` in pari o avanti rispetto a origin, controlli verdi**: `git push origin main` (e i rami che il passo 0 ha
  detto di pushare, nominandoli).
- **Origin ha commit che qui non ci sono**: come ha risposto il maintainer al passo 0. La scelta sicura: i commit
  locali vanno su `finalizza/<host>-<data>` (`git push origin main:refs/heads/finalizza/<host>-<data>`), `main`
  locale resta com'è, e il riepilogo lo dice. Mai `--force`, mai un merge o un rebase automatici.
- **Un controllo rosso**: come ha risposto il maintainer al passo 0 (scelta sicura: lo stesso ramo `finalizza/…`).
- **Il push fallisce per la rete**: quattro tentativi con attesa crescente (2, 4, 8, 16 s); poi si prosegue e il
  riepilogo lo dice.

## 8b. La cache incrementale di cargo

**Dopo** il push, mai prima — una pulizia non deve poter far fallire la chiusura:

```
./scripts/pota_incremental.sh --esegui
```

Toglie le cartelle di `*/incremental/` non toccate da 2 giorni nei tre target del repo; mai `deps/`, mai la
cross-build `aarch64`, e salta da sé un target con una compilazione in corso. Il 03-10-2026 erano 84,5 GB su un
disco al 97 %, e il `cargo check` dopo ha impiegato 6 s. Se esce con un errore, riportalo e prosegui: la giornata
è già chiusa. Riporta nella conferma finale la riga che stampa («liberati N GB»).
Piano: `docs/archive/2026-09-29-pulizia-disco-periodica.md`.

## 9. Conferma finale

Riporta al maintainer, in poche righe:

- cosa è stato pushato e dove (`main` o il ramo `finalizza/…`, con l'hash finale);
- cosa la skill ha deciso da sola dopo il passo 0, e perché;
- quanto ha liberato la potatura della cache incrementale;
- che lo stato è pronto per `/riprendi` da qualunque macchina.

Se c'è lo strumento delle notifiche (`PushNotification`), manda anche una notifica breve con la prima riga del
riepilogo: il maintainer spesso non è davanti allo schermo quando la skill finisce.
