# Rami

> Testo spostato da `CLAUDE.md`, che ne tiene il riassunto e vale come quello.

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
[lavoro in due sessioni](../plans/2026-12-13-lavoro-in-due-sessioni.md). Parole del maintainer: «affida a lei la
parte di codice restante per la prossima build mentre qua facciamo i test e organizziamo i plan». Ogni sessione tiene
un ramo alla volta, nella sua area di file. Prima di ogni squash, la sessione fa il rebase del ramo su `main` e poi la
definition of done. Solo la sessione A (`ufficio`) costruisce le dev. L'eccezione esce quando il piano si chiude.
