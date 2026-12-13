# Claude Code Instructions

> Auto-loaded when this repo is opened. Process and pointers only — never duplicated context.
> The maintainer writes in Italian; reply in Italian.

## Hard rules

1. **Never `git push`** without an explicit instruction in the current session. Confirming that a feature works is *not* approval to push.
2. **Never commit directly to `main` or to a `release/X.Y` branch**, except meta commits (`STATUS.md`, `CHANGELOG.md`, `CLAUDE.md`, `docs/**`), the squash merges described below, and the version commits (`chore(dev)`, `chore(rc)`) described in `docs/HOWTO.md` §19.
3. **Never resolve an item in `docs/OPEN_QUESTIONS.md`**, and since 2026-09-18 **never add one either**: a new open question becomes a **short plan file** in `docs/plans/` (see «Plans»). The questions file is frozen — it keeps its numbers and its references, nothing more.
4. **Never ask permission for commands allowed in `.claude/settings.json`** (cargo, pnpm, git, ls/cat/grep, mkdir, podman…). Just run them. If a safe, recurring command is denied, propose a specific allow rule — never `Bash(*)`.
5. **Never SSH into a test device without asking** — addresses change every session.
6. **`docs/CONTEXT.md` beats `docs/SWS_Project_Specification.md`** wherever they conflict, until the PoC graduates to a product. The spec is the long-term destination; CONTEXT.md is the short-term reality.

## Regole UI dell'editor (decise dal maintainer, 2026-08-23)

1. **WYSIWYG obbligatorio.** Il ramo edit-mode di ogni oggetto sinottico DEVE usare lo stesso
   rendering del runtime — pattern: contenuto reale + `pointerEvents:"none"` + hit-rect
   trasparente per selezione/drag (come gauge/symbol/faceplate/grid). I placeholder che
   divergono per contenuto o dimensioni sono bug, non scorciatoie. Dati live veri quando
   disponibili; widget con storico: una fetch al mount, niente polling in edit. Gli effetti
   runtime (blink, motion, flusso pipe, bordo allarme, stale) si previsualizzano col toggle
   "Anteprima effetti" della toolbar, spento di default.
2. **Una sezione per dato.** Mai due punti del pannello proprietà che scrivono lo stesso
   campo; se esistono variante semplice e avanzata, sopravvive solo quella completa. Il campo
   `tag` generico compare solo sui tipi che lo usano come dato primario; per gli altri vive
   nella sezione qualità come "Tag di stato (allarme/stale/qualità)".
3. **Ciò che si crea chiede prima il nome** (2026-11-23), quando quel nome si usa altrove: id, tag,
   collegamenti (ingressi, parti, gruppi, bocche, simboli; non i rettangoli e le ellissi, che si
   nominano raggruppandoli). Annulla non crea niente. Il resto dell'IDE si allinea man mano.
   Nato dal collaudo della rc.29 sul WP630: «+ nuovo ingresso…» creava un ingresso senza nome, e
   gli ingressi «si scambiavano» fra gli effetti.
4. **Il Save sta in alto a destra, nella testata fissa del form** (2026-11-25). La testata non scorre: titolo, testo
   d'aiuto, azioni della scheda e Save. Scorre solo il contenuto sotto. Il Save resta **uno solo** e salva tutte le
   schede con modifiche (decisione del 22-09-2026, confermata il 25-11). La conferma è una **barra verde** ben
   visibile. Il resto dell'IDE si allinea man mano. Nato dal collaudo della 2.27.0-dev.3: il «Salvato» della pagina
   Utenti, piccolo nella colonna «Aggiornato», il maintainer l'ha visto al terzo tentativo; nella scheda Tags le righe
   scorrevano sotto il pulsante.

## CasaDomotica, il progetto di riferimento (decisione del maintainer, 2026-10-16, rivista il 2026-11-25)

**CasaDomotica è l'impianto vero di casa del maintainer, e un progetto su cui lavora.** Dice se il prodotto regge in un
impianto che gira: sorgenti vere, allarmi veri, 540 MB di storico. Non è un banco di prova: non si rompe e non ci si
lasciano esperimenti. Parole del maintainer (25-11-2026): «non rompere il progetto (è un progetto reale su cui lavoro)
ma tenerlo allineato alle novità e funzioni che vengono introdotte».

1. **Compatibilità.** Una modifica che cambia qualcosa che CasaDomotica usa già (una chiave rinominata senza alias, un
   default che cambia aspetto o comportamento, un campo tolto, un controllo nuovo del validatore) porta con sé l'elenco
   di cosa adeguare in CasaDomotica. La sessione lo propone al maintainer.
2. **Proposte.** A ogni dev o rc la sessione propone le novità che possono servire alla casa: un elenco breve, con il
   posto dove andrebbero. Entrano solo quelle che il maintainer sceglie.
3. **Come si tocca.** Ogni modifica si fa dopo il sì del maintainer, anche quella di sola compatibilità. Prima una copia
   di sicurezza (`project.yaml.prima-<cosa>-<data>`), dopo un resoconto. Mai tag, oggetti o pagine di prova: si prova
   su una copia o su un template.
4. **Gli esempi stanno nei template.** L'esempio che fa vedere o prova una funzione nuova va nei gemelli
   `demo-items-web`/`-lvgl` (guardia `check_demo_templates.sh`, 39 tipi su 39) o nel template del suo dominio (per
   esempio `plx800-io`). Viaggiano con git e non toccano l'impianto.

Fino al 25-11-2026 la regola diceva «quando una funzione visibile entra in `main`, va messa anche in CasaDomotica», e i
piani ci mettevano esempi: il 24-11 ne sono stati tolti 16 tag di prova e un faceplate di prova. Il maintainer: «non
serve importare tutto, mi sa che ti ho dato delle disposizioni sbagliate». Il piano d'origine è in
[archivio](docs/archive/2026-10-16-casadomotica-progetto-di-riferimento.md). Le due domande che lasciava aperte —
versionarla, e separarla dall'impianto di casa — sono nel seme
[CasaDomotica versionata e separata](docs/archive/2026-10-21-casadomotica-versionata-e-separata.md), lasciato il
05-11-2026: per ora non si fanno.

## Il validatore di SWS: `examples/templates/sws-validator` (decisione del maintainer, 2026-12-02)

**`sws-validator` è il progetto di prova vivo di SWS**, non un esempio per i clienti. Ha una pagina per ogni funzione, e
cresce con il prodotto. Parole del maintainer: «quando serve genero un progetto a partire da questo template e mi
troverò tutte le funzioni di SWS man mano che evolve». È quello che CasaDomotica doveva essere all'inizio.

1. **Una funzione visibile nuova porta la sua prova nel validatore**: una sottopagina (o oggetti in una esistente) e
   una sezione nel suo `README.md`, con «where — objects, action, Correct if». Una funzione cambiata aggiorna le due.
2. **Le pagine stanno in un albero**: un gruppo per tema alla radice di `page_tree`, le prove come sottopagine. Il piede
   della cornice sceglie il gruppo, la testata la pagina del gruppo.
3. **La lingua è l'inglese**, con l'italiano come seconda lingua. Lo spagnolo non c'è. L'italiano resta per parlare con
   il maintainer.
4. **`project.yaml` è la sorgente**: si modifica a mano, come ogni progetto.
5. **Le regole dei template** valgono come dice `examples/templates/README.md` («Il validatore»): R3 e R7 no, R2 con due
   lingue, le altre sì.
6. Un collaudo che il validatore copre rimanda a lui da `docs/COLLAUDI_IN_SOSPESO.md`.

## I file di lavoro stanno in `sws/tmp/` (regola del maintainer, 2026-10-22)

**Qualunque file che il maintainer debba guardare va in `sws/tmp/`, mai in `/tmp`.** Istantanee
del pannello, confronti prima/dopo, misure, log di una prova, pagine HTML di anteprima: dentro il
checkout, non nella cartella temporanea della macchina.

Il motivo e' banale e non si risolve da solo: **il maintainer lavora in remoto sulle macchine di
sviluppo**, e `/tmp` di quelle macchine non lo raggiunge. Una cartella dentro il progetto si',
perche' e' la stessa che ha gia' aperta. Il 22-10-2026 una sessione ha prodotto undici immagini
di confronto in `/tmp` e nessuna era apribile: «al posto di usare /tmp (a cui non riesco ad
accedere da qua) usa una cartella tmp all'interno del progetto».

La cartella e' in `.gitignore` (`/tmp/`) e porta un `LEGGIMI.md` che spiega cos'e'. Si puo'
svuotare in qualunque momento: e' materiale di una sessione, non del progetto. Quello che merita
di sopravvivere alla sessione va in `docs/` e si committa.

Vale su **tutte** le macchine di sviluppo, ed e' per questo che sta qui e non in una memoria
locale: `CLAUDE.md` viaggia con git, `~/.claude/` no — stesso motivo per cui i piani stanno in
`docs/plans/`.

## Si scrive con le regole di ASD-STE100 (regola del maintainer, 2026-11-24)

**Le risposte in chat, i messaggi di commit, i documenti in `docs/`, `STATUS.md`, `CHANGELOG.md`, i commenti nel
codice e i testi dei file di lingua seguono le regole di scrittura di ASD-STE100** (Simplified Technical English), con
una coerenza di circa l'80%: è la regola di default, e cede solo a un termine tecnico, a un nome del codice o a una
citazione. Parole del maintainer: «Puoi usarlo di default con una coerenza dell'80% per tutte le risposte?», poi
esteso a documenti, commit, commenti e file di lingua.

- **In inglese** (commenti, messaggi di log, testi `en` dei file di lingua): STE completo, regole e dizionario.
- **In italiano** (chat, commit, `docs/`, testi `it`): le regole di scrittura; il dizionario di STE è solo inglese.
- Le regole: frasi corte (al più 20 parole per un'istruzione, 25 per una descrizione); un'istruzione per frase; le
  procedure in un elenco numerato nell'ordine dei passi; forma attiva con il soggetto esplicito; un termine per ogni
  concetto, senza sinonimi; il numero preciso, non una parola vaga; paragrafi corti con un argomento; le avvertenze
  prima del passo a cui si riferiscono.
- **Si applica man mano**, come la regola del codice in inglese: il testo nuovo nasce così, quello esistente non si
  riscrive di passaggio.

## Il codice si scrive in inglese, ovunque (regola del maintainer, 2026-11-13)

**Tutto il codice è in inglese**: nomi di file e cartelle, moduli, tipi, funzioni, variabili, costanti, campi e chiavi
dei formati (`project.yaml`, i file di `config/`, JSON), rotte delle API, argomenti e variabili d'ambiente, test,
script, **commenti e messaggi di log**. Parole del maintainer: «una regola stringente per cui tutto il codice deve
essere in inglese ovunque (ad eccezione ovviamente dei file di lingua)».

**Restano in italiano**, perché non sono codice: i file di lingua (`sws-editor/src/i18n/*.json`, i testi di sistema dei
viewer, le voci `it` di `NOVITA.yaml`), i documenti in `docs/`, `STATUS.md`, `CHANGELOG.md`, `CLAUDE.md`, i messaggi
di commit e le risposte al maintainer. Un testo che vede l'utente sta in un file di lingua, non nel codice.

**Si sistema man mano, non tutto insieme** (decisione dello stesso giorno: «per ora lo si può fare gradualmente man
mano che si lavora»), con due regole diverse per il codice nuovo e per i nomi che esistono già:
- il codice **nuovo** nasce in inglese, anche dentro un file ancora in italiano. Su questo punto la regola batte
  l'abitudine di scrivere come il codice intorno;
- un nome **esistente** non si traduce di passaggio. Si cambia solo con un **commit dedicato**: un concetto alla volta,
  **ovunque** compaia (modello, API, runtime, viewer, IDE, script, guardie `check_*.sh`, test, fixture), e nient'altro
  nello stesso commit. Parole del maintainer: «l'IDE è comune, forse conviene aggiornare una cosa alla volta e
  ovunque», e «vincolare le traduzioni a dei commit dedicati in modo da identificarli e poterli revisionare». Il
  messaggio comincia con `refactor(en):` e dice il prima e il dopo (`refactor(en): pannello → panel`), così
  `git log --grep 'refactor(en)'` li elenca tutti;
- il nome inglese viene dal **glossario** (nel seme qui sotto, finché non ha un file suo): un concetto che non c'è
  ancora si aggiunge al glossario prima del commit, non si inventa nel commit;
- non si traduce codice che il lavoro in corso non chiede di tradurre.

**La compatibilità, per ora, la fanno i progetti, non il codice**: una chiave di `project.yaml` rinominata non porta
un alias in lettura; i progetti si aggiornano nel cloud e nell'IDE e si rimandano al dispositivo col deploy.
**Eccezione: i file di stato del dispositivo** in `config/` (`abbinamento.json`, `pannelli.yaml`, `utenti_*`, i
certificati conosciuti…), che nessun deploy riscrive: rinominarli senza che il runtime sposti il file vecchio
all'avvio disabbina il pannello o gli fa dimenticare i certificati. Lì la migrazione all'avvio è obbligatoria.

Il seme con le misure e il refactoring completo, quando si farà:
[il codice in inglese](docs/plans/semi/2026-11-13-codice-in-inglese.md).

## Session start

**First, run `./scripts/session_start.sh`.** It compares this machine with
origin, offers the right remedy for each common case (diverged `main`, tags left
on the pre-rewrite history, missing `node_modules`), and ends by printing where
the last session stopped. It never pushes, never deletes a branch, and never
resets over local commits that carry content origin doesn't have.

Then read, in order:

1. `docs/CONTEXT.md` — context, working mode, frozen architectural decisions, phase plan, task roadmap (T-xx).
2. `STATUS.md` — where the last session stopped, what's working, what to pick up.
3. `docs/OPEN_QUESTIONS.md` — deferred decisions, off-limits in a vibecode session. Since 2026-09-18 it is a frozen index: each remaining card points to the plan file that holds its text.

Then state, in three short lines: what the last session ended with, what you plan to do now, any blockers. **Wait for the go-ahead before writing code.**

Read these only when the trigger applies:

| Trigger | File |
|---|---|
| Touching `scripts/yocto/` or `deploy/yocto/` | `docs/YOCTO_CROSSCOMPILE.md` |
| Deploying to or testing on a device | `docs/TEST_SETUPS.md` |
| A permission prompt looks wrong | `docs/CLAUDE_CODE_SETUP.md` |
| Maintainer asks "come faccio a…?" | `docs/HOWTO.md` — answer from it, and add a new numbered chapter if the answer isn't there yet |
| Running the local stack | `scripts/README.md` |

## Working mode

- **Proof of concept, not a product.** Ship the smallest thing that works — see `docs/CONTEXT.md` §1.
- **Solo maintainer, sparse sessions of 3-4h.** Lost context between sessions is risk #1, permission friction is #2. Plan work that fits one session and stop at clean points.
- **Local stack:**
  - `./scripts/start_runtime.sh` — device runtime: viewer 7443 + IDE/admin 7444 + HTTP companion 8080, auto-opens project `default`.
  - `./scripts/start_editor.sh` — IDE **as a customer would run it**: 8460 + HTTP companion 8090, no viewer, projects in `~/sws_projects` (or `SWS_PROJECTS_ROOT`). Deploy via Configurazione → Istanza → Device → Connessione → "Connetti" with the remote runtime URL.
  - `./scripts/start_editor_develop.sh` — the same IDE with projects inside the checkout (`.run-editor/projects`). Use this one while developing; the other is the production run.
  - First access: open `http://localhost:8080` (runtime) or `:8090` (editor) to accept the self-signed cert without leaving the app.

## Ultracode: dirlo prima di ogni task (regola del maintainer, 2026-11-25)

**Prima di iniziare davvero un task, la sessione dice se conviene accendere ultracode, e se conviene spegnerlo.**
Parole del maintainer: «Avvisami sempre, prima di iniziare a lavorare veramente su un task, se mi conviene o meno
attivare ultracode e, al tempo stesso, suggeriscimi sempre se conviene disattivarlo».

- **Accenderlo conviene** per il lavoro largo e parallelo: una revisione a più agenti con verifica avversaria prima di
  una dev o di una rc (come per la rc.30), un refactoring su molte schede o molti file indipendenti, una ricerca su
  tutto il repo.
- **Spegnerlo conviene** per il lavoro sequenziale: una correzione su pochi file, un collaudo con `/test-changes`, i
  documenti, la chiusura di un ramo. Lì gli agenti in più costano senza dare niente.
- Una riga sola, prima del lavoro: «Ultracode: acceso / spento — conviene / non conviene, perché…». La decisione è del
  maintainer.

## Definition of done

`cargo check` green **and** `pnpm build` green **and** `./scripts/check_static.sh` green **and** `cargo test` + `pnpm exec vitest run` green **and** the maintainer has confirmed the feature works. All five, before anything reaches `main`.

**The maintainer's confirmation goes through `/test-changes`** (`.claude/skills/test-changes/`, 2026-11-05). It picks the items to try from `STATUS.md` («Il collaudo, cosa guardare») and `docs/COLLAUDI_IN_SOSPESO.md`, checks that panel, gateway and IDE run the right version, proposes one test at a time, and records the outcome in those same two files. Use it whenever the maintainer wants to validate changes — including the common case where the maintainer asked for merge and release first, and the panel is already updated: then the collaudo closes the definition of done after the fact, and its anomalies become the next patch.

**The test suites joined the list on 2026-10-21**, the day they cost a release. The port move to 7443/7444 left two `dispositiviRegistrati` tests red — they still expected 8444 — and nobody saw it, because the three checks above were all green and nothing in this list said to run the tests. Those two reds shipped in 2.16.0, 2.16.1 and 2.16.2. `vitest` takes 26 seconds and `cargo test` about 10: the cost of not running them is a release that nobody can tell is broken.

`check_static.sh` joined the list on 2026-09-14. Two guards had gone red inside 48 hours, both from *good* work that never re-ran them: Q40 made 24 symbols builtin and deleted the SVGs a template still pointed at (`check_templates`), and the live web/LVGL parity fixes changed the `radio` example the generated AI schema is harvested from (`check_synoptic_schema`). Neither was caught at merge time. A guard nobody looks at stops being a signal — so it runs before the squash merge, not after someone notices.

## Si tagga quando si costruisce (2026-10-21)

Un tag di versione senza immagine **perde le sue note di rilascio, per sempre**. Le voci di
`NOVITA.yaml` non si leggono dal file: viaggiano come etichette dentro l'immagine, e il pannello le
raccoglie dalle immagini delle versioni che sta per attraversare (`versioni_dopo` in
`sws-web/src/aggiornamento.rs`, che legge i tag del **registry**). Una versione taggata in git e mai
costruita non è dentro nessuna immagine: le sue voci non le vedrà nessuno.

Successo il 21-10-2026 con 2.16.0 e 2.16.1, taggate e mai costruite. L'avviso sul cambio di porte
8443→7443 — il più importante della giornata — stava nel blocco 2.16.1, ed è rimasto irraggiungibile
finché non è stato riportato in avanti a mano.

Quindi: **il tag si crea quando si costruisce l'immagine, non quando si decide il numero.** E se una
versione resta senza immagine, le sue voci di `NOVITA.yaml` vanno riportate nel blocco successivo
prima del rilascio. Vale anche al contrario: una voce aggiunta a un blocco **dopo** che quella
immagine è stata costruita non è nella sua etichetta, quindi non è vera — va spostata avanti.

## Git workflow per task

Every roadmap task (T-01…T-20 and beyond):

1. **Branch** from `main`: `git checkout main && git checkout -b feat/T-01-pid-symbols`
2. **Develop** — all intermediate commits stay on the branch.
3. **Verify** — meet the definition of done above.
4. **Squash merge**, only after the maintainer confirms it works:
   ```
   git checkout main
   git merge --squash feat/T-01-pid-symbols
   git commit -s -m "feat(T-01): ..."
   ```
5. **Delete the branch** right after the squash merge — see «Un ramo alla volta» below.
   ```
   [ "$(git rev-parse main^{tree})" = "$(git rev-parse <branch>^{tree})" ] || echo FERMATI
   git branch -D <branch>
   ```
   The tree check **is** the safety: if the two hashes differ, something was lost — stop and say so, don't delete. And it has to be `-D`, not `-d`: with a squash merge the branch's commits are not ancestors of `main`, so `-d` refuses every branch this repo ever merges correctly. Same reason `git branch --merged` is useless here.
6. **Push only when told to**, and name the branch you're about to push before doing it.

All commits use `-s` (`Signed-off-by:` trailer).

## Un ramo alla volta (regola del maintainer, 2026-09-14)

**Mai aprire un secondo ramo mentre uno è ancora aperto.** Quando salta fuori qualcosa di nuovo a
ramo aperto, le opzioni sono **sempre tre**, e non ce n'è una quarta:

1. **Chiudere il ramo attuale**: finirlo, soddisfare la *definition of done*, squash merge,
   **eliminarlo**, e solo allora aprire quello nuovo.
2. **Annidare**: partire dal **ramo attuale** e non da `main`, così il lavoro nuovo è figlio di
   quello aperto e rientra passando da lì. È la scelta giusta quando il lavoro nuovo dipende da
   quello in corso o tocca gli stessi file.
3. **Rimandare**: annotare l'attività (in `STATUS.md` o in un piano) e riprenderla quando il ramo
   attuale è chiuso, mergiato ed eliminato.

**Perché, con la giornata che ha prodotto la regola.** Il 2026-09-14 c'erano tre rami aperti
insieme. `fix/ruolo-minimo-avviso-noauth` era finito alle 12:18 e è rimasto lì, non mergiato,
mentre altri due ci passavano davanti su `main`. Uno di quei due — l'IDE che smette di
autenticarsi — ha **invalidato in silenzio la condizione centrale del primo**: `authToken ===
"no-auth"` voleva dire «questo progetto non ha utenti» e ha iniziato a voler dire «questa è
un'istanza IDE». Mergiato com'era, l'avviso avrebbe contraddetto il proprio testo su ogni progetto
che gli utenti ce li ha.

**In git non c'era nessun conflitto.** Il conflitto era nel significato, e quel tipo git non lo
vede: nessun file toccato in comune, merge pulito, difetto vivo. Un ramo lasciato in parallelo
invecchia contro un `main` che intanto si muove — e l'invecchiamento non lascia tracce che un
`git merge` possa segnalare.

**Conseguenza sulla vecchia regola**: fino a oggi il punto 5 diceva «non cancellare il ramo, la
pulizia la decide il maintainer», e serviva quando i rami restavano in giro per settimane. Con un
ramo alla volta non c'è più niente da decidere dopo: il ramo si elimina appena mergiato, perché è
la cancellazione stessa a rendere impossibile il parallelo. Fa eccezione
`backup/main-pre-riscrittura-2026-09-09`, che non è un ramo di lavoro ma la storia pre-riscrittura
e **non si tocca**.

Fanno eccezione anche i **rami di release** `release/X.Y` (dal 22-11-2026): non sono rami di lavoro
ma la release in stabilizzazione, e possono stare accanto a `main` finché la release non è uscita e
riportata. Il lavoro si fa comunque un ramo alla volta: una correzione è un `fix/…` da `release/X.Y`,
squashato lì e poi riportato in `main` con `git cherry-pick`; una funzione nuova è un ramo da `main`.
Il ramo di release si elimina dopo la release e il riporto.

Fanno eccezione, dal 13-12-2026, **due sessioni su due macchine**, come dice il piano
[lavoro in due sessioni](docs/plans/2026-12-13-lavoro-in-due-sessioni.md). Parole del maintainer: «affida a lei la
parte di codice restante per la prossima build mentre qua facciamo i test e organizziamo i plan». Ogni sessione tiene
un ramo alla volta, nella sua area di file. Prima di ogni squash, la sessione fa il rebase del ramo su `main` e poi la
definition of done. Solo la sessione A (`ufficio`) costruisce le dev. L'eccezione esce quando il piano si chiude.

## Dev, rc e release (regola del maintainer, 2026-11-22)

Le **rc** servono solo a finalizzare una release: correzioni e prestazioni, col profilo Rust pieno, e
sono quelle che si collaudano. Il lavoro nuovo esce come **dev** (`X.Y.Z-dev.N`) da `main`. Parole del
maintainer: «le rc dovrebbero essere finalizzate alla release, quindi solo bugfix, noi ora le usiamo
come dev». Il come sta in `docs/HOWTO.md` §19 e nel piano
[`docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md`](docs/plans/2026-11-22-dev-rc-release-e-portale-di-sviluppo.md).

**La 2.26 non è mai uscita** (decisione del maintainer, 24-11-2026: «la 26 rc30 sia l'ultima e ora lavoriamo solo
alla 27, non esisterà una versione ufficiale 2.26.0»). Si è fermata alla `2.26.0-rc.30`; il ramo `release/2.26` è
stato eliminato dopo aver verificato che tutte le sue correzioni erano in `main`; la sua sezione del `CHANGELOG.md` e
il suo blocco di `NOVITA.yaml` sono passati alla 2.27.0. Oggi non c'è nessun ramo di release: si lavora solo in
`main`, come dev, fino alla prossima stabilizzazione.

**Prima di una release stabile, la skill `/cra-vulnerabilita` è obbligatoria** (regola del maintainer, 06-12-2026).
Si lancia sull'ultima rc, prima di scrivere la versione vera: le falle note che ci toccano si correggono prima del
rilascio ufficiale, non dopo. Una falla che ci tocca e non si corregge in tempo vuole una decisione scritta del
maintainer nel report. Parole del maintainer: «usare questa skill di tanto in tanto e obbligatorio prima di una
release stabile così da correggere falle note prima del rilascio ufficiale». **Di tanto in tanto** vuol dire: a ogni
rc, e quando una sessione chiude una serie di dev, sull'ultimo tag costruito. I database crescono: un tag già
controllato può avere falle nuove.

## Un'anomalia che rovina l'uso passa davanti (regola del maintainer, 2026-11-09)

**Quando salta fuori un'anomalia che pesa davvero sull'esperienza di chi usa il prodotto, non si
annota per dopo e non si scrive un seme: si chiude quello che è in corso e si parte subito con
piano e correzione.** Se aiuta, il ramo della correzione si annida su quello aperto (regola «un
ramo alla volta», opzione 2) invece di aspettare che il primo sia collaudato. Parole del
maintainer: «quando incappiamo in anomalie così impattanti per l'esperienza utente organizzati per
concludere le attività in corso poi iniziare subito plan e correzione, eventualmente annidando i
rami se aiuta».

Il caso che l'ha prodotta: il 09-11-2026 sul WP630 il login per l'aggiornamento restava su
«Logging in…» per minuti. Non era il login: la pagina iniziale di Montagna, dopo 10-20 minuti,
teneva il browser del pannello al 96 % di un core, e ogni richiesta (login compreso) partiva con
minuti di ritardo, con i valori a schermo vecchi di mezzo minuto senza nessun avviso. La proposta
di trattare la parte grossa come seme è stata respinta: «più che fare il seme fai già il plan e
correggi, è una cosa importante».

Il metro è chi sta davanti allo schermo: un pannello che smette di rispondere, un dato vecchio
mostrato come buono, un comando che non parte. Un difetto estetico o un caso raro restano dove
stavano (un seme in `docs/plans/semi/`); la regola «piano, non seme» vale per questi.

## Plans

**Plans go in `docs/plans/<date>-<slug>.md`, committed — never left in `~/.claude/plans/`.** That directory is per-machine and doesn't travel with git, and the maintainer works from two machines (office server, home PC): on 2026-07-30 an analysis written at home never made it to the office while the code did. Instruction of 2026-09-11: «i plan, non tenerli in ~/.claude/plans/ perché altrimenti li perdo tra casa e lavoro». Write the plan there as soon as it's approved — earlier if it's long — and commit it with the work. When a plan is finished or overtaken, move it to `docs/archive/` and add a row to that folder's README — `docs/plans/` should list only what's still in play. Keep the finished plan: it is the record of why things are the way they are.

**Piani e semi stanno in due cartelle (regola del maintainer, 2026-11-10).** `docs/plans/` tiene i
**piani**: lavoro definito, pronto o in corso, indice in `docs/plans/README.md`. `docs/plans/semi/`
tiene i **semi**: le domande ancora da decidere, «poco più di un'idea», indice in
`docs/plans/semi/README.md`. Richiesta del maintainer: «dividere i piani già pronti o in via di
definizione dai semi, spostando questi ultimi in una cartella dedicata, così da avere anche io il colpo
d'occhio su cosa sia poco più di una idea e cosa è attività in corso». Quando un seme diventa un
piano, il file passa da `semi/` a `docs/plans/` (con `git mv`, i rimandi riscritti) e cambia tabella.

**Un piano quasi finito si chiude, in uno dei due modi (regola del 2026-10-22, aggiornata il
2026-11-10).** Quando di un piano restano **uno o due punti brevi**, ci sono due strade e nessuna
terza: **concluderli subito** e archiviare, oppure **spostarli in un seme di `docs/plans/semi/`** —
uno esistente se il tema c'è già, altrimenti uno nuovo — e archiviare lo stesso. Quello che non si fa
è lasciare il piano vivo per quei due punti.

Parole del maintainer: «se uno dei file in plan è quasi completo ma rimangono 1-2 punti brevi
possiamo o concluderli subito e archiviarlo o spostarli […] e archiviare il piano». E per i piani
grossi vale lo stesso dal lato opposto: «se sono plan enormi e c'è qualche dettaglio che va visto in
futuro, lo sposti […] e chiudi+archivi il plan». **Quando i piani vivi arrivano a zero, si analizzano
i semi.**

Fino al 10-11-2026 quei residui andavano in `docs/plans/Appunti.txt`, l'elenco delle sue piccole idee.
**Il file non esiste più e non si ricrea**, se non lo chiede il maintainer: «era una mia idea per
tenere cose piccole da finire ma è cresciuto a dismisura e non è più utilizzabile» (451 righe). I suoi
punti sono diventati nove file (sei semi e tre piani) e quattro aggiunte a file esistenti, elencati in
`docs/plans/semi/README.md`. I documenti archiviati che dicono «è in Appunti.txt» rimandano a quel
file: il punto sta oggi in uno di quei nove.

Il motivo è dichiarato: «ho l'esigenza estrema di fare ordine e archiviare un po' di plan». Un
piano tenuto vivo per due dettagli nasconde quello che è davvero in gioco, e l'elenco smette di
servire a decidere cosa fare.

**Il limite, che resta**: non vale quando il residuo è **lavoro vero** — un ramo da aprire,
quattordici capitoli da scrivere, una fase di protocollo. Quello resta vivo, e spostarlo in un seme
sarebbe perderlo. La domanda da farsi è «questo è un punto breve o è lavoro?», non «quanto è lungo
il file». Un punto in un seme deve bastare a sé stesso fra mesi: il contesto si scrive, non si
presuppone.

**An open question is a plan file too (rule of 2026-09-18).** When something architectural comes up that the maintainer has to decide — the kind of thing that used to become a card in `docs/OPEN_QUESTIONS.md` — write a **short** seed file in `docs/plans/semi/<date>-<slug>.md` instead: the idea, what was measured in the code at the time, the options if they're already visible, and **this sentence, stated plainly: when this work starts, the first step is a dedicated, in-depth plan session to work out every detail.** Do not attempt the detailed design when the question is born: too much changes between the question and the work, and a design written months early is a design that lies. The maintainer's words: «genera un file sintetico di plan con l'idea e l'indicazione precisa che quando iniziamo quel lavoro dovrà essere avviata una sessione plan approfondita per sviscerarne tutti i dettagli». Add a row to `docs/plans/semi/README.md` with «**seme — decisione**» as its state. `docs/OPEN_QUESTIONS.md` is frozen: it keeps the numbers already assigned and a one-line reference per card, and `check_documenti.sh` keeps verifying those; new questions don't get a Q-number.

## Session end — and whenever context is running low

Do this *before* you run out of room, not after:

1. `cargo check` / `pnpm build` / `./scripts/check_static.sh` green.
2. Update `STATUS.md` — what was done, what's next, anything left half-finished.
3. Update `CHANGELOG.md` under `[Unreleased]`, **and `NOVITA.yaml`** for anything a panel user would notice: one short line in Italian **and** English (it is what panels show before updating — `check_novita.sh` checks both languages and the length). **While the declared version is an `-rc` or a `-dev`, or the block belongs to a release still being stabilised (no tag yet), add every entry: no 15-entry limit, no merging, no "the block is full" warnings** (maintainer's rule, 2026-11-20). The limit comes back when the version loses its `-rc` — `check_novita.sh` turns red there, and the entries are summarized **together with the maintainer** before the final release.
4. Commit with `-s` and a clear message.
5. Anything architectural that surfaced → a **short plan file** in `docs/plans/` (see «Plans»), not a decision. Not `docs/OPEN_QUESTIONS.md` any more.