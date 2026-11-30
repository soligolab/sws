# La build di una dev che esaurisce la RAM della macchina — seme

> Nato il 30-11-2026, quando il PC `ufficio` si è bloccato durante la build della 2.28.0-dev.13.
>
> **Stato: seme — decisione.** Quando questo lavoro comincerà, il primo passo è una sessione di plan
> approfondita e dedicata, per sviscerarne tutti i dettagli. Qui ci sono il fatto e le misure del 30-11-2026, non un
> progetto.

## Il fatto

- `./scripts/build_dev.sh --arm64 --push` costruisce le gambe **in parallelo** (`esegui_gambe` in
  `scripts/lib_build.sh`). Le due gambe compilano `sws_web` nello stesso momento: circa **5 GB** di `rustc` ciascuna.
- Su `ufficio` (22 GB di RAM, 8 GB di swap), col desktop aperto, tre `plc_main` e kDrive, la RAM disponibile è scesa
  fino al blocco. Il registro del sistema alle 04:09: «Severe demand for real memory». Il PC è ripartito alle 04:40.
- La stessa build rifatta dopo il riavvio è riuscita: la RAM disponibile non è scesa sotto 7,7 GB.
- La dev.14 e la dev.15 sono state costruite con `--solo amd64`: 11 min 45 s e 9 min 51 s.

## Le strade già visibili

1. Le gambe **in sequenza** quando la RAM disponibile all'avvio è sotto una soglia (per esempio 12 GB), in parallelo
   altrimenti.
2. Un limite di `CARGO_BUILD_JOBS` per gamba quando le gambe vanno insieme.
3. Niente automatismo: una riga nell'aiuto di `build_dev.sh` e in `docs/HOWTO.md` §19 («su una macchina col desktop
   aperto, `--solo` una gamba alla volta»).

Quale strada, e con quale soglia, lo decide il maintainer. Le rc (`build_rc.sh`, tre gambe in parallelo col profilo
`release`) pesano di più e vanno guardate nella stessa sessione.
