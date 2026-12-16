# Come si lavora

> Testo spostato da `CLAUDE.md`, che ne tiene il riassunto e vale come quello.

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
