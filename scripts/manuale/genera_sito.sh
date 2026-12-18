#!/usr/bin/env bash
# Il sito del manuale (piano manuale pubblico, M1, 12-11-2026): docs/manual → sws/tmp/manuale-sito/.
# mkdocs-material in podman, a versione fissa: niente da installare sulla macchina.
#
# Phase S1 (18-12-2026): the site loads nothing from another host. This script puts into the theme
# (tmp/manuale-lavoro/tema/assets/sws/) the files that the visitor used to get from Google and unpkg:
#   - the IBM Plex woff2 files that scripts/manuale/tema/assets/sws/sws.css names, from
#     sws-editor/node_modules (@fontsource, OFL-1.1), with their licence texts;
#   - Mermaid, downloaded here at build time and never by the visitor: pinned version, the sha512
#     integrity of the npm registry checked, the archive kept in tmp/manuale-cache/ (one download).
# After the build, scripts/manuale/controlla_sito.py checks the site: no other host, a footer with
# Privacy and Condizioni, inline scripts whose sha256 are those of the CSP in
# deploy/vps/manuale/nginx.conf. One failure and the script exits non zero: pubblica.sh stops.
#
# Uso: ./scripts/manuale/genera_sito.sh   (esce non zero se mkdocs trova un link rotto: --strict)
set -euo pipefail
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
IMMAGINE="docker.io/squidfunk/mkdocs-material:9.5.39"
LAVORO="$REPO/tmp/manuale-lavoro"
USCITA="$REPO/tmp/manuale-sito"
# Mermaid: the version and its integrity from the npm registry (https://registry.npmjs.org/mermaid,
# field dist.integrity). Material 9.5.39 asks for mermaid@11: stay on 11. To update, change the two
# lines together and third-party/manuale/mermaid.md, then try chapter 18 in a browser
# (scripts/manuale/README.md).
MERMAID_VERSIONE="11.17.2"
MERMAID_INTEGRITY="sha512-V6K3C8EBdEsPFZXSKMJe6ppQOENxuHARr9GvHX4hh47lAbhMRD9qf4oEK7LoaRQxULMa80/qt5gHO73aCleBBg=="
CACHE="$REPO/tmp/manuale-cache"
FONT_NPM="$REPO/sws-editor/node_modules/@fontsource"
FONT_LICENZE="$REPO/sws-editor/public/fonts"

python3 -I "$REPO/scripts/manuale/prepara.py" "$REPO/docs/manual" "$REPO/scripts/manuale/capitoli_pubblici.txt" "$LAVORO"
RISORSE="$LAVORO/tema/assets/sws"

# ── IBM Plex: the files that sws.css names, nothing more ────────────────────
# `|| true`: with set -e and pipefail a grep without matches would stop the script without the message below.
font=$(grep -oE 'ibm-plex-(sans|mono)-latin-[0-9]+-(normal|italic)\.woff2' "$RISORSE/sws.css" | sort -u || true)
[ -n "$font" ] || { echo "ERROR: sws.css names no IBM Plex woff2 file" >&2; exit 1; }
for f in $font; do
    famiglia="${f%%-latin-*}"
    sorgente="$FONT_NPM/$famiglia/files/$f"
    [ -f "$sorgente" ] || { echo "ERROR: $sorgente is missing: run 'pnpm install' in sws-editor/" >&2; exit 1; }
    cp "$sorgente" "$RISORSE/"
done
cp "$FONT_LICENZE/IBMPlexSans-OFL.txt" "$FONT_LICENZE/IBMPlexMono-OFL.txt" "$RISORSE/"

# ── Mermaid: downloaded at build time, integrity checked ────────────────────
integrity() {
    python3 -I -c 'import base64, hashlib, sys
print("sha512-" + base64.b64encode(hashlib.sha512(open(sys.argv[1], "rb").read()).digest()).decode())' "$1"
}
mkdir -p "$CACHE"
ARCHIVIO="$CACHE/mermaid-$MERMAID_VERSIONE.tgz"
if [ ! -f "$ARCHIVIO" ] || [ "$(integrity "$ARCHIVIO")" != "$MERMAID_INTEGRITY" ]; then
    echo "downloading mermaid $MERMAID_VERSIONE from the npm registry (once: it stays in $CACHE)"
    curl -fsSL --max-time 300 -o "$ARCHIVIO.parziale" \
        "https://registry.npmjs.org/mermaid/-/mermaid-$MERMAID_VERSIONE.tgz"
    mv "$ARCHIVIO.parziale" "$ARCHIVIO"
fi
calcolata="$(integrity "$ARCHIVIO")"
if [ "$calcolata" != "$MERMAID_INTEGRITY" ]; then
    rm -f "$ARCHIVIO"
    echo "ERROR: the archive of mermaid $MERMAID_VERSIONE does not have the expected integrity" >&2
    echo "  expected: $MERMAID_INTEGRITY" >&2
    echo "  computed: $calcolata" >&2
    exit 1
fi
# The archive is untrusted data: it goes into its own new, empty folder, and only two named
# files come out of it.
ESTRATTO="$CACHE/estratto-$MERMAID_VERSIONE"
rm -rf "$ESTRATTO" && mkdir "$ESTRATTO"
tar xzf "$ARCHIVIO" -C "$ESTRATTO" --no-same-owner --no-same-permissions \
    package/dist/mermaid.min.js package/LICENSE
cp "$ESTRATTO/package/dist/mermaid.min.js" "$RISORSE/mermaid.min.js"
cp "$ESTRATTO/package/LICENSE" "$RISORSE/mermaid-LICENSE.txt"
rm -rf "$ESTRATTO"

# ── the site ─────────────────────────────────────────────────────────────────
rm -rf "$USCITA"
SUPPRESS_BOLTDB_WARNING=1 podman run --rm --userns=keep-id -v "$LAVORO:/docs:Z" "$IMMAGINE" build --strict --quiet
mv "$LAVORO/site" "$USCITA"
echo "sito in $USCITA ($(find "$USCITA" -name '*.html' | wc -l) pagine)"
python3 -I "$REPO/scripts/manuale/controlla_sito.py" "$USCITA" --nginx "$REPO/deploy/vps/manuale/nginx.conf"
