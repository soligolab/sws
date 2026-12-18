# Il manuale pubblico (`sws.soligo.net/manuale/`)

Il sito statico del manuale nasce da `docs/manual/` con mkdocs-material 9.5.39 in podman.
Dal 18-12-2026 (fase S1) il sito **non carica niente da altri host**: niente Google Fonts, niente unpkg,
niente CDN. Prima ogni visitatore mandava il suo indirizzo IP a Google e a unpkg, e l'informativa dice
che non ci sono altri fornitori.

## Gli script

| Script | Cosa fa |
|---|---|
| `prepara.py` | Copia i capitoli pubblici (`capitoli_pubblici.txt`) in `tmp/manuale-lavoro/docs`, riscrive i link che sul sito non portano da nessuna parte, copia il tema (`tema/`) e scrive `mkdocs.yml`. |
| `genera_sito.sh` | Lancia `prepara.py`, mette nel tema i font e Mermaid, costruisce il sito in `tmp/manuale-sito/` e lo controlla con `controlla_sito.py`. Esce non zero a un link rotto o a un controllo rosso. |
| `controlla_sito.py` | La guardia del sito (sotto). |
| `pubblica.sh` | Lancia `genera_sito.sh` e copia sito, `nginx.conf` e `robots.txt` sul VPS. Lo lancia solo la sessione che aggiorna il gateway (`docs/HOWTO.md` §5). |

## Che cosa tiene il sito sul suo host

- **Font.** Il tema ha `font: false`: Material non chiede Roboto a Google. Il manuale usa IBM Plex,
  lo stesso dell'IDE e della home. `tema/assets/sws/sws.css` nomina i file woff2. `genera_sito.sh` copia
  quei file da `sws-editor/node_modules/@fontsource` (serve `pnpm install` in `sws-editor/`), con i due
  testi OFL di `sws-editor/public/fonts`.
- **Mermaid.** Material scarica Mermaid da unpkg.com quando una pagina ha un diagramma e `mermaid` non
  esiste. `tema/main.html` dà la copia locale `assets/sws/mermaid.min.js` alle sole pagine con un
  diagramma (il file pesa 3,5 MB). `genera_sito.sh` scarica l'archivio npm **al build**, non il
  visitatore. La versione (`MERMAID_VERSIONE`) e l'integrity sha512 (`MERMAID_INTEGRITY`) sono fisse nello
  script. L'archivio resta in `tmp/manuale-cache/`: dopo il primo build non serve la rete. Nessuna copia
  va in git. La licenza MIT va nel sito (`assets/sws/mermaid-LICENSE.txt`) e in
  `third-party/manuale/mermaid.md`.
- **Piè di pagina.** `prepara.py` (`PIE_DI_PAGINA`) scrive in ogni pagina chi offre il sito e i link a
  `/privacy` e `/condizioni`. Le due pagine le serve il gateway di `sws.soligo.net`.
- **CSP.** `deploy/vps/manuale/nginx.conf` manda in `/manuale/` una Content-Security-Policy con
  `default-src 'self'`. Material mette tre piccoli script in linea in ogni pagina. Uno dei tre è diverso in `404.html`:
  gli hash sono quattro. `script-src` li ammette con il loro hash sha256, non con `'unsafe-inline'`. `style-src` tiene `'unsafe-inline'`:
  Mermaid scrive `<style>` nel suo SVG.

## La guardia

`controlla_sito.py` controlla il sito costruito:

- nessuna risorsa da un altro host in HTML e CSS (`src`, `<link rel=stylesheet|preconnect|…>`, `<base href>`,
  `href` di `<image>` e `<use>` in SVG, `url()`, `@import`); i nomi `fonts.googleapis`, `fonts.gstatic`, `unpkg`, `jsdelivr`, `cdnjs` mai;
- i link `<a href>` verso altri siti vanno bene: sono navigazione, non caricano niente;
- negli script, un nome di CDN è un errore. Ci sono due eccezioni con nome, nel bundle di Material:
  l'URL di Mermaid su unpkg (codice che non parte, perché `mermaid` esiste) e il polyfill di
  ResizeObserver (solo per browser prima del 2020; la CSP lo blocca). Sono in `JS_EXCEPTIONS`, con il motivo;
- ogni pagina ha il link a `/privacy` e a `/condizioni`;
- ogni pagina con un diagramma carica `assets/sws/mermaid.min.js`, e il file c'è;
- font e Mermaid hanno accanto il testo della loro licenza;
- l'hash di ogni script in linea è nella CSP di `nginx.conf`, e la CSP non ha altri hash.

Due posti la lanciano:

- `genera_sito.sh`, dopo ogni build: anche `pubblica.sh` e `check_manuale_sito.sh` (con podman);
- `scripts/check_manuale_privacy.sh`, in `check_static.sh`, senza podman: i test della guardia,
  l'uscita di `prepara.py`, la forma della CSP, la versione di Mermaid. Se `tmp/manuale-sito/` esiste ed è
  più recente di `scripts/manuale/`, controlla anche il sito.

## Quando la guardia diventa rossa

**Avvertenza: non aggiungere `'unsafe-inline'` a `script-src` per farla tornare verde.**

- *«script-src lacks 'sha256-…'»*: uno script in linea di Material è cambiato o è nuovo. Succede con una
  nuova immagine di mkdocs-material o con un cambio di `features` in `prepara.py`. Fai così:
  1. Lancia `python3 -I scripts/manuale/controlla_sito.py tmp/manuale-sito --hash`.
  2. Copia la riga `script-src …` nella CSP di `deploy/vps/manuale/nginx.conf`.
  3. Lancia di nuovo `./scripts/manuale/genera_sito.sh`.
- *«which no page uses»*: un hash della CSP non serve più. Toglilo da `nginx.conf`.
- *Mermaid*: per una nuova versione cambia insieme `MERMAID_VERSIONE` e `MERMAID_INTEGRITY` in
  `genera_sito.sh` (campo `dist.integrity` di `https://registry.npmjs.org/mermaid`) e la riga
  `Version pinned` di `third-party/manuale/mermaid.md`. Resta sulla 11: Material 9.5.39 chiede
  `mermaid@11`. Poi apri il capitolo 18 nel browser: 8 diagrammi, nessun errore in console.

## Provare la CSP nel browser

1. Lancia `./scripts/manuale/genera_sito.sh`.
2. Lancia nginx come sul VPS:

   ```
   podman run -d --name sws-manuale-prova -p 127.0.0.1:18081:80 \
     -v $PWD/tmp/manuale-sito:/usr/share/nginx/html/manuale:ro,Z \
     -v $PWD/deploy/vps/manuale/nginx.conf:/etc/nginx/conf.d/default.conf:ro,Z \
     docker.io/library/nginx:1.27.3-alpine
   ```

3. Apri `http://127.0.0.1:18081/manuale/18_container_e_comunicazione.html`. Guarda gli 8 diagrammi, la
   console (nessun errore CSP) e la scheda Rete (nessuna richiesta fuori da `127.0.0.1`).
4. Ferma il container: `podman rm -f sws-manuale-prova`.

Dopo un nuovo build, riavvia il container: il bind mount tiene la cartella vecchia.
