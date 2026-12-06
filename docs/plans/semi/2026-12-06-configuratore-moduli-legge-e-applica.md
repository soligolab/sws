# Il configuratore dei moduli: leggere il valore vero e applicarlo a comando — seme

> **Stato: seme — decisione.** Nato il 06-12-2026. Richiesta del maintainer, per Modbus (almeno): la funzione di
> configurazione esiste, per esempio per **configurare gli ingressi analogici**, e va completata in due punti:
> 1. «serve che all'apertura **legga il dato reale** e aggiorni i **menù a tendina**»;
> 2. «serve un **pulsante per forzare l'invio**, che ora avviene solo al riavvio dell'impianto».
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
