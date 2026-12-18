#!/usr/bin/env bash
#
# The public manual (sws.soligo.net/manuale/) loads nothing from another host (phase S1, 18-12-2026).
#
# WHY IT EXISTS
#
# mkdocs-material, with its default settings, asked Google Fonts for Roboto on every page and
# downloaded Mermaid from unpkg.com on the pages with a diagram: the IP address of every visitor went
# to Google and to unpkg, without consent, while the privacy notice says that there are no other
# providers (legal review of 17-12-2026). The fix is a few lines in prepara.py and a CSP in nginx.conf:
# a line that goes away in silence brings the requests back.
#
# WHAT IT CHECKS, without podman and without building the site
#
# - the tests of scripts/manuale/controlla_sito.py (tests/python/test_manuale_controlla_sito.py);
# - the output of prepara.py, in tmp/manuale-controllo/: `font: false`, the theme override that
#   gives the local Mermaid, the footer with /privacy and /condizioni, no external image in the chapters;
# - the CSP of /manuale/ in deploy/vps/manuale/nginx.conf: default-src 'self', script-src without
#   'unsafe-inline' and 'unsafe-eval', no other host;
# - genera_sito.sh pins Mermaid with a sha512 integrity, and third-party/manuale/mermaid.md names
#   the same version;
# - the built site tmp/manuale-sito/, when it exists and is newer than scripts/manuale/:
#   the full check (no other host, footer, hashes of the inline scripts = hashes of the CSP).
#
# The full build (podman) is check_manuale_sito.sh: genera_sito.sh runs the same full check.
#
# Usage: ./scripts/check_manuale_privacy.sh
set -uo pipefail
cd "$(dirname "$0")/.."

status=0
red()    { printf '\033[31m%s\033[0m\n' "$1"; }
yellow() { printf '\033[33m%s\033[0m\n' "$1"; }
green()  { printf '\033[32m%s\033[0m\n' "$1"; }

if ! out=$(python3 -I tests/python/test_manuale_controlla_sito.py 2>&1); then
    echo "$out"; red "the tests of controlla_sito.py fail"; status=1
fi

WORK=tmp/manuale-controllo
if python3 -I scripts/manuale/prepara.py docs/manual scripts/manuale/capitoli_pubblici.txt "$WORK" >/dev/null; then
    python3 -I scripts/manuale/controlla_sito.py --configurazione "$WORK" || status=1
else
    red "prepara.py fails"; status=1
fi
rm -rf "$WORK"

python3 -I scripts/manuale/controlla_sito.py --csp deploy/vps/manuale/nginx.conf || status=1

version=$(sed -n 's/^MERMAID_VERSIONE="\([0-9.]*\)"$/\1/p' scripts/manuale/genera_sito.sh)
integrity=$(sed -n 's/^MERMAID_INTEGRITY="\(sha512-[A-Za-z0-9+/=]*\)"$/\1/p' scripts/manuale/genera_sito.sh)
if [ -z "$version" ] || [ "${#integrity}" -ne 95 ]; then
    red "genera_sito.sh: MERMAID_VERSIONE or MERMAID_INTEGRITY (sha512) is missing"; status=1
elif ! grep -q "| Version pinned | \`$version\`" third-party/manuale/mermaid.md; then
    red "third-party/manuale/mermaid.md does not name Mermaid $version, the version of genera_sito.sh"; status=1
fi

SITE=tmp/manuale-sito
if [ -d "$SITE" ]; then
    newer=$(find scripts/manuale -type f -not -path '*/__pycache__/*' -newer "$SITE/index.html" 2>/dev/null | head -3)
    if [ -n "$newer" ]; then
        yellow "the site in $SITE is older than $(echo "$newer" | tr '\n' ' '): not checked (./scripts/manuale/genera_sito.sh)"
    else
        python3 -I scripts/manuale/controlla_sito.py "$SITE" --nginx deploy/vps/manuale/nginx.conf >/dev/null || status=1
    fi
fi

if [ "$status" -eq 0 ]; then
    green "the public manual loads nothing from other hosts, and links to /privacy and /condizioni."
else
    red "the public manual could load from other hosts or lose its footer: see above."
fi
exit "$status"
