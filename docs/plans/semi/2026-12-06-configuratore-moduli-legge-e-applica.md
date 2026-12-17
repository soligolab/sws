# Il configuratore dei moduli: leggere il valore vero, applicarlo a comando, mettere in servizio — seme

> **Stato: seme — decisione.** Nato il 06-12-2026. Richiesta del maintainer, per Modbus (almeno): la funzione di
> configurazione esiste, per esempio per **configurare gli ingressi analogici**, e va completata in due punti:
> 1. «serve che all'apertura **legga il dato reale** e aggiorni i **menù a tendina**»;
> 2. «serve un **pulsante per forzare l'invio**, che ora avviene solo al riavvio dell'impianto».
>
> **Allargato il 17-12-2026** con la **messa in servizio** dei moduli che si configurano con i dip switch (il caso
> dell'analizzatore Pixsys 2000.35.021): vedi la sezione in fondo.
>
> **Quando questo lavoro comincia, il primo passo è una sessione di plan approfondita, dedicata, per sviscerarne
> tutti i dettagli.**

## Le misure di oggi (06-12-2026)

- Il piano archiviato [configuratore moduli](../../archive/2026-10-04-configuratore-moduli.md) (decisione del
  25-10-2026): il progetto dice com'è configurato ogni modulo, e il runtime, **a ogni sessione**, scrive solo le
  differenze (`applica_setup` in `sws-plugin-modbus/src/lib.rs`).
- Nell'IDE la sezione `SetupModulo` (`config/sorgenti/DispositiviModbus.tsx`) mostra un menù a tendina o un campo per
  ogni parametro del gruppo «configurazione» che il catalogo dichiara scrivibile (`setupModulo.ts`). I valori che
  mostra sono quelli **del progetto** (`d.setup`), non quelli che il modulo ha adesso.
- Quindi oggi: il menù può dire una cosa e il modulo averne un'altra, e per mandare il valore bisogna riavviare la
  sorgente.
- La lettura di prova (fase 1 dei [valori live](../2026-12-05-valori-live-dei-dispositivi.md), `LetturaProva`) legge
  già registri senza creare tag: è il punto da cui partire per la lettura del setup.

## L'idea

- **All'apertura** della scheda del dispositivo, l'IDE legge dal modulo i registri di configurazione e porta i menù a
  tendina sul valore vero. Un segno dice dove il valore del progetto e quello del modulo differiscono.
- **Un pulsante «Applica ora»** manda subito al modulo le differenze, senza riavviare l'impianto, e mostra l'esito
  per parametro.

## Da decidere nella sessione di plan

- Se il menù mostra il valore del modulo, quello del progetto, o tutti e due (con la differenza evidenziata).
- Chi vince quando differiscono, e se la lettura può riscrivere il progetto («prendi i valori del modulo»).
- La scrittura a comando passa dal bus in marcia (una sola sessione sulla seriale) e rispetta il ritardo di 10 s del
  salvataggio in memoria per gli MCM260X (`setup_ritardato`).
- Il ruolo che può forzare l'invio (la scrittura su un modulo vero è un'azione di impianto).
- Cosa succede nel cloud: la richiesta va al pannello, come la lettura di prova.
- Se vale solo per Modbus o anche per i protocolli che avranno un setup.

## Il caso nuovo: la messa in servizio con i dip switch (17-12-2026)

Richiesta del maintainer del 17-12-2026, per l'analizzatore di rete Pixsys 2000.35.021: «il dispositivo ha due
baudrate usati per configurarlo sempre sull'indirizzo 1, 9600 e 38400, poi una volta configurato ID e BAUDRATE
bisogna mettere i dip a 00. […] possiamo studiare un meccanismo da usare in queste situazioni, una funzione di setup
del dispositivo modbus». Il seme quindi si allarga: non solo «leggi e applica», anche **la messa in servizio**.

### Il modulo, dal manuale (2300.10.219-RevA, §7.1)

| Dip | Il modulo usa |
|---|---|
| 0-0 | indirizzo, baud e parità scritti nella EEPROM (registri 40003, 40005, 40006) |
| 1-0 | indirizzo 1, 9600 baud |
| 1-1 | indirizzo 1, 38400 baud |

- Il manuale dice: «Any change made by dip-switch requires to switch off the power supply». La procedura del manuale:
  scrivere i registri, salvare con il registro COMMAND (40252 = 0xC1C0, 49600), spegnere, mettere i dip a 0-0,
  riaccendere.
- Il maintainer pensava che il passaggio dei dip a 00 valesse subito. La prova al banco del 17-12-2026 dà ragione
  al manuale (vedi sotto).

### Le prove al banco del 17-12-2026

- Banco: plx800-a-p3-c6-084dcf, seriale `/dev/ttyCOM2`. Il modulo misura l'alimentazione **in continua a 24 V** dei
  prodotti sotto test; il carico va in on-off.
- Il modulo risponde solo a indirizzo 1 e 9600 baud. Holding 40001-40014: 7, 34, 1, 1, 3 (9600), 0, 10, 2, TV 1.0,
  TA 1.0, 506 (registro 40013, non documentato), 50.
- La posizione dei dip non si vede da software: la EEPROM ha gli stessi valori della posizione 1-0.
- Il baud di fabbrica del manuale è 2400 (valore 1); il modulo ha 9600 (valore 3).
- A carico acceso: 25,52 V, 0,455-0,484 A, P 12,26-12,98 W, S 11,62-12,34 VA, cos φ 1, f 0 Hz (continua).
  Confermati l'ordine dei float `cdab` (la copia MSW-first da 40133 coincide) e la scala della corrente (mA).
- Da capire, forse con Pixsys: in continua P supera S del 5 %; lo stato (40072) vale sempre 128, bit 7 «riservato».
- Le prove di scrittura, una alla volta, con il maintainer ai dip:
  1. dip da 0-0 a 1-1 a modulo acceso: il modulo resta a 9600. **I dip si leggono solo all'accensione.**
  2. spento e riacceso con 1-1: risponde a indirizzo 1, 38400.
  3. in setup, scritti indirizzo 2 e baud 19200 **senza** 0xC1C0; dip a 0-0 e riacceso: torna a 1 e 9600.
     **Senza il salvataggio la scrittura si perde.**
  4. in setup 1-0, scritti indirizzo 2, baud 19200 e **0xC1C0**; dip a 0-0 e riacceso: risponde a indirizzo 2,
     19200. **La procedura del manuale è confermata.**
  5. con i dip a 0-0, a indirizzo 2 e 19200, scritti indirizzo 1, baud 9600 e 0xC1C0: il modulo resta a 2 e
     19200 fino alla riaccensione, poi risponde a 1 e 9600. **Con indirizzo e baud noti, i dip non servono:** si
     scrive, si salva e si riaccende.
- Alla fine il modulo è come all'inizio: indirizzo 1, 9600, dip 0-0 (prima erano a 1-0).

### Perché oggi non basta

- Il configuratore esclude proprio indirizzo, baud e parità (`"setup": false` nel catalogo): scritti sul bus in
  marcia, spezzerebbero la comunicazione.
- La messa in servizio parla con parametri **temporanei** (indirizzo 1, 9600 o 38400), diversi da quelli del bus.

### L'idea

- Una procedura guidata **«Messa in servizio»** nella scheda del dispositivo. Il catalogo la descrive, per esempio
  `modbus.messa_in_servizio`: i parametri temporanei possibili, i registri da scrivere, la codifica del baud, il
  comando di salvataggio, le istruzioni per l'operatore prima e dopo.
- I passi:
  1. l'operatore mette i dip in setup (1-0 o 1-1);
  2. il runtime apre una sessione temporanea all'indirizzo 1 e al baud scelto, e scrive ID, baud e parità;
  3. il runtime manda il comando di salvataggio, se il catalogo lo dichiara;
  4. l'operatore mette i dip a 0-0 e **spegne e riaccende il modulo** (obbligatorio, prova al banco);
  5. il runtime rilegge con i parametri nuovi e dice l'esito.
- Una seconda strada, senza dip: se indirizzo e baud attuali sono noti, il runtime scrive, salva e chiede solo di
  riaccendere il modulo. Fino alla riaccensione il modulo resta raggiungibile con i parametri vecchi.

### Da decidere nella sessione di plan (in più)

- La sessione temporanea sulla stessa seriale del bus in marcia: pausa del bus, cambio di baud, ripresa.
- Un altro modulo all'indirizzo 1 sullo stesso bus: la messa in servizio va fatta con il solo modulo nuovo collegato?
- Un modello generico per altri moduli con i dip o con un registro di «salva».
- Se «Applica ora» e «Messa in servizio» sono una funzione sola con due modi.
- Come il runtime sa che il modulo è stato riacceso (l'operatore conferma, oppure il runtime riprova la lettura).
