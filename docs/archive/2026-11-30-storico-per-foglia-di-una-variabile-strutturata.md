# Lo storico di una sola foglia di una variabile strutturata (seme, 30-11-2026)

> **CONFLUITO il 01-12-2026** nel [piano unico](../plans/2026-12-01-assistente-pipe-e-foglie.md), fase C2.

> **Seme — decisione.** Quando questo lavoro comincia, il primo passo è una sessione di plan dedicata e approfondita,
> che definisce ogni dettaglio. Il testo qui sotto è l'idea e le misure del giorno, non il progetto.

## L'idea

Collaudo della 2.28.0-dev.13 sul WP630 (30-11-2026), progetto `Slider_WP630`, due moduli Pixsys MCM280X
(`mcm280x_1`, `mcm280x_1_2`) dello stesso tipo. Per mettere in un trend `mcm280x_1.ingressi.ai1` serviva lo storico di
quella foglia. Il maintainer: «non posso attivare l'history su un singolo dato dell'mcm280».

## Le misure di oggi

- La variabile strutturata ha un solo interruttore `history` (`TagDef`, `sws-core/src/project.rs`), che vale per tutta
  la struttura.
- Ogni membro del tipo ha il suo `history` (`Membro`, nasce acceso). Lo storico di una foglia è
  `history` della variabile **e** `history` del membro (`sws-historian/src/registry.rs`, righe 162-187).
- Quindi oggi lo storico di `ai1` si sceglie per **tutte** le istanze del tipo insieme: accenderlo su `mcm280x_1` e non
  su `mcm280x_1_2` non si può. Accendere la variabile intera manda nello storico circa 40 foglie.

## Le opzioni visibili oggi

1. **Un'eccezione per istanza**: nella variabile, una mappa `history_members: { "ingressi.ai1": true, … }` che vince
   sul tipo. Nella scheda Tags, un interruttore History accanto a ogni foglia della variabile aperta.
2. **Lo storico chiesto da chi lo usa**: un trend o un report che legge una foglia la mette nello storico da sé. Più
   comodo, ma lo storico cambierebbe senza una scelta esplicita.
3. Lasciare com'è e dirlo meglio nell'interfaccia (la History della foglia sta nel tipo).

Da decidere nella sessione di plan: quale opzione; come la vede l'import CSV; cosa succede quando il tipo cambia
(membro rinominato o tolto); il costo sullo storico di CasaDomotica, che usa variabili strutturate.
