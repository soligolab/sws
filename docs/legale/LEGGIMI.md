# Condizioni d'uso e informativa privacy — note per chi rivede

Due bozze, scritte il 29-10-2026 come base di partenza per l'apertura di **sws.soligo.net** a utenti esterni (ramo C
del piano [`aprire-sws-soligo-net`](../archive/2026-10-26-aprire-sws-soligo-net.md), punto 6). Il 10-11-2026 sono state
confrontate riga per riga con il codice e corrette. Il 18-12-2026 sono state confrontate di nuovo con il codice e con
il sito pubblico, dopo il controllo legale del sito del 17-12-2026 (file di lavoro del maintainer, fuori da git).
**Non sono state riviste da un legale**: vanno fatte vedere a una persona competente prima di pubblicarle.

- [`condizioni-d-uso.md`](condizioni-d-uso.md)
- [`informativa-privacy.md`](informativa-privacy.md)

**I due file sono il testo che vede l'utente.** Il server li serve così come sono, in testo semplice, da `/condizioni`
e `/privacy` (`sws-web/src/registrazione.rs`, `include_str!`). Per questo non contengono più note per chi rivede:
tutte le note stanno qui.

La prima versione delle condizioni («prova gratuita» con preavviso di 30 giorni per ogni modifica) è nella storia di
Git. Fa fede l'italiano; l'inglese si prepara dopo la revisione.

## Il servizio, in breve

SWS è un software HMI/SCADA. Sul cloud c'è l'ambiente di progettazione: l'utente disegna pagine, configura variabili,
allarmi e notifiche, e può collegare i propri pannelli (runtime SWS installato sul dispositivo) con un tunnel cifrato
che parte dal pannello. Ogni utente che si registra riceve uno spazio di lavoro personale con **3 progetti, 1 pannello
e 1 GB di spazio** (la quota di spazio è vera dal 18-12-2026, fase S3). Il server è un VPS OVH; la posta del servizio
parte da Infomaniak (Svizzera), e da lì parte anche la posta dei progetti che non hanno un server di posta proprio.

Nessuno strumento di statistica, nessuna risorsa di altri siti: dal 18-12-2026 anche il manuale ha font e Mermaid
locali (fase S1, guardia `scripts/manuale/controlla_sito.py`). Un solo cookie tecnico (`sws_schermo`, solo per lo
schermo di un pannello aperto dal cloud). Nel browser:

- pagina iniziale: `sws.presentazione.lingua` dopo un clic su IT/EN; legge `sws.auth` solo per il testo del pulsante;
- manuale: non scrive niente; il tema legge solo le scelte salvate (`__palette`, che oggi non scrive);
- dopo l'accesso, in `localStorage`: il gettone di sessione con e-mail, ruolo e scadenza; le preferenze (anche sul
  server con l'account); l'indirizzo e il nome utente dei pannelli collegati (mai password);
- in `sessionStorage`: gli identificativi della scheda (blocco del progetto, chat IA, conversazione IA del simbolo), il
  codice di abbinamento del QR finché si usa, l'avviso di accesso da mostrare una volta;
- schermo remoto: il cookie e, se l'utente accede al pannello, `sws.auth@<pannello>` in `localStorage`.

Sul cloud non c'è una cache del service worker: il gateway risponde a `/sw.js` con uno script che si cancella da solo
(`sws-web/src/router.rs`). Per questo l'informativa non parla più di «una copia della pagina dell'app».

## Le scelte del maintainer

**29-10-2026**

1. **Solo imprese e professionisti** (B2B): il Codice del Consumo non si applica, e per questo c'è la dichiarazione al
   punto 3 delle condizioni.
2. **Strumento in fase di sviluppo, offerto gratis a scopo di sviluppo e test**, a chi vuole contribuire a trovarne i
   difetti; nessuna responsabilità sul suo uso e sul suo funzionamento finché la fase di sviluppo non si chiude, nei
   limiti di legge.
3. **Assistente IA solo con la chiave dell'utente**: la piattaforma non manda progetti a un fornitore di IA a proprio
   nome. Anthropic e Moonshot/Kimi compaiono quindi solo fra i servizi che l'utente attiva. Dal 16-11-2026 lo
   stesso vale per Mistral (Francia) e, per le immagini, OpenAI e Black Forest Labs (Germania): l'elenco nei due
   testi è stato allineato al codice, e i due fornitori europei non portano trasferimenti fuori dall'UE.
   Dal 17-11-2026 l'assistente può usare anche un **modello su un server scelto dall'utente** (Ollama, vLLM…): per
   l'utente che lo tiene in casa i testi non escono verso terzi; nel cloud l'indirizzo deve essere pubblico, e il
   rapporto è comunque fra l'utente e chi gestisce quel server. I due testi dicono «un modello su un server scelto
   dall'utente», senza nomi.
4. **Account inattivi**: avviso dopo 12 mesi senza accessi, cancellazione 30 giorni dopo.
5. **Legge italiana.**
6. **Italiano e inglese**, due pagine pubbliche (`/condizioni`, `/privacy`) raggiungibili senza login; fa fede
   l'italiano. L'inglese si traduce dopo la revisione, per non rivedere due testi.

**10-11-2026**

7. **Il titolare è una persona fisica**: **Mauro Soligo**, che pubblica SWS con il nome «Soligonet». Per ora SWS è il
   progetto di un privato in cerca di sponsor, non di una società. Quindi niente ragione sociale né partita IVA; il recapito postale è nei due testi (compilato il 07-12-2026). Il GDPR si applica lo stesso: chi offre un servizio al pubblico è titolare
   del trattamento anche se è un privato.
8. **Due contatti** (dal 17-12-2026, decisione del maintainer: «per tutti i contatti generici usa info@»):
   `info@soligo.net` per i contatti generali, `privacy@soligo.net` solo per la privacy. Fino al 17-12-2026 c'era un
   contatto solo, `privacy@soligo.net`. Per le vulnerabilità vale
   `security@soligo.net`, che il codice pubblica già in `/.well-known/security.txt` e in `SECURITY.md`.
9. **Foro del domicilio del titolare**; nelle condizioni si parla di «nomi» SWS e Soligonet, non di «marchi».
10. **Copie di sicurezza**: una copia automatica al giorno dei dati degli account e dei progetti, sul server stesso
    (dal 10-11-2026) e, cifrata, in una seconda sede in Italia presso il titolare (dal 09-12-2026, informativa del
    9 dicembre). Ogni copia 30 giorni, contati dall'ultima copia riuscita.
11. **Kimi resta**, con l'avviso del trasferimento in Cina; **Telegram** aggiunto fra i trasferimenti.
12. **Registri tecnici**: «al massimo 12 mesi».
13. **Modifiche delle condizioni** (punto 13): valgono dalla data indicata in testa; chi non le accetta può chiudere
    l'account. Non serve una nuova accettazione al primo accesso, che il codice non fa.
14. **La licenza del software va cambiata** (oggi AGPL-3.0): decisione a parte, presa il 10-11-2026 (punto 15).

**10-11-2026, la licenza**

15. **Doppia licenza dalla 2.26.0**: AGPL-3.0-only **oppure** licenza commerciale su contratto (modello MySQL/Qt).
    SWS resta open source secondo l'OSI; chi non vuole gli obblighi dell'AGPL firma la commerciale. Le versioni fino
    alla 2.25.2 restano AGPL-3.0. Titolare unico Mauro Soligo («Soligonet»); contributi esterni con DCO **e** CLA.
    Il ragionamento è nel seme archiviato
    [`2026-10-29-licenza-del-software.md`](../archive/2026-10-29-licenza-del-software.md). Il **punto 10** delle
    condizioni (non 11, come diceva il seme) ora ha il testo vero: le due licenze, dove sta il sorgente, e che il
    servizio lo offre il titolare, che non è licenziatario di sé stesso.
16. **Le richieste di licenza commerciale vanno a `info@soligo.net`** (dal 17-12-2026; prima `privacy@soligo.net`),
    come scritto in `LICENSING.md` e nella pagina iniziale. Anche le firme del `CLA.md` inviate per e-mail e le
    segnalazioni del `CODE_OF_CONDUCT.md` vanno lì.

**17-12-2026, il sito pubblico** (decisioni del maintainer dopo il controllo legale del sito; i punti senza una sua
parola sono scelte della sessione, annunciate a lui)

17. **Solo imprese e professionisti, anche nelle parole del sito.** Il profilo gratuito dice «Per provarlo nella tua
    attività di impresa o professionale» (non più «a casa, per la didattica»). La prima casella della registrazione
    aggiunge «dichiaro di agire per la mia attività di impresa o professionale e di essere maggiorenne». Il punto 3
    delle condizioni rimanda a quella casella.
18. **1 GB di spazio, una quota vera.** Vale per ogni area personale, anche per quelle nate prima (una volta sola).
    Con lo spazio pieno si rifiutano solo le scritture nuove; niente si cancella; lo storico del runtime conta ma non
    si ferma. Il gateway ha un interruttore (`--gateway-quota-spazio`, `SWS_GATEWAY_QUOTA_SPAZIO`): spento, lo
    spazio si misura e si mostra lo stesso. Condizioni §5: «3 progetti, 1 pannello e 1 GB di spazio».
19. **Chi offre il servizio, in ogni pagina.** Piè di pagina della pagina iniziale e del manuale: «Un progetto di Mauro
    Soligo (Soligonet) · Camposampiero (PD) · info@soligo.net · Privacy · Condizioni d'uso». L'indirizzo postale
    completo resta nelle condizioni §2. Gli stessi link «Privacy» e «Condizioni d'uso» stanno sotto il login, sotto la
    richiesta del PIN e nella registrazione.
20. **`/privacy` e `/condizioni` solo sul gateway di Soligonet**, ma sempre, anche a registrazione chiusa: opzione
    `--gateway-testi-legali` (`SWS_GATEWAY_TESTI_LEGALI`), accesa nel quadlet del VPS. Il gateway di un cliente non
    mostra le condizioni di Soligonet. Le rotte della registrazione restano legate a `--gateway-registrazione`. Con
    la registrazione accesa i due testi rispondono anche senza l'opzione (punto 26).
21. **Visitatori inglesi**: accanto ai link legali in inglese c'è «(in Italian; the Italian text prevails)».
22. **Avviso di sviluppo** sotto i profili della pagina iniziale: servizio in sviluppo e test, gratuito, senza garanzie,
    non per impianti in produzione, account attivo dopo l'approvazione, con il link alle condizioni.
23. **Chat**: «Assistente IA» / «AI assistant», e la frase «Le risposte vengono da un modello di IA e possono contenere
    errori». Chiudere l'account dice «scrivi a privacy@soligo.net».
24. **Richieste «Avvisami»: al massimo 12 mesi** (informativa §6). Scelta della sessione, da confermare (punto 18 dei
    «Punti da verificare con chi rivede»).

**18-12-2026, il nome del prodotto**

25. **Il nome lungo del prodotto è «SCADA Web Studio»**, per decisione del maintainer del 18-12-2026. Il nome corto
    resta «SWS». Il nome vecchio «Soligo Web SCADA» sparisce da `README.md`, `LICENSING.md`, `CLA.md`,
    `CONTRIBUTING.md`, dalla pagina iniziale, dal manuale, dalla specifica e da `--help` del runtime. In
    `LICENSING.md` e `CLA.md` cambia solo il nome del prodotto: il resto del testo legale non cambia. «Mauro Soligo»
    e «Soligonet» restano: sono il titolare e il nome con cui pubblica.

**18-12-2026, i testi legali e la pagina iniziale**

26. **`/privacy` e `/condizioni` rispondono con l'opzione dei testi legali OPPURE con la registrazione accesa**
    (`Regia::testi_legali()`), come fa il codice della fase S2. Il maintainer conferma questa scelta il 18-12-2026: un
    gateway che accetta registrazioni mostra sempre i testi che la registrazione fa accettare. Completa il punto 20.
27. **Pagina iniziale su un gateway senza testi legali: i link Privacy e Condizioni d'uso non ci sono**, né nel piè di
    pagina né nell'avviso sotto i profili (decisione del maintainer del 18-12-2026, fase D2). La pagina legge
    `testi_legali` da `/api/identita/stato`; solo un `false` esplicito nasconde i link. Così il gateway di un cliente
    non mostra link che rispondono 404. Collaudo: voce SI-2b.

## Cosa è cambiato il 18-12-2026

Testi del **18 dicembre 2026**, dopo il controllo legale del sito del 17-12-2026. Il numero delle clausole non cambia:
il testo della seconda casella (`accesso.approvoClausole`) resta valido.

Informativa:

- ambito: chi visita il sito (pagina iniziale, accesso, manuale), chi ci scrive, chi si registra;
- §2: blocchi nuovi «Dati di chi visita il sito» e «Dati di chi ci scrive» (info@, privacy@, «Avvisami», «Contattaci»).
  Dati dell'account aggiunti dopo il 10-11: chiavi IA cifrate (si vedono le ultime 4 cifre) con modello e fornitore
  preferiti (`sws-identita/src/lib.rs`, `ai_keys.rs`); verifica in due passaggi: segreto cifrato, impronte dei 10 codici
  di recupero, periodo dell'ultimo codice usato (`totp_last_step`, `two_factor.rs`); preferenze dell'IDE con l'account
  (`ide_prefs.rs`); pannelli abbinati: hardware (`seriale:`, `mac:` o `casuale:`), nome, abbinamento, ultimo
  collegamento (`sws-web/src/tunnel/abbinati.rs`); ultima apertura di ogni progetto (`project_registry.rs`);
- §3: riga nuova «Rispondere ai messaggi e avvisarti per «Avvisami»» (art. 6.1.b, misure precontrattuali); la riga
  della sicurezza comprende le visite; le richieste sui diritti vanno con l'obbligo legale;
- §4: Infomaniak spedisce anche la posta dei progetti senza un server proprio (`notifications.rs`, `smtp_effettivo`).
  «Non ci sono altri fornitori» diventa «che trattano i dati per nostro conto», e dice che le pagine del sito, manuale
  compreso, non caricano niente da altri siti: è vero dopo la fase S1. MyMemory e l'istanza pubblica di LibreTranslate
  escono dall'elenco «il rapporto è tuo»: paragrafo nuovo «Traduzione senza un tuo server», la chiamata parte dal nostro
  server; MyMemory non vuole un account, a libretranslate.com va la chiave dell'utente se l'ha messa (`traduttore.rs`,
  `risolvi_config`, `LIBRE_PUBBLICA`, `libretranslate`). Paragrafo nuovo sulle immagini con un indirizzo esterno (la CSP
  del gateway permette `img-src https:`);
- §6: righe nuove per il cestino dei progetti (30 giorni, `sws-web/src/trash.rs`), le registrazioni in attesa
  (`reject_sign_up` cancella subito), le e-mail che ci mandi e «Avvisami» (12 mesi), i registri delle visite;
- §7: chiavi IA e segreto 2FA cifrati, la chiave `chiave_segreti` fuori dalle copie (`deploy/vps/backup-dati.sh`),
  dei codici di recupero solo l'impronta;
- §9 riscritto: pagina iniziale, manuale, `localStorage` e `sessionStorage` dopo l'accesso, quanto restano, schermo
  remoto con `sws.auth@<pannello>`, perché non c'è un banner. Tolta la «copia della pagina dell'app».

Condizioni:

- §3: la dichiarazione B2B e di maggiore età si fa con la prima casella della registrazione;
- §5: «3 progetti, 1 pannello e 1 GB di spazio»; con lo spazio pieno si rifiutano i salvataggi nuovi, niente si
  cancella, lo storico non si ferma; i limiti possono cambiare;
- §7: un progetto nel cestino si cancella 30 giorni dopo;
- §9: la posta dei progetti senza un server proprio parte dal nostro (Infomaniak); MyMemory e libretranslate.com come
  nell'informativa §4; «il rapporto è fra l'utente e il fornitore» solo per i servizi che l'utente configura.

Codice: `VERSIONE_CONDIZIONI` = `2026-12-18`. Il test
`the_terms_version_is_the_date_at_the_top_of_the_text` (`sws-identita/src/registrazione.rs`) controlla che sia la
data in testa alle condizioni, e che l'informativa abbia una data in testa. Prima di questo test le condizioni sono
cambiate tre volte (07-12, 08-12, 17-12) con la stessa data in testa.

## Cosa è cambiato il 10-11-2026

Confronto con il codice, correzioni applicate:

- tolti i riquadri editoriali in testa ai due testi (finivano davanti all'utente);
- titolare persona fisica, contatto unico, foro del domicilio, «nomi» al posto di «marchi»;
- informativa §2: lo spazio di lavoro si chiama come l'e-mail (l'utente non dà un nome); le date salvate sono quelle
  vere (anche versione delle condizioni accettate, avviso di inattività, chiusura); il registro delle attività
  contiene anche registrazioni e accessi; i registri tecnici contengono l'IP e, nelle righe di accesso, l'e-mail;
- il rimando alle clausole art. 28 ora punta al **punto 7** delle condizioni (prima diceva 8);
- chiusura dell'account: disattivazione subito, cancellazione 30 giorni dopo, riattivabile entro i 30 giorni;
- registrazioni non confermate: cancellate dopo 30 giorni (riga nuova);
- conservazione: registro attività 12 mesi, registri tecnici al massimo 12 mesi, copie giornaliere per 30 giorni;
- servizi che l'utente attiva: aggiunti il suo server SMTP e la traduzione senza chiave (MyMemory, LibreTranslate
  pubblico); le risposte dei reperibili Twilio passano dal nostro server senza essere conservate;
- trasferimenti: aggiunto Telegram;
- cookie e browser: elenco completo di quello che resta nel browser;
- quota: solo i 3 progetti, perché la quota di spazio oggi non è impostata;
- condizioni: oggetto, durata, natura e interessati del trattamento per conto dell'utente (art. 28); preavviso di 15
  giorni sui sub-responsabili; azzerare un progetto vale come istruzione dell'utente; licenza ampia sulle
  segnalazioni; frase sul rischio di chi lo usa su impianti in esercizio.

## Punti da verificare con chi rivede

In tutti i punti il testo è la forma migliore che riusciamo a dare noi. **La verifica legale resta necessaria.**

0. **L'esclusione di responsabilità** (punto 8 delle condizioni). Esclusione totale, salvo dolo e colpa grave (art.
   1229 c.c.). Regge fra professionisti (punto 3), non verso i consumatori. Va bene così? Serve altro, sulla gratuità
   o sulla natura di «programma di test»?
1. **Ruolo per i dati dentro i progetti.** L'utente è titolare e Soligonet responsabile (art. 28), con le clausole al
   **punto 7** delle condizioni invece di un accordo separato. Basta, o serve un DPA a parte?
2. **Approvazione specifica (artt. 1341-1342 c.c.).** Il punto 14 elenca le clausole; alla registrazione c'è una
   seconda casella, distinta da quella di accettazione, e il server rifiuta la registrazione senza tutte e due. Ora la
   casella nomina le clausole una per una (testo sotto). È sufficiente online?
3. **Le segnalazioni** (punto 6): licenza gratuita, non esclusiva, irrevocabile. È formulato bene?
4. **Azzerare progetti e account senza preavviso** (punto 4): il testo dice che l'utente, come titolare, ci istruisce
   a farlo. È compatibile con gli obblighi del responsabile del punto 7?
5. **Servizi che l'utente attiva** (punto 9 delle condizioni, 4 e 5 dell'informativa): le risposte dei reperibili
   passano dal nostro server e sono descritte come dati trattati per conto dell'utente. È corretto?
6. **Moonshot/Kimi in Cina**: resta, con l'avviso. Basta l'avviso? Verificare anche dove Moonshot tratta davvero i
   dati (il codice parla con `api.moonshot.ai`).
7. **Titolare privato.** Un privato che offre gratis un servizio è «professionista» ai sensi del Codice del Consumo?
   La dichiarazione B2B del punto 3 resta utile? Serve un DPO? (Pensiamo di no, art. 37.)
8. **I font con un nome riservato** (SIL OFL-1.1, Reserved Font Name). DSEG riserva «DSEG»: dal 17-12-2026 il
   browser usa i file originali, uguali a quelli del pannello. IBM Plex viene dal pacchetto npm `@fontsource`, in
   sottoinsiemi latini. La sua LICENSE non riserva nomi, ma il repository originale di IBM riserva «Plex». Basta la
   LICENSE del pacchetto? Dal 18-12-2026 gli stessi woff2 vanno anche nel manuale pubblico (fase S1). Dettagli in
   `third-party/fonts.md`.
9. **Foto di prodotto e loghi di terzi.** SWS spedisce le foto dei prodotti Pixsys in `catalogo/dispositivi/pixsys/`
   (immagine e pacchetto Tiny TY) e i loghi in `sws-editor/public/branding/` (in ogni SPA, anche nel cloud). Nessun
   file dice da dove vengono. Il fascicolo degli avvisi ha solo una riga generica: «I nomi, i marchi e le immagini di
   prodotto citati sono dei rispettivi titolari». Per le foto e i loghi Pixsys serve un permesso scritto di Pixsys.
   Il logo Pixsys «ufficiale» si scarica anche senza login dal gateway pubblico (`/branding/pixsys/`, rotta pre-auth),
   anche se nessuna pagina pubblica lo collega. Basta la riga generica per gli altri loghi?
10. **Gli avvisi delle dipendenze** (`THIRD-PARTY-NOTICES.txt`, dal 17-12-2026). Il fascicolo dà per ogni componente
    la licenza, il link al sorgente e il testo. Per i 10 crate MPL-2.0 il link al sorgente vale come indicazione del
    sorgente (MPL §3.2), senza un'offerta scritta. È sufficiente? `LICENSING.md` non cambia. Frase proposta, da
    aggiungere solo dopo il parere: «I componenti di terze parti hanno le loro licenze: THIRD-PARTY-NOTICES.txt» /
    «Third-party components keep their own licences: THIRD-PARTY-NOTICES.txt».
11. **Immagini generate dall'IA** (AI Act, Reg. UE 2024/1689, art. 50.2). L'assistente genera sfondi con OpenAI o Black
    Forest Labs, con la chiave dell'utente. Il server ricodifica le immagini JPEG con il crate `image`
    (`sws-web/src/simboli_progetto.rs`), che non conserva i metadati: se un'immagine generata passa da lì (non
    verificato), una marcatura C2PA del fornitore si perde. Chi
    integra un modello di terzi con la chiave dell'utente è «fornitore» ai sensi dell'art. 50? Se sì, serve una
    marcatura leggibile da macchina (conservare il C2PA, o un campo «generata da IA»).
12. **Partita IVA.** Oggi niente è in vendita e il titolare è un privato (punto 7). Prima di firmare la prima licenza
    commerciale o di vendere un profilo, decidere la forma (partita IVA o società) e scrivere il numero nel piè di
    pagina e nelle condizioni §2 (DPR 633/1972, art. 35). Domanda per il commercialista.
13. **Chi ha accettato un testo più vecchio.** `VERSIONE_CONDIZIONI` si salva solo alla registrazione: chi ha
    accettato le condizioni del 7 dicembre (salvate come `2026-12-07` o `2026-12-09`) non riceve un avviso
    automatico, e il codice non chiede una nuova accettazione al primo accesso (punto 13 delle scelte). Il §13
    promette la comunicazione «via e-mail e nel servizio»: **il maintainer manda l'e-mail del §13** agli utenti
    registrati quando il testo del 18 dicembre va online. Basta l'e-mail, o per il §5 nuovo (1 GB) e il §9 nuovo serve
    una nuova accettazione al primo accesso?
14. **Dove stanno le caselle `info@` e `privacy@`.** Il repository non dice chi le ospita (probabilmente Infomaniak, non
    verificato). Se è un fornitore diverso da quelli del §4, o se le e-mail ricevute restano presso un fornitore che il
    §4 non nomina, l'elenco dei responsabili va completato. Da verificare dal pannello del dominio.
15. **MyMemory e libretranslate.com.** La richiesta parte dal nostro server: a MyMemory senza credenziali, a
    libretranslate.com con la chiave dell'utente se l'ha messa. Se un testo
    da tradurre contiene un dato personale (un nome in un'etichetta), quel fornitore è un sub-responsabile del §4? Dove
    tratta i testi? I due testi dicono solo «non mettere dati personali nei testi da tradurre».
16. **Immagini con un indirizzo esterno nei progetti.** La scarica il browser di chi guarda, e quel sito riceve il suo
    IP. L'informativa dice che lo decide l'utente. Il titolare è l'utente (B2B, condizioni §7)? Basta così?
17. **Il nome del prodotto.** Chiuso il 18-12-2026: il maintainer ha scelto «SCADA Web Studio» (punto 25 delle
    scelte). Prima nel repository convivevano «Soligo Web SCADA» e «SCADA Web Studio». I due testi legali dicono solo
    «SWS» e non cambiano. In `LICENSING.md` e `CLA.md` cambia solo il nome del prodotto. Chi rivede la bozza del CLA
    la legge con il nome nuovo.
18. **Quanto si tengono le richieste «Avvisami».** I testi dicono «al massimo 12 mesi». È la scelta della sessione del
    18-12-2026: va confermata, e serve un modo pratico per cancellarle dalla casella dopo 12 mesi.
19. **La chiave `chiave_segreti` nelle copie vecchie.** L'informativa §7 dice che la chiave che apre le chiavi IA e il
    segreto della verifica in due passaggi non entra nelle copie di sicurezza. È vero per le copie dall'08-12-2026.
    `deploy/vps/STATO.md` dice che le cartelle dal 21-11 all'08-12 la contengono ancora, e che la cancellazione
    aspetta la conferma del maintainer. Lo stesso vale per la copia esterna, che legge quelle cartelle. Prima di
    pubblicare il testo del 18 dicembre, il maintainer cancella `chiave_segreti` da quelle cartelle (sul VPS e nella
    copia esterna), oppure aspetta che scadano: le copie durano 30 giorni, quindi l'ultima sparisce verso il 07-01-2027.

## Il testo della seconda casella (copiato in `it.json` ed `en.json` il 10-11-2026)

Chiave `accesso.approvoClausole` (la seconda casella; poi l'equivalente in `en.json`):

> Approvo in modo specifico, ai sensi degli artt. 1341 e 1342 c.c., le clausole 1 e 4 (servizio in sviluppo, senza
> garanzie, interrompibile e azzerabile), 6 (uso delle segnalazioni), 7 (nessuna garanzia di conservazione dei
> progetti), 8 (esclusione di responsabilità e manleva), 9 (servizi di terzi), 11 (fine della fase di sviluppo), 12
> (sospensione, chiusura e cancellazione), 13 (modifiche e foro esclusivo) delle condizioni d'uso.

## Da fare prima di pubblicare

| Cosa | Dove | Stato |
|---|---|---|
| Recapito postale del titolare | condizioni §2, informativa §1 | **compilato il 07-12-2026** |
| Casella `privacy@soligo.net` | condizioni §2, informativa | **attiva**, verificata il 09-12-2026 |
| Casella `info@soligo.net` | condizioni §2, `LICENSING.md`, `CLA.md`, `CODE_OF_CONDUCT.md`, pagina iniziale | **attiva**, confermata dal maintainer il 17-12-2026 |
| Casella `security@soligo.net` | condizioni §5 | **attiva**, verificata il 09-12-2026 |
| Datacenter OVH «Francia (UE)» | informativa §4 | **confermato il 07-12-2026**: Strasburgo (SBG), dalla console OVH |
| Limite del journal a 12 mesi | informativa §6 | **applicato l'08-12-2026** (`deploy/vps/sistema/90-sws-journal.conf`, `deploy/vps/STATO.md`) |
| Copie giornaliere per 30 giorni | informativa §6 | **attive dal 10-11-2026** (`deploy/vps/backup-dati.sh`, timer alle 03:15 UTC, `deploy/vps/STATO.md`); **seconda copia cifrata a casa dal 09-12-2026** ([piano](../archive/2026-11-10-backup-su-un-secondo-server.md)), nell'informativa dal 9 dicembre. Le copie manuali `backup-prima-di-*` sul VPS non scadono: oggi tengono solo account del maintainer, e il 09-12-2026 il maintainer ha deciso di ignorarle. Da rivedere quando ci saranno utenti veri |
| Data in testa ai due testi | tutti e due | **18 dicembre 2026** tutti e due (controllo legale del sito). Prima: condizioni 7 dicembre, informativa 9 dicembre |
| `VERSIONE_CONDIZIONI` | `sws-identita/src/registrazione.rs` | **`2026-12-18`**, la data in testa alle condizioni; un test controlla che le due restino uguali. Si salva solo alla registrazione: chi ha accettato prima non riceve un avviso automatico |
| E-mail del §13 a chi ha accettato prima | gli utenti registrati | **da mandare** dal maintainer quando il testo del 18 dicembre va online (punto 13 dei punti da verificare) |
| `chiave_segreti` fuori dalle copie | informativa §7 | **da chiudere**: le cartelle dal 21-11 all'08-12 la contengono ancora (punto 19 dei punti da verificare) |
| Testo della seconda casella | `it.json`, `en.json` | **fatto il 10-11-2026** |
| Licenza | condizioni §10 | **scritto il 10-11-2026** (doppia licenza, punto 15). Da far vedere a chi rivede insieme a `CLA.md`, che è una bozza |
| Revisione legale | tutti e due | da fare |
| Traduzione inglese | tutti e due | **dopo** la revisione |
| Accendere `--gateway-registrazione` | quadlet del gateway | **acceso il 07-12-2026** per utenti di prova, su richiesta del maintainer, con alcune voci di questa tabella ancora aperte |
| `--gateway-testi-legali` | quadlet del gateway | **scritto il 17-12-2026** (decisione del maintainer): `/condizioni` e `/privacy` restano anche a registrazione chiusa, solo sul gateway del servizio. Sul gateway di un cliente non si accende. Da accendere sul VPS con l'aggiornamento |
| `SWS_GATEWAY_APPROVAL_EMAIL` | quadlet del gateway | l'indirizzo che riceve «nuovo account da approvare»; senza, gli amministratori di piattaforma |

## Quello che il codice fa già (verificato il 10-11-2026)

Tutto scritto nel ramo C; resta da provare dal vivo sul VPS:

- registrazione con conferma dell'e-mail, accesso con PIN, «ricordami» per 30 giorni (`sws-web/src/registrazione.rs`,
  `sws-identita/src/registrazione.rs`);
- le due caselle alla registrazione, con data e versione delle condizioni salvate nell'account
  (`components/accesso/Registrazione.tsx`);
- l'ultimo accesso per utente, l'avviso a 12 mesi e la cancellazione dopo 30 giorni, solo per chi si è registrato da
  sé e solo se la posta d'installazione è configurata (`sws-identita/src/ciclo_di_vita.rs`, `sws-web/src/ciclo_account.rs`);
- la chiusura dell'account dalle impostazioni, con cancellazione dopo 30 giorni (`components/accesso/ChiudiAccount.tsx`);
- le registrazioni mai confermate cancellate dopo 30 giorni;
- le pagine pubbliche `/condizioni` e `/privacy`, dichiarate in `check_rotte_preauth.sh`; dal 17-12-2026 solo con
  `--gateway-testi-legali` (o `--gateway-registrazione`), anche a registrazione chiusa;
- il registro delle attività potato a 12 mesi ogni giorno (`sws-audit`, `AuditLog::pota`).
