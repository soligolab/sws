#!/usr/bin/env bash
# L'elenco dei font (18-10-2026): una tabella, tests/fixtures/font.json, che il browser e il
# pannello LVGL leggono ognuno a modo suo. Si controlla che non si separino:
#   - ogni famiglia ha il suo @font-face in public/fonts/font.css, verso un .woff2 o un .ttf che
#     esiste, e index.html (viewer) e index-admin.html (IDE) lo richiamano;
#   - ogni font non di sistema ha il suo .ttf negli asset del viewer LVGL, e l'immagine lo porta;
#   - le licenze viaggiano con i file (17-12-2026, SIL OFL-1.1 condizioni 2 e 3): ogni font del
#     browser e del pannello ha accanto il suo testo; i testi OFL di IBM Plex escono in
#     dist/assets accanto ai woff2 con l'hash; un font con «Reserved Font Name» (DSEG) è nel
#     browser il file originale del pannello, byte per byte.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

verdi=0; rossi=0
ok() { printf '  \033[32m✓\033[0m %s\n' "$1"; verdi=$((verdi+1)); }
no() { printf '  \033[31m✗\033[0m %s\n' "$1"; rossi=$((rossi+1)); }
printf '\033[1m── check_font ──\033[0m\n'

P=sws-editor/public/fonts
L=sws-runtime/crates/sws-lvgl-viewer/assets/fonts

if out="$(python3 - <<'PY'
import json, os, re, sys
fx = json.load(open("tests/fixtures/font.json"))
html = open("sws-editor/public/fonts/font.css").read()
for pagina in ("sws-editor/index.html", "sws-editor/index-admin.html"):
    if '<link rel="stylesheet" href="/fonts/font.css" />' not in open(pagina).read():
        print(f"{pagina} non richiama /fonts/font.css: lì i font dell'elenco non si vedono")
        sys.exit(1)
# Indirizzi relativi al file (29-10-2026): la pagina operatore si serve anche sotto
# `/screen/<pannello>/` (`/schermo/<pannello>/` prima della fase D8), e un `/fonts/` assoluto prenderebbe i font del cloud.
# Un woff2, oppure il ttf originale del pannello (i DSEG: la licenza riserva il nome).
facce = set((fam, nome, peso) for fam, nome, est, fmt, peso in re.findall(
    r'@font-face \{ font-family: "([^"]+)"; src: url\("\./([^"/]+)\.(woff2|ttf)"\) format\("(woff2|truetype)"\); font-weight: (normal|bold);', html)
    if (est, fmt) in (("woff2", "woff2"), ("ttf", "truetype")))
if "/fonts/" in html:
    print("font.css ha ancora un indirizzo assoluto /fonts/: sotto un prefisso i font arriverebbero da un'altra parte")
    sys.exit(1)
problemi = []
attese = set()
for f in fx["famiglie"]:
    # Senza grassetto, il bold è il regolare: il browser non lo sintetizza.
    for peso, nome in (("normal", f["file"]["regolare"]), ("bold", f["file"]["grassetto"] or f["file"]["regolare"])):
        attese.add((f["css"], nome, peso))
        if not any(os.path.exists(f"sws-editor/public/fonts/{nome}.{e}") for e in ("woff2", "ttf")):
            problemi.append(f"manca sws-editor/public/fonts/{nome}.woff2 (o .ttf)")
        if not f["sistema"] and not os.path.exists(f"sws-runtime/crates/sws-lvgl-viewer/assets/fonts/{nome}.ttf"):
            problemi.append(f"manca sws-runtime/crates/sws-lvgl-viewer/assets/fonts/{nome}.ttf")
for x in sorted(attese - facce):
    problemi.append(f"font.css non ha il @font-face di {x}")
for x in sorted(facce - attese):
    problemi.append(f"font.css ha un @font-face che la fixture non conosce: {x}")
for a in fx["alias"].values():
    if a not in {f["id"] for f in fx["famiglie"]}:
        problemi.append(f"alias verso una famiglia che non c'è: {a}")
print("\n".join(problemi))
sys.exit(1 if problemi else 0)
PY
)"; then ok "fixture, font.css (richiamato da viewer e IDE), file del browser e .ttf del pannello coincidono"
else no "l'elenco dei font non torna:"; printf '%s\n' "$out" | sed 's/^/      /'; fi

# Ogni font ha accanto il suo testo di licenza, nel browser e sul pannello. Un font nuovo senza
# una riga in LICENZE è rosso: prima si decide quale testo lo accompagna.
if out="$(python3 - <<'PY'
import os, sys
LICENZE = {"DejaVu": "DejaVu-LICENSE.txt", "DSEG": "DSEG-LICENSE.txt",
           "DotGothic16": "DotGothic16-OFL.txt", "NotoEmoji": "NotoEmoji-OFL.txt"}
problemi = []
for cartella in ("sws-editor/public/fonts", "sws-runtime/crates/sws-lvgl-viewer/assets/fonts"):
    for font in sorted(os.listdir(cartella)):
        if not font.endswith((".woff2", ".woff", ".ttf", ".otf")):
            continue
        testo = next((t for p, t in LICENZE.items() if font.startswith(p)), None)
        if testo is None:
            problemi.append(f"{cartella}/{font}: font senza una licenza nota (aggiungila in check_font.sh)")
        elif not os.path.isfile(f"{cartella}/{testo}") or os.path.getsize(f"{cartella}/{testo}") == 0:
            problemi.append(f"{cartella}/{font}: manca accanto {testo}")
print("\n".join(problemi))
sys.exit(1 if problemi else 0)
PY
)"; then ok "ogni font del browser e del pannello ha accanto la sua licenza"
else no "font senza la sua licenza:"; printf '%s\n' "$out" | sed 's/^/      /'; fi

for f in "$P/DejaVu-LICENSE.txt" "$P/DSEG-LICENSE.txt" "$P/DotGothic16-OFL.txt" "$P/NotoEmoji-OFL.txt" \
         "$L/DSEG-LICENSE.txt" "$L/DotGothic16-OFL.txt" "$L/NotoEmoji-OFL.txt"; do
  [ -s "$f" ] && ok "licenza: $f" || no "manca la licenza $f"
done

# Un font con «with Reserved Font Name» nel suo testo (DSEG): una copia ridotta o convertita è
# una Modified Version e non può portare quel nome. Nel browser va il file del pannello, uguale.
riservati=0
for testo in "$P"/*.txt; do
  grep -q 'with Reserved Font Name' "$testo" || continue
  prefisso="$(basename "$testo")"; prefisso="${prefisso%%-*}"
  for font in "$P/$prefisso"*; do
    case "$font" in *.txt) continue ;; esac
    riservati=$((riservati+1))
    nome="$(basename "$font")"
    if [ -f "$L/$nome" ] && cmp -s "$font" "$L/$nome"; then
      ok "nome riservato, file originale: $nome uguale fra browser e pannello"
    else
      no "$font ha un nome riservato ($(basename "$testo")): deve essere uguale byte per byte a $L/$nome"
    fi
  done
done
[ "$riservati" -gt 0 ] || no "nessun font con nome riservato trovato: i DSEG dovrebbero esserci (controllo rotto?)"

# IBM Plex (IDE e pagina iniziale): i woff2 escono in dist/assets con l'hash. I due testi OFL
# stanno in public/fonts, e il plugin di vite.config.ts li mette anche in dist/assets.
for nome in IBMPlexSans-OFL.txt IBMPlexMono-OFL.txt; do
  if [ -s "$P/$nome" ] && grep -q 'SIL Open Font License, Version 1.1' "$P/$nome"; then ok "licenza: $P/$nome"
  else no "manca la licenza OFL $P/$nome"; fi
  if grep -q "\"$nome\"" sws-editor/vite.config.ts; then ok "vite.config.ts mette $nome in dist/assets"
  else no "sws-editor/vite.config.ts non mette $nome in dist/assets"; fi
done
for pacchetto in sans mono; do
  sorgente="sws-editor/node_modules/@fontsource/ibm-plex-$pacchetto/LICENSE"
  [ -f "$sorgente" ] || continue
  nome="IBMPlex${pacchetto^}-OFL.txt"
  if cmp -s "$sorgente" "$P/$nome"; then ok "$nome uguale alla LICENSE del pacchetto npm"
  else no "$P/$nome diverso da $sorgente: dopo un aggiornamento di @fontsource ricopialo"; fi
done
# In dist/assets i testi hanno l'hash nel nome come ogni altro file: il runtime dice al browser
# di tenere /assets/ per un anno (sws-web cache.rs), e un nome fisso terrebbe un testo vecchio.
if grep -q 'fileName: `assets/' sws-editor/vite.config.ts; then
  no "vite.config.ts mette un file in dist/assets con un nome fisso (fileName): usa name, Vite aggiunge l'hash"
fi
if [ -d sws-editor/dist/assets ]; then
  for pacchetto in sans mono; do
    nome="IBMPlex${pacchetto^}-OFL"
    plex="$(find sws-editor/dist/assets -maxdepth 1 -name "ibm-plex-$pacchetto-*.woff2" | wc -l)"
    [ "$plex" -gt 0 ] || continue
    if [ -e "sws-editor/dist/assets/$nome.txt" ]; then
      no "dist/assets/$nome.txt ha un nome fisso: con la cache di un anno resta vecchio (rifai pnpm build)"
    fi
    testi=(sws-editor/dist/assets/"$nome"-*.txt)
    if [ -f "${testi[0]}" ] && cmp -s "${testi[0]}" "$P/$nome.txt"; then
      ok "dist/assets: i $plex woff2 ibm-plex-$pacchetto hanno accanto $(basename "${testi[0]}")"
    else
      no "dist/assets ha $plex woff2 ibm-plex-$pacchetto senza $nome-<hash>.txt uguale a $P/$nome.txt (rifai pnpm build)"
    fi
  done
fi

for s in scripts/build_container.sh scripts/build_container_x86_64.sh scripts/pacchetto_tiny_ty.sh; do
  if grep -q 'DSEG\*\.ttf' "$s" && grep -q 'DotGothic16-Regular\.ttf' "$s" && grep -qi 'fonts"\{0,1\}/\*\.txt' "$s"; then
    ok "$s porta i font dell'elenco con le loro licenze"
  else
    no "$s non copia DSEG, DotGothic16 e i testi *.txt delle licenze"
  fi
done

echo
[ "$rossi" -eq 0 ] && { printf '\033[32mFont: tutto verde (%d).\033[0m\n' "$verdi"; exit 0; }
printf '\033[31mFont: %d rossi.\033[0m\n' "$rossi"; exit 1
