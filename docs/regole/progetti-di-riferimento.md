# Progetti di riferimento

> Testo spostato da `CLAUDE.md`, che ne tiene il riassunto e vale come quello.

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
[archivio](../archive/2026-10-16-casadomotica-progetto-di-riferimento.md). Le due domande che lasciava aperte —
versionarla, e separarla dall'impianto di casa — sono nel seme
[CasaDomotica versionata e separata](../archive/2026-10-21-casadomotica-versionata-e-separata.md), lasciato il
05-11-2026: per ora non si fanno.

## Il validatore di SWS: `examples/templates/sws-validator` (decisione del maintainer, 2026-12-02)

**`sws-validator` è il progetto di prova vivo di SWS**, non un esempio per i clienti. Ha una pagina per ogni funzione, e
cresce con il prodotto. Parole del maintainer: «quando serve genero un progetto a partire da questo template e mi
troverò tutte le funzioni di SWS man mano che evolve». È quello che CasaDomotica doveva essere all'inizio.

1. **Una funzione visibile nuova porta la sua prova nel validatore**: una sottopagina (o oggetti in una esistente) e
   una sezione nel suo `README.md`, con «where — objects, action, Correct if». Una funzione cambiata aggiorna le due.
   Dal 18-12-2026 `check_templates.sh` controlla che ogni sottopagina abbia una sezione `## …` col suo id.
2. **Le pagine stanno in un albero**: un gruppo per tema alla radice di `page_tree`, le prove come sottopagine. Il piede
   della cornice sceglie il gruppo, la testata la pagina del gruppo.
3. **La lingua è l'inglese**, con l'italiano come seconda lingua. Lo spagnolo non c'è. L'italiano resta per parlare con
   il maintainer.
4. **`project.yaml` è la sorgente**: si modifica a mano, come ogni progetto.
5. **Le regole dei template** valgono come dice `examples/templates/README.md` («Il validatore»): R3 e R7 no, R2 con due
   lingue, le altre sì.
6. Un collaudo che il validatore copre rimanda a lui da `docs/COLLAUDI_IN_SOSPESO.md`.
