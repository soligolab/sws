#!/usr/bin/env bash
#
# The licence guard: every third-party component SWS ships has an allowed
# licence, and THIRD-PARTY-NOTICES.txt is the one the lock files give.
#
# WHY IT EXISTS
#
# MIT, BSD, Apache and MPL ask to give the licence text to whoever receives
# the software: sws-editor/public/THIRD-PARTY-NOTICES.txt does it, in every
# copy of SWS (panel image, Tiny TY package, cloud, local IDE). A notices file
# that nobody regenerates goes stale at the first `cargo update`, and a new
# dependency under GPL would block the commercial licence of SWS without
# anybody noticing. This guard stops both, offline, in a few seconds.
#
# WHAT IT CHECKS (scripts/licenze_terze_parti.py --controlla)
#
# - Allowed everywhere: the permissive licences (MIT, Apache-2.0, BSD, ISC,
#   Zlib, Unicode, BSL-1.0, Unlicense, CDLA-Permissive-2.0…) and MPL-2.0.
# - Allowed only for assets (fonts, icons, the @fontsource npm packages):
#   OFL-1.1, CC0-1.0, CC-BY-4.0, Bitstream-Vera.
# - GPL, AGPL, LGPL and every licence not listed pass only inside an OR with
#   an allowed licence.
# - Named exception: the Realtek Wi-Fi firmware of the Tiny TY package.
# - SWS's own crates (AGPL-3.0-only OR LicenseRef-SWS-Commercial) are out.
# - The committed file is byte for byte the regenerated one: it goes red after
#   every change to Cargo.lock, pnpm-lock.yaml or third-party/. That is wanted:
#   regenerate the file in the same commit.
#
# It also runs the tests of the script and of the guard (tests/python and
# tests/shell: nothing else runs them), and checks that the image, the Tiny TY
# package and the deploy packages copy the notices file, and that the dev and
# rc builds run this guard first.
#
# Usage: ./scripts/check_licenze.sh
set -uo pipefail
cd "$(dirname "$0")/.."

status=0
red()   { printf '\033[31m%s\033[0m\n' "$1"; }
green() { printf '\033[32m%s\033[0m\n' "$1"; }

printf '\033[1mThe tests of the notices generator\033[0m\n'
if out="$(python3 -I tests/python/test_licenze_terze_parti.py 2>&1)"; then
    echo "  ✓ $(printf '%s\n' "$out" | grep -E '^Ran [0-9]+ tests' || echo 'tests passed')"
else
    printf '%s\n' "$out" | tail -30
    red "  ✗ tests/python/test_licenze_terze_parti.py failed"
    status=1
fi

echo
printf '\033[1mThe evaluator and a notices file edited by hand\033[0m\n'
if ! bash tests/shell/licenze.sh; then
    red "  ✗ tests/shell/licenze.sh failed"
    status=1
fi

echo
printf '\033[1mThe licences of the shipped components, and the notices file\033[0m\n'
python3 -I scripts/licenze_terze_parti.py --controlla
rc=$?
case $rc in
    0) ;;
    2)
        red "  ✗ the notices cannot be generated (see the line above)."
        echo "    A missing crate source or node_modules: the guard needs the crates of every"
        echo "    target and the npm packages:"
        echo "      (cd sws-runtime && cargo fetch --locked)"
        echo "      (cd sws-editor && pnpm install --frozen-lockfile)"
        echo "    Any other cause (a workspace member with another licence, a package with no"
        echo "    SPDX licence, a licence text gone): fix what the line above says."
        status=1
        ;;
    *)
        red "  ✗ a licence is not allowed, or THIRD-PARTY-NOTICES.txt is out of date (see above)."
        echo "    After a dependency change: python3 -I scripts/licenze_terze_parti.py --scrivi"
        echo "    and commit the file with the change. Rules: third-party/README.md."
        status=1
        ;;
esac

echo
printf '\033[1mThe notices travel with every copy of SWS\033[0m\n'
# The SPA carries the file in www/ (Vite copies public/ into dist/). The
# image, the Tiny TY package and the deploy packages also put it next to
# LICENSE, where somebody without a browser looks for it. The dev and rc
# builds run this guard before the legs. A script that loses one of these
# lines ships SWS without the notices, and no other check sees it.
NOTICES='sws-editor/public/THIRD-PARTY-NOTICES.txt'
# Comment lines do not count: a line commented out ships nothing. A here-string
# and not a pipe: with pipefail, grep -q closing the pipe early fails it.
code() { grep -v '^[[:space:]]*#' "$1"; }
for s in scripts/build_container.sh scripts/build_container_x86_64.sh \
         scripts/pacchetto_tiny_ty.sh scripts/build_deploy.sh; do
    if grep -qF "$NOTICES" <<<"$(code "$s")"; then
        echo "  ✓ $s copies THIRD-PARTY-NOTICES.txt"
    else
        red "  ✗ $s does not copy $NOTICES next to LICENSE"
        status=1
    fi
done
for s in scripts/build_dev.sh scripts/build_rc.sh; do
    if grep -qE '^[[:space:]]*"\$REPO/scripts/check_licenze\.sh"' <<<"$(code "$s")"; then
        echo "  ✓ $s runs this guard before the build"
    else
        red "  ✗ $s does not run scripts/check_licenze.sh before the build"
        status=1
    fi
done
if [ "$(head -c 3 "$NOTICES" | od -An -tx1 | tr -d ' \n')" = "efbbbf" ]; then
    echo "  ✓ the notices file starts with a UTF-8 BOM (browsers read the accents)"
else
    red "  ✗ $NOTICES has no UTF-8 BOM: regenerate it with --scrivi"
    status=1
fi

echo
if [ $status -eq 0 ]; then
    green "check_licenze: every licence allowed, the notices file is up to date."
else
    red "check_licenze: failed."
fi
exit $status
