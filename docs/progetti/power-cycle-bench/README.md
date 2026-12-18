# PowerCycleBench — il banco dei cicli di alimentazione su PLX800

Il progetto SWS che sostituisce il programma Python `PowerSupplyCycleTool`. Un PLX800 comanda con l'**uscita 0** il
teleruttore dei dispositivi in prova (fino a 16). A ogni ciclo il banco accende, aspetta che tutti rispondano in HTTP,
controlla in Modbus il contatore delle accensioni di ognuno, poi spegne (oppure riavvia via SSH) e ricomincia.

Piano: [`docs/plans/2026-12-09-banco-cicli-alimentazione-plx800.md`](../../plans/2026-12-09-banco-cicli-alimentazione-plx800.md).
Prima versione dell'11-12-2026. Non è un template: va nel cloud, per l'utente del maintainer.

## I file

| File | Cosa contiene |
|---|---|
| `build.py` | Il generatore: tag, sorgenti, pagine, cornice, lingue (it, en). **Si modifica questo**, non `project/`. |
| `bench_tick.py` | Lo script della macchina a stati. `build.py` lo copia in `project.yaml` (`global_scripts`). |
| `project/` | Il progetto generato: `project.yaml`, `cornici/`, `synoptics/`. |
| `fake_devices.py` | Tre (o più) dispositivi finti per la prova sul PC: HTTP e Modbus TCP. |

Comandi:

1. `python3 docs/progetti/power-cycle-bench/build.py` rigenera `project/`.
2. `python3 docs/progetti/power-cycle-bench/build.py --zip sws/tmp/PowerCycleBench.zip` fa anche lo ZIP per il cloud.
3. `python3 docs/progetti/power-cycle-bench/build.py --local <cartella>` fa la variante per il PC (vedi «Prova sul PC»).

## Mettere il progetto nel cloud e sul PLX800

1. Nell'IDE del cloud: «Nuovo progetto» → «Da ZIP» con `PowerCycleBench.zip`.
2. Configurazione → Protocolli → sorgente **ssh**: controlla utente (`pixsys`) e comando (`sudo /sbin/reboot`), e
   scrivi la **password**. La password non sta nello ZIP e non sta in git.
3. Aggiorna il PLX800 alla **2.28.0-dev.41 o dopo**: le sorgenti `http_probe` e `ssh_exec` non ci sono prima.
   L'11-12-2026 il PLX800 di prova aveva la dev.22.
4. Fai il deploy sul PLX800 abbinato.
5. Al primo avvio lo script scrive le impostazioni predefinite: gli 11 indirizzi del programma Python
   (192.168.60.5 … .15), i tempi 120 / 150 / 30 / 5 s, il controllo Modbus acceso, «fermati alla prima anomalia»
   acceso. Le cambi dalle pagine «Dispositivi» e «Impostazioni».

**Avvertenza**: un deploy che cambia la sorgente `io` apre il teleruttore. Il PLX800 del banco non deve stare sotto il
suo teleruttore.

## I tag

- `bench.*`: tag semplici. I tempi, le opzioni e i contatori sono persistenti; lo stato no.
- Due tipi per dispositivo, in «Configurazione → Types»:
  - `DutConfig`, istanze `dut01_cfg` … `dut16_cfg`: `ip`, `enabled`, `modbus`. Persistente: cambia solo quando
    qualcuno lo modifica;
  - `Dut`, istanze `dut01` … `dut16`: `url`, `online`, `last_ok`, `response_ms`, `http_status`, `first_ok`,
    `boot_s`, `counter`, `time_count`, `state`, `ssh_ok`, `ssh_error`. Non persistente.

  Sono due perché un'istanza persistente si salva intera: con un tipo solo, lo stato che cambia ogni secondo
  riscriverebbe il file dei valori salvati ogni 10 s, e dopo un riavvio tornerebbe uno stato vecchio.
- `io.out0` (il teleruttore) e `ssh.run`.
- `bench.modules_expected` («moduli attesi»): vero quando i dispositivi devono rispondere. Lo scrive lo script. Vedi
  «L'assenza prevista dei moduli».

## Le pagine

- **Banco**: i comandi, lo stato del test, i contatori, il teleruttore, e una riga per dispositivo (abilitato, HTTP,
  stato, tempo di avvio, contatore, errore SSH).
  - **Test Modbus** legge il contatore di ogni dispositivo con «Modbus», anche a test in corso: serve a provare la
    comunicazione prima di avviare (14-12-2026). Sul PLX800 il firewall dei dispositivi chiudeva la porta 502.
  - **Azzera contatori** e **Azzera tempo** rileggono i contatori dopo la scrittura e dicono su quali dispositivi
    l'azzeramento non è riuscito. «Azzera contatori» azzera anche «Accensioni eseguite» e il conteggio di partenza.
  - Con il test fermo, l'esito di ogni dispositivo va nella colonna «Stato»: in blu «modbus ok» e «azzerato», in
    rosso «modbus assente» e «non azzerato». Il riassunto, e un comando rifiutato, stanno nella riga sotto la tabella.
  - Accanto allo stato, il valore letto: «letto 1» dopo il test o l'azzeramento, «letto 0, atteso 2» con il contatore
    errato, «nessuna risposta» se il Modbus tace.
- **Dispositivi**: l'indirizzo IP di ogni posto (si scrive nella cella e si conferma con Invio), «Nel test»,
  «Modbus», e l'URL che ne nasce.
- **Impostazioni**: i tempi, il conteggio di partenza, le tre opzioni, il modello dell'URL (`{ip}` = indirizzo).
- **Report**: la riga di ogni ciclo e il registro, con «⬇ CSV».

La riga del report: `ciclo; primo; ultimo; ritardo s; avvio max s; mancanti`. Il primo e l'ultimo sono gli indirizzi
che hanno risposto per primo e per ultimo; il ritardo è fra le due risposte, come nel programma Python.

## Come gira un ciclo

1. **Accensione**: il conteggio sale di 1, l'uscita 0 si chiude. Attesa `Attesa dopo l'accensione`.
2. **Controllo HTTP**: ogni dispositivo abilitato deve rispondere 200. Il tempo di avvio è dall'accensione alla
   prima risposta. Il tempo limite è `Tempo massimo per rispondere tutti`, dalla prima risposta.
3. **Controllo Modbus** (se acceso): il registro 0 di ogni dispositivo con «Modbus» deve valere il numero del ciclo,
   con qualità buona. Il banco aspetta al più 10 s.
4. Senza SSH: **spegnimento**, attesa `Attesa a spento`, poi il ciclo successivo.
5. Con SSH: il comando su tutti, poi l'attesa che il Modbus taccia e che l'HTTP taccia (al più 120 s ciascuno),
   poi il ciclo successivo. L'uscita 0 resta chiusa.

Fra due fasi c'è `Attesa fra le fasi`. **Avvia**, con l'alimentazione già accesa, prima spegne (o riavvia via SSH):
altrimenti i contatori restano indietro di uno.

Un dispositivo che non risponde, un contatore errato, un dispositivo che non si spegne sono **anomalie**. Con
«Fermati alla prima anomalia» il test si ferma con lo stato «GUASTO»; senza, l'anomalia si conta e il test continua
senza quel dispositivo per quel ciclo. «Accensioni con anomalia» conta i dispositivi, come nel programma Python.

Lo stop e il guasto copiano le accensioni eseguite in «Conteggio di partenza»: il test successivo riparte da lì.
Dopo un riavvio del runtime il test è fermo.

## L'assenza prevista dei moduli (dal 18-12-2026)

Il banco spegne i dispositivi a ogni ciclo. Senza un'altra regola ogni sorgente `mbNN` scrive nel registro «il
dispositivo non risponde» a ogni spegnimento: 16 righe per ciclo, per migliaia di cicli. Con l'**assenza prevista**
(piano [`docs/plans/2026-12-17-assenza-prevista-e-code-inverter.md`](../../plans/2026-12-17-assenza-prevista-e-code-inverter.md),
decisione 2 del maintainer) le sorgenti sono a riposo quando il banco non aspetta i dispositivi.

- Lo script scrive il tag bool `bench.modules_expected` («moduli attesi»). È **vero** quando il teleruttore è chiuso
  da almeno `Attesa dopo l'accensione` (`bench.pre_check_s`, il tempo di avvio dei dispositivi) e nessun riavvio SSH
  è in corso. È **falso** a teleruttore aperto, durante l'avvio, durante il riavvio SSH (fasi «Riavvio SSH», «Attesa
  Modbus muto», «Attesa HTTP muto») e nel passo di accensione di ogni ciclo. Lo script lo scrive a ogni cambio, e
  anche quando la sua qualità non è `Good`: all'apertura del progetto il runtime lo semina Incerto, e un tag Incerto
  non mette a riposo.
- `build.py` mette su ognuna delle 16 sorgenti `mbNN`:

  ```yaml
  expected_absence:
    tag: bench.modules_expected
    when: false
  ```

  `when: false` vuol dire: la sorgente è a riposo quando il tag è falso.
- A riposo la sorgente interroga come sempre. Un dispositivo che tace non scrive WARN e INFO nel registro, e i suoi
  tag tengono l'ultimo valore con qualità **Incerto**, non `Bad`. Se il dispositivo risponde, tutto è normale.
- I controlli Modbus dello script guardano la qualità `Good`. Un dispositivo muto a riposo è Incerto, quindi per lo
  script non risponde, come prima. «Attesa Modbus muto» funziona ancora.
- Quando `bench.modules_expected` torna vero, il conteggio dei giri muti riparte da zero. Un dispositivo che non si
  avvia lo dice **una volta** nel registro, dopo 3 giri: è il guasto vero.
- Il tempo di avvio sta nel banco, non nel runtime: il runtime non ha un margine dopo la fine del riposo. Se un
  dispositivo ha bisogno di più tempo per il Modbus, aumenta `Attesa dopo l'accensione`.
- Un comando manuale «Riavvio SSH» rimette l'attesa: i dispositivi non sono attesi per `Attesa dopo l'accensione`.
- Nell'IDE la card di una sorgente `mbNN` mostra la luna «a riposo» a teleruttore aperto. Il tag
  `mbNN.expected_absence` vale vero durante il riposo.

**Il progetto non va nel cloud né sul PLX800 senza il maintainer.** Il collaudo col teleruttore è in
[`docs/COLLAUDI_IN_SOSPESO.md`](../../COLLAUDI_IN_SOSPESO.md), voce AP-7.

## Differenze dal programma Python

- Il controllo HTTP ha un tempo limite; nel Python aspettava per sempre.
- Il tempo di avvio per dispositivo è nuovo.
- «Modbus» per dispositivo è rispettato; nel Python era ignorato.
- Il controllo Modbus aspetta fino a 10 s il valore nuovo; nel Python leggeva una volta sola.
- L'esito del comando SSH è solo un avviso nel registro: un riavvio chiude la sessione prima dello stato di uscita.
  Decidono i controlli dopo (Modbus e HTTP muti).
- La password SSH sta in `secrets.yaml`, non in chiaro in un file di configurazione.

## Prova sul PC (11-12-2026)

Con un runtime locale e tre dispositivi finti su 127.0.0.11-13:

1. `python3 docs/progetti/power-cycle-bench/build.py --local sws/tmp/pcb-run/projects/pcb-local`
   (niente modulo I/O, l'uscita 0 è un tag; Modbus sulla porta 1502).
2. Un runtime con quel progetto, `--senza-autenticazione`, e RestrictedPython nel `PYTHONPATH` (la sandbox vera).
3. `python3 docs/progetti/power-cycle-bench/fake_devices.py --runtime http://127.0.0.1:<porta admin> --count 3 --faults <cartella>`.
4. Impostazioni: modello `http://{ip}:8081/`, indirizzi 127.0.0.11-13, gli altri posti fuori, tempi brevi.

Esiti: cicli completi con il contatore giusto; «fermati» con un dispositivo guasto (`broken-3`); «continua» con lo
stesso guasto e con un contatore bloccato (`stuck-2`); pausa, ripresa e stop; azzeramento dei contatori in Modbus;
import dello ZIP. Nessun errore dello script nel log.

## Limiti noti della prima versione

- L'indirizzo si scrive in una tabella con una cella scrivibile: è la sola casella di testo del motore web. Col tema
  chiaro del browser la casella è bianca e il testo si legge male; un posto senza indirizzo mostra `0`. Un oggetto
  «campo di testo» vero è la fase 3 del piano.
- I tag persistenti si salvano al più ogni 10 s.
- I simboli (dispositivo, teleruttore, alimentatore) arriveranno con l'assistente IA, dopo l'import.
- Non è ancora provato su un PLX800 con il teleruttore: è il collaudo con `/test-changes`.
- Un posto senza indirizzo (o fuori dal test) ha ancora la sua sorgente `mbNN`, su un indirizzo che non risponde. Con
  i moduli attesi la sorgente dice una volta «il dispositivo non risponde». Il riposo non la copre: lo stato del
  posto non entra in `bench.modules_expected`.
- L'assenza prevista vuole un runtime **2.28.0-dev.53 o dopo**. Un runtime più vecchio ignora il campo senza dirlo:
  il registro torna a scrivere un avviso a ogni spegnimento.
