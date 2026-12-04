# Deploy, utenti e connessione: un piano unico da sei semi (04-12-2026)

> **Stato: fatto, da collaudare** (04-12-2026, ramo `feat/deploy-users-connection`, in `main` senza dev). Prima:
> **pronto** (04-12-2026). Sessione di plan del 04-12-2026: il maintainer ha chiesto quali semi si possono
> accorpare in un piano unico, poi ha scelto «Deploy, utenti e connessione». Le quattro decisioni sono prese, tutte
> sulla proposta (tabella in fondo).

## Da dove viene

Sei semi, tutti nati da un collaudo, tutti sulle stesse schermate dell'IDE e del pannello:

| Seme | Cosa porta qui |
|---|---|
| [conferme di un deploy e login dopo gli utenti](../archive/2026-11-25-deploy-conferme-e-login-dopo-gli-utenti.md) | tre finestre di fila per un deploy; il 429 dopo la sostituzione degli utenti; la finestra «un progetto con un altro nome» illeggibile |
| [codice di abbinamento senza utenti](../archive/2026-11-25-codice-di-abbinamento-col-cloud-senza-utenti.md) | un pannello abbinato al cloud e senza utenti mostra un codice di abbinamento |
| [il «Later» del cambio password](../archive/2026-11-15-cambio-password-later-errore.md) | «Più tardi» dice «password sbagliata» e intanto fa entrare |
| [Device: Connessione e rubrica](../archive/2026-11-30-sezione-device-connessione-e-rubrica.md) | «Connessione» e «Dispositivi» si confondono; «Fissa una versione…» non si trova |
| [pannello di controllo dallo schermo remoto](../archive/2026-11-25-pannello-di-controllo-dallo-schermo-remoto.md) | dallo schermo remoto del cloud il pannello di controllo non si apre |
| [residui dello spegnimento e dello storico](../archive/2026-11-28-residui-dello-spegnimento-e-dello-storico.md), punti 1–2 | l'IDE resta su «Update to ? started»; «1 old images» |

Il seme [credenziali e CRA](semi/2026-11-07-credenziali-cra.md) resta un seme: «Più tardi» e «non chiedere più» ci
sono già; la lettura delle norme è del piano CRA, parcheggiato.

## Le misure (04-12-2026)

1. **Le domande del deploy** nascono tutte in `deploy_to_remote` (`sws-web/src/remote.rs`, righe 3740–4070 circa):
   ogni condizione risponde subito con un 428 (`project-session`, `symbol-photos-unsupported`, `sostituisce-progetti`,
   `plant-identity-unsupported`, `serve-admin`, `utenti-vuoti`, `utenti-sostituiti`, `simboli-mancanti`,
   `rotate-screen`), e l'IDE (`store/conferme428.ts`, `confermaDopo428`) mostra una finestra e rimanda il deploy con
   la conferma. Quindi una domanda per giro, con stili diversi, e la rotazione (che riavvia) per ultima. IDE e
   `remote.rs` stanno nello stesso binario: cambiare la forma della risposta non chiede compatibilità fra versioni.
2. **Il 429 dopo un deploy**: `RemoteTarget.credenziali` tiene in memoria utente e password del «Connetti».
   `rientra` le riusa dopo il deploy, e `rinnova_sessione` a ogni 401 del canale WebSocket dei tag. Dopo un deploy
   che ha sostituito gli utenti, la password di prima non vale più: ogni giro del canale è un login fallito, e il
   blocco del pannello (`sws-auth`, 5 errori → 60 s, allungato a ogni tentativo) arriva da solo. L'IDE del progetto
   ha `users.yaml`, cioè gli hash delle password nuove: può sapere **prima** se la password che ha in memoria vale.
3. **La scelta dell'impianto** (`testoSceltaImpianto`) è un blocco di testo con righe «• …», e i pulsanti stanno
   sotto, in un altro ordine e su due righe.
4. **Il codice di abbinamento**: all'avvio, con l'accesso `InAttesa`, `main.rs` mostra il codice se `abbinamento.json`
   ne ha uno, e lo ha sempre (monouso: usato, se ne genera un altro). Il ramo «abbinato al cloud e senza utenti» non
   si raggiunge mai; il tunnel intanto si apre come abbinato.
5. **Il «Later»**: `ChangePasswordScreen.tsx` ha «Più tardi» come `type="button"` (`rimanda`), ma il modulo parte
   anche da un Invio della tastiera a schermo: l'errore «la vecchia password non è corretta» viene dal ramo `submit`.
6. **Il menu Device**: «Connessione» (`RuntimeConnectionTab.tsx`, il pannello collegato adesso) e «Dispositivi»
   (`DevicesTab.tsx`, la rubrica dei pannelli, vuota nel cloud); «Dispositivi» è anche una sezione delle sorgenti.
   «Fissa una versione…» sta in fondo a «Connessione», sotto deploy, utenti e registro.
7. **Lo schermo remoto**: `control-panel/api.ts` chiama `/api/control-panel…` dalla radice; le altre chiamate della
   pagina usano il prefisso `/schermo/<pannello>` (`prefissoSchermo()`), e il gateway non ha le rotte del pannello di
   controllo.
8. **Fine aggiornamento**: in `boot/AggiornamentoRuntime.tsx` lo stato `avviato` torna falso solo a un nuovo
   montaggio, e il «?» è `stato.disponibile`, vuoto a quel punto; `aggiornamento.daTogliere` non ha il plurale.

## Le fasi (una dev per fase, quando il maintainer chiede le build)

1. **A — il login dopo il deploy.** Prima di rientrare, l'IDE controlla la password in memoria contro `users.yaml`
   del progetto (lo stesso algoritmo di `sws-auth`): se non vale, non la prova e segna «servono le credenziali»;
   una password rifiutata dal pannello non si riprova più fino a un «Connetti». L'IDE lo dice in chiaro, una volta,
   con il campo per la password nuova (decisione 2).
2. **B — le domande del deploy in una finestra** (decisione 1): `deploy_to_remote` raccoglie tutte le condizioni e
   risponde **un** 428 con l'elenco; l'IDE le mostra insieme, ognuna con la sua scelta, e un solo «Procedi». La
   scelta dell'impianto diventa tre righe, ciascuna col pulsante accanto alla sua spiegazione.
3. **C — l'abbinamento senza utenti**: un pannello abbinato al cloud e senza utenti non mostra un codice, né nel log
   né nel pannello di controllo; il codice serve solo a un pannello non abbinato (decisione 4).
4. **D — il «Later»**: il modulo non parte quando si preme «Più tardi», neanche con l'Invio della tastiera a
   schermo; un test con l'Invio.
5. **E — il menu Device** (decisione 3).
6. **F — lo schermo remoto**: le chiamate del pannello di controllo prendono il prefisso dello schermo remoto, come
   il resto della pagina; un test del percorso.
7. **G — fine aggiornamento**: lo stato `avviato` torna falso quando l'esito arriva; il plurale di «old images».

CasaDomotica: nessuna modifica del progetto. Gli esempi non servono (sono schermate dell'IDE).

## Le decisioni del maintainer (04-12-2026)

Tutte e quattro sulla proposta.

| | Domanda | Decisione |
|---|---|---|
| 1 | Le domande del deploy | **Una finestra sola**: l'elenco di cosa succederà (gli utenti, il progetto sostituito, la rotazione che riavvia), ogni voce con la sua scelta, un solo «Procedi». |
| 2 | Il rientro dopo un deploy che ha sostituito gli utenti | **Controllo prima, poi una domanda sola**: se la password in memoria vale col `users.yaml` nuovo si rientra; se no, nessun tentativo e l'IDE chiede la password una volta. |
| 3 | Il menu Device | **La rubrica dentro «Connessione»** («Pannelli salvati», nascosta nel cloud) e l'**aggiornamento del runtime in una voce sua** («Aggiornamento»), con «Fissa una versione…». La voce «Dispositivi» sparisce dal menu Device. |
| 4 | Il codice di abbinamento | **Solo a un pannello non abbinato**: abbinato al cloud e senza utenti, il log e il pannello di controllo dicono «abbinato al cloud, nessun utente: si entra dall'IDE del cloud». |

## Com'è andata (04-12-2026, sessione su `ufficio`)

- **A**: `credenziali_rifiutate` in `RemoteTarget` (una password rifiutata non si riprova fino al «Connetti») e il
  controllo contro `users.yaml` dopo un deploy che porta gli utenti. La domanda all'utente c'era già: l'IDE mostra
  «riconnettiti» quando `autenticato` è falso; ora ci arriva con al più un tentativo, o nessuno.
- **B**: le cinque conferme vere si raccolgono in `domande` e partono in **un** 428 (`risposta_domande`: i campi
  della prima in cima, l'elenco in `conferme`). La scelta dell'impianto ora non scrive `meta.plant_id` né decide
  niente finché non torna la risposta. **Differenza dalla decisione 1**: i blocchi (`project-session`,
  `symbol-photos-unsupported`, `plant-identity-unsupported`, `serve-admin`) restano finestre sole, perché non si
  confermano: si corregge. Se la scelta dell'impianto cambia gli utenti in un modo che l'IDE non ha previsto, il server
  fa ancora una domanda sola: niente si perde.
- **C**: il log all'avvio era già corretto dal 25-11; restava il codice che apriva ancora un abbinamento in rete
  locale: ora `rivendica` risponde 409 `abbinato_al_cloud`. La pagina di stato il codice non lo mostrava già.
- **D**: la causa non si è riprodotta; il modulo ora ignora un invio mentre «Più tardi» lavora, e uno senza la
  password vecchia (il pulsante è spento, ma un invio implicito passava).
- **E**: la scheda `devices` non è più nel menu né nell'elenco delle schede; il componente vive in «Connessione».
  Nuova scheda `update`.
- **Da collaudare** (sulla prossima dev): un deploy con nome diverso, utenti e rotazione (una finestra); un deploy che
  sostituisce gli utenti con la password del «Connetti» che non vale più (nessun 429, l'avviso «riconnettiti»); un
  pannello abbinato al cloud senza utenti e il codice dalla rete locale; «Più tardi» sul pannello; il menu Device; il
  pannello di controllo dallo schermo remoto; un aggiornamento con la pagina aperta fino alla fine.
