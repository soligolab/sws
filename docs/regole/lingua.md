# Lingua e file di lavoro

> Testo spostato da `CLAUDE.md`, che ne tiene il riassunto e vale come quello.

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
[il codice in inglese](../plans/semi/2026-11-13-codice-in-inglese.md).
