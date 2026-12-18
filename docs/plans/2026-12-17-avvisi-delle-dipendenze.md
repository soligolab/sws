# Gli avvisi delle dipendenze, nell'immagine e nella SPA

> **Stato: verifica.** Piano nato il 17-12-2026 dal seme del 10-11-2026 (in fondo a questo file, testo originale),
> dopo la sessione di plan del 17-12-2026: tre analisi e tre critiche in `tmp/tre-semi/analisi.json`, voce «avvisi».
> Dove l'analisi e la critica sono diverse, vale la critica. Le decisioni sono del maintainer, date il 17-12-2026.
> Il codice è fatto (fasi F1-F4, 17-12-2026) sul ramo `feat/avvisi-dipendenze`; resta il collaudo AV-1…AV-9 con la
> dev, poi la chiusura. Il piano è stato scritto dopo il codice (fase A0 del 18-12-2026, ramo `fix/sito-pagine`).

## Stato delle fasi (18-12-2026)

| Fase | Cosa | Stato | Commit |
|---|---|---|---|
| F0 | seme → piano (questo file) | fatta il 18-12-2026, dopo il codice | `987559c8` (fase A0) |
| F1 | font: il testo OFL accanto a ogni font, i DSEG originali nel browser | fatta il 17-12-2026 | `c7bccdac` |
| F2a | generatore e fascicolo `THIRD-PARTY-NOTICES.txt`, con il BOM UTF-8 | fatta il 17-12-2026 | `21991607` |
| — | `cargo fetch --locked` per i 3 target, due `--scrivi` e `cmp` | fatto il 18-12-2026 (Z1) | `86958358` |
| F2b | valutatore SPDX, guardia `check_licenze.sh`, voce `0002` di s7 | fatta il 17-12-2026 | `ed5bcc67` |
| F3 | il fascicolo in immagine, Tiny TY, pacchetti; guardia in `build_dev.sh` e `build_rc.sh` | fatta il 17-12-2026 | `86402922` |
| F4 | i link: menu dell'account, scheda e piè di pagina della home (BOM, nessuna rotta) | fatta il 17-12-2026 | `86402922` |
| F5 | documenti: `third-party/`, `scripts/README.md`, manuale 01/09/13, validatore, CHANGELOG, NOVITA | fatta con F1-F4 | nei commit sopra |
| — | il fascicolo controllato in cima alla pila: Z2 lo rigenera uguale byte per byte; Z3 e Z4 (`--controlla`) verdi, 498 componenti, nessun lock cambiato | fatto il 18-12-2026 | `f70b2804` (Z2), `6a60ec08` (Z3), `1eed96b3` (Z4) |
| — | la licenza di Mermaid per il manuale pubblico, `third-party/manuale/mermaid.md` (fuori dal fascicolo: non è nell'immagine) | fatta il 18-12-2026 (fase S1 di `fix/sito-pagine`) | `df69529d` |
| F6 | collaudo AV-1…AV-9 con la dev, poi chiusura in `docs/archive/` | **da fare** | — |

## Decisioni del maintainer (17-12-2026)

1. **MPL-2.0 è ammessa in generale.** Il fascicolo dà per ogni crate MPL il link al sorgente (MPL §3.2). Una patch in
   `patches/` su un crate MPL va pubblicata: lo dice `third-party/README.md`.
2. **Il fascicolo è pubblico ovunque.** Sta in `sws-editor/public/`, arriva in `dist/` e si legge senza login a
   `/THIRD-PARTY-NOTICES.txt`, sulla 7443, sulla 7444 e nel gateway. Il file comincia con un BOM UTF-8: nessuna rotta
   `/licenze` e nessun handler Rust. Se il BOM non basta in un browser, la rotta si aggiunge (collaudo AV-4).
3. **I link**: la scheda «E i componenti di terze parti?» e il piè di pagina della home; nel menu dell'account la voce
   «Licenze di terze parti», **sopra** la firma della build (la firma resta in fondo, `BarraIdentita.tsx`).
4. **`LICENSING.md` non cambia.** La frase proposta va nella lista per il legale (`docs/legale/LEGGIMI.md`, punto 10).
5. **Foto di prodotto e loghi**: una riga generica nell'intestazione del fascicolo («I nomi, i marchi e le immagini di
   prodotto citati sono dei rispettivi titolari») e il punto 9 della lista per il legale. Per Pixsys serve un
   permesso scritto.
6. **DSEG nel browser = i file originali del pannello**, uguali byte per byte (`cmp` in `check_font.sh`).
7. **I testi OFL accanto a IBM Plex e Noto Emoji.** I woff2 di IBM Plex escono in `dist/assets/` con l'hash: il plugin
   `plexLicences` di `vite.config.ts` mette lì anche i testi, e `check_font.sh` lo verifica.
8. **Il firmware Realtek è un'eccezione per nome**, con il suo `LICENCE.rtlwifi_firmware.txt` nel fascicolo.
9. **I crate di SWS** (`AGPL-3.0-only OR LicenseRef-SWS-Commercial`) restano fuori dalla guardia e dal fascicolo.
10. **I crate di `[patch.crates-io]`** (`lvgl-sys`, `lvgl`, `s7`) puntano al repository di SWS e a `patches/`, non a
    crates.io. `s7` dichiara `license = "BSD-3-Clause"` (patch `0002`, voce in `check_vendor_patches.sh`).
11. **Prima di generare**: `cargo fetch --locked` per tutte le piattaforme, due generazioni e `cmp`. Il generatore si
    ferma se manca il sorgente di un crate: non ripiega su un testo standard.
12. **Una dev sola alla fine**, la dev.53, dopo gli altri lavori dei rami annidati.

## Scelte tecniche (analisi del 17-12-2026, corrette dalla critica)

- Lo strumento è uno script nostro: `scripts/licenze_terze_parti.py`, Python stdlib, `python3 -I`, senza rete. Niente
  `cargo-deny` e niente `cargo-about`: pip manca sul portatile, e lo script copre anche npm, font, icone e firmware.
- Il fascicolo è committato e deterministico: niente data, niente versione. Un aggiornamento delle dipendenze si vede
  nel diff.
- Insieme Rust: `cargo tree -e normal` sul workspace, unione di x86_64, aarch64 e armv7 Linux. `sws-kiosk` è escluso
  (non si distribuisce). Insieme npm: `pnpm licenses list --prod --json`, più una voce fissa per gli aiuti di Vite
  nel bundle (Vite è una devDependency).
- Licenze ammesse per tutti: le permissive e MPL-2.0. Solo per font, icone e immagini: OFL-1.1, CC0-1.0, CC-BY-4.0,
  Bitstream-Vera. GPL, AGPL e LGPL passano solo dentro un OR con una licenza ammessa.
- Con un OR il fascicolo scrive la licenza usata. Il link al sorgente ha la forma
  `https://crates.io/crates/<nome>/<versione>`.
- La guardia `check_licenze.sh` sta in `check_static.sh` e nel controllo preliminare di `build_dev.sh` e `build_rc.sh`.
  Lancia i test Python (`tests/python/test_licenze_terze_parti.py`) e `tests/shell/licenze.sh`: da soli non li lancia
  nessuno. La CI GitHub non cambia ora.

## Misure (17-12-2026)

- Rust: 442 crate nel fascicolo, dai 3 target Linux. 10 sono MPL-2.0 (`async-opcua` ×9, `serialport`), nessuno con
  patch. `unescaper` è «MIT OR GPL-3.0-only». 21 crate del workspace hanno la licenza di SWS: sono esclusi.
- npm: 45 pacchetti in `--prod` (41 MIT, 2 OFL-1.1 di fontsource, 1 Unlicense, 1 Apache-2.0). Il fascicolo ne
  elenca 46: c'è anche la voce fissa di Vite (MIT). `qrcode-generator` non ha un file di licenza: eccezione nello
  script.
- Totale della guardia: 498 componenti (Z1, 18-12-2026). Il fascicolo pesa circa 0,95 MB, 19.755 righe.
- Font: DotGothic16 e Noto Emoji non hanno un Reserved Font Name (RFN), quindi la riduzione va bene. DSEG ha il RFN
  «DSEG»: i woff2 ridotti erano una versione modificata. Le LICENSE di `@fontsource/ibm-plex-*` non hanno RFN.
- MDI non ha un `NOTICE` a monte (`third-party/mdi.md`): basta il testo Apache-2.0. Il seme era impreciso.
- Il registry dell'host può non avere i crate usati solo nelle build cross (`CARGO_HOME` separato in
  `build_container.sh` e `build_armv7.sh`): per questo serve `cargo fetch --locked` prima di generare.

## Il collaudo che resta (F6)

Le voci stanno in [`docs/COLLAUDI_IN_SOSPESO.md`](../COLLAUDI_IN_SOSPESO.md), sezioni «Collaudo del fascicolo degli
avvisi» e «Collaudo dei font con la loro licenza». Si fanno con la dev.53.

| Voce | Cosa si guarda |
|---|---|
| AV-1 | i valori a 7 segmenti nella pagina «6 Pending» del `sws-validator`: uguali a prima, nell'IDE e nel viewer web |
| AV-2 | testi «Segmenti 7» e «Segmenti 14» in grassetto nell'IDE: nessuna ricaduta su Sans |
| AV-3 | `/fonts/IBMPlexSans-OFL.txt`, `/fonts/NotoEmoji-OFL.txt` e il testo Plex in `/assets/` si aprono |
| AV-4 | `/THIRD-PARTY-NOTICES.txt` da IDE, pannello e home del cloud: gli accenti sono giusti (il BOM basta) |
| AV-5 | la voce «Licenze di terze parti» nel menu dell'account, sopra la firma, nell'IDE e nella console |
| AV-6 | i due link della home del cloud, senza login, in italiano e in inglese |
| AV-7 | `/usr/share/sws/licenza` nell'immagine della dev ha `LICENSE`, `LICENSING.md` e il fascicolo |
| AV-8 | il pacchetto Tiny TY della dev ha il fascicolo nella radice |
| AV-9 | il log della dev finisce con «check_licenze: every licence allowed» |

Dopo il collaudo: il piano va in `docs/archive/` con la sua riga nel README, e la riga di questo file esce da
[`README.md`](README.md). Un'anomalia diventa la patch successiva.

## Fuori dal piano

- SBOM npm e SBOM per release: sessione CRA-5 (`feat/cra-5-signing-sbom-scan`).
- Il sito mkdocs del manuale (Google Fonts, CDN, JavaScript di Material): fase S1 del lavoro sul sito (ramo
  `fix/sito-pagine`). Attenzione: lo script legge ogni `third-party/*.md` come un'icona della SPA. Una scheda di
  Mermaid in `third-party/` entra quindi nel fascicolo della SPA, che Mermaid non contiene.
- `sws-kiosk`: non si distribuisce.
- La lettura legale di RFN, MPL §3.2, foto e loghi: punti 8, 9 e 10 di [`docs/legale/LEGGIMI.md`](../legale/LEGGIMI.md).

## Rischi

- **La guardia diventa rossa a ogni cambio di `Cargo.lock`, `pnpm-lock.yaml` o `third-party/`.** È voluto. Rimedio:
  `(cd sws-runtime && cargo fetch --locked)`, poi `python3 -I scripts/licenze_terze_parti.py --scrivi`. Con più
  rami annidati, il fascicolo si rigenera dopo l'ultimo lavoro, prima della dev.
- Un editor che toglie il BOM o cambia l'a-capo finale fa diventare rossa la guardia: il file non si modifica a mano.
- `cargo tree --offline` senza il registry, o `pnpm licenses` senza `node_modules`: la guardia esce rossa e dice il
  comando da lanciare.
- Il C compilato dentro i crate (LVGL, AWS-LC, SQLite, SDL2) è coperto solo dai file dei crate. LVGL ha la sua
  eccezione (TLSF, printf, generatore QR, Montserrat con Font Awesome).
- Il fascicolo pubblica i nomi e le e-mail degli autori presi dai manifest: sono già pubblici su crates.io e npm.
- Le scelte su RFN e MPL §3.2 sono una lettura tecnica, non un parere legale.

---

## Il seme del 10-11-2026 (testo originale)

**Correzioni del 17-12-2026**: MDI non ha un `NOTICE` a monte; DotGothic16 e Noto Emoji non hanno un Reserved Font
Name; DSEG lo ha («DSEG»), quindi nel browser vanno i file originali.

### Gli avvisi delle dipendenze, nell'immagine e nella SPA (seme)

> **Stato: seme — decisione.** Nato il 10-11-2026 dalla decisione sulla licenza (doppia, AGPL-3.0 o commerciale,
> seme archiviato [`2026-10-29-licenza-del-software.md`](../archive/2026-10-29-licenza-del-software.md)). Il brief
> preparato per quella sessione elencava alcuni lavori che **non dipendono dalla licenza scelta**: valgono già oggi, con
> qualunque licenza, e non sono stati fatti insieme al cambio. **Quando questo lavoro comincerà, il primo passo è una
> sessione di plan approfondita e dedicata, per sviscerarne tutti i dettagli.**

#### Cosa c'è (10-11-2026)

- Dalla 2.26.0 l'immagine porta `LICENSE` e `LICENSING.md` in `/usr/share/sws/licenza/`. **Non porta** gli avvisi delle
  dipendenze: né `third-party/licenses/` (Apache-2.0, CC0, MIT), né le licenze dei crate Rust e dei pacchetti npm
  compilati dentro il binario e la SPA. La SPA servita dal cloud non ne porta nessuno.
- Le licenze delle dipendenze sono tutte permissive, tranne 10 crate **MPL-2.0** (`async-opcua` ×9, `serialport`):
  copyleft per file, compatibile con le due licenze di SWS, ma il testo MPL e l'indicazione di dove sta il loro sorgente
  vanno consegnati. MDI è Apache-2.0: vuole il suo `NOTICE`.
- `NotoEmoji-Regular.ttf` sta in `sws-editor/public/fonts/` senza il suo `NotoEmoji-OFL.txt` accanto (c'è solo nel
  percorso del pannello).
- `DotGothic16` che usiamo è un **sottoinsieme** del font, cioè un font modificato: va verificato se ha un Reserved Font
  Name che ci obbliga a cambiargli nome.
- Il `Cargo.toml` vendorizzato di `s7` non dichiara `license` (il codice è BSD-3-Clause).
- Si genera un SBOM, ma nessuno lo legge; nessuna guardia ferma una dipendenza con una licenza non ammessa. La specifica
  promette anche un SBOM per npm.

#### L'idea

Un fascicolo degli avvisi (`THIRD-PARTY-NOTICES` o simile) generato a ogni build per Rust e npm, che viaggia
nell'immagine accanto a `LICENSE` e dentro `dist/` della SPA; i testi OFL accanto a ogni font; `cargo deny` (o
`cargo about`) con l'elenco delle licenze ammesse, nella CI e in `check_static.sh`. Domande per la sessione di plan:
quale strumento, dove si pubblica il fascicolo nel cloud (una pagina `/licenze`?), e come si tiene allineato a ogni
aggiornamento di dipendenze.
