#!/usr/bin/env bash
#
# The licence guard from the outside (17-12-2026).
#
# Three parts:
#   1. the evaluator (`--valuta`) on the expressions the plan names, and on the
#      cases that must stay red: copyleft alone, no licence, an unknown WITH,
#      an asset licence on code, the Realtek firmware under another name;
#   2. `--controlla` on a copy of the notices file with one line changed: the
#      guard must say "out of date" and exit 1. (Regenerating the file once
#      takes about 2 s, so this is the only full run here.)
#   3. the check that the build scripts ship the notices and run the guard,
#      on copies of the scripts with one line commented out.
#
# Run by scripts/check_licenze.sh. Direct use: bash tests/shell/licenze.sh
set -uo pipefail
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
SCRIPT="$REPO/scripts/licenze_terze_parti.py"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT

status=0
check() { if eval "$2"; then echo "  ✓ $1"; else echo "  ✗ $1"; status=1; fi; }
valuta() { python3 -I "$SCRIPT" --valuta "$@" > /dev/null; }

echo "Allowed:"
for expression in \
    "MIT OR GPL-3.0-only" \
    "MIT/Apache-2.0" \
    "ISC AND (Apache-2.0 OR ISC)" \
    "Apache-2.0 WITH LLVM-exception OR MIT" \
    "Apache-2.0 WITH LLVM-exception" \
    "(MIT OR Apache-2.0) AND Unicode-3.0" \
    "MPL-2.0" \
    "Unlicense" \
    "Zlib"
do
    check "$expression" "valuta '$expression'"
done
check "OFL-1.1 for an asset"   "valuta OFL-1.1 --tipo asset"
check "CC-BY-4.0 for an asset" "valuta CC-BY-4.0 --tipo asset"
check "CC0-1.0 for an asset"   "valuta CC0-1.0 --tipo asset"
check "the Realtek firmware, by name" \
    "valuta LicenseRef-Realtek-rtlwifi-firmware --tipo firmware --nome 'Realtek rtlwifi firmware'"

echo "Refused:"
for expression in \
    "GPL-3.0-only" \
    "LGPL-2.1-or-later" \
    "AGPL-3.0-only" \
    "MIT AND GPL-2.0-only" \
    "GPL-2.0-only WITH Classpath-exception-2.0" \
    "Apache-2.0 WITH Unknown-exception" \
    "SSPL-1.0" \
    "Unknown" \
    "" \
    "see LICENSE" \
    "LicenseRef-SWS-Commercial"
do
    check "${expression:-(no licence)}" "! valuta '$expression'"
done
check "OFL-1.1 for code"   "! valuta OFL-1.1"
check "CC-BY-4.0 for code" "! valuta CC-BY-4.0"
check "CC0-1.0 for code"   "! valuta CC0-1.0"
check "the Realtek licence under another name" \
    "! valuta LicenseRef-Realtek-rtlwifi-firmware --tipo firmware --nome 'Other firmware'"

echo "A notices file edited by hand:"
NOTICES="$REPO/sws-editor/public/THIRD-PARTY-NOTICES.txt"
if [ -f "$NOTICES" ]; then
    sed '0,/^    Licence: MIT$/s//    Licence: MIT (edited)/' "$NOTICES" > "$T/notices.txt"
    check "the copy differs from the committed file" "! cmp -s '$NOTICES' '$T/notices.txt'"
    python3 -I "$SCRIPT" --controlla --uscita "$T/notices.txt" > "$T/out.log" 2>&1
    rc=$?
    check "--controlla exits 1 (exit code $rc)" "[ $rc -eq 1 ]"
    check "it says the file is out of date" "grep -q 'is out of date' '$T/out.log'"
    check "it says how to regenerate"       "grep -q -- '--scrivi' '$T/out.log'"
else
    echo "  ✗ $NOTICES is missing"
    status=1
fi

# The check «the notices travel with every copy of SWS» of check_licenze.sh,
# run on a copy of the six scripts: green as they are, red when one line is
# only in a comment (a line commented out ships nothing).
echo "The scripts that ship the notices:"
travel() {
    (cd "$1" && status=0 && red() { :; } && source "$T/travel.sh" > /dev/null && exit $status)
}
sed -n '/^NOTICES=/,/^fi$/p' "$REPO/scripts/check_licenze.sh" > "$T/travel.sh"
mkdir -p "$T/repo/scripts" "$T/repo/sws-editor/public"
cp "$NOTICES" "$T/repo/sws-editor/public/"
for s in build_container.sh build_container_x86_64.sh pacchetto_tiny_ty.sh build_deploy.sh build_dev.sh build_rc.sh; do
    cp "$REPO/scripts/$s" "$T/repo/scripts/"
done
check "green on the scripts as they are" "travel '$T/repo'"
sed -i 's|^\(.*\)\("\$REPO/sws-editor/public/THIRD-PARTY-NOTICES.txt"\)|#\1\2|' "$T/repo/scripts/build_deploy.sh"
check "red when build_deploy.sh has the copy only in a comment" "! travel '$T/repo'"
cp "$REPO/scripts/build_deploy.sh" "$T/repo/scripts/"
sed -i 's|^"\$REPO/scripts/check_licenze\.sh"|# &|' "$T/repo/scripts/build_rc.sh"
check "red when build_rc.sh has the guard only in a comment" "! travel '$T/repo'"
cp "$REPO/scripts/build_rc.sh" "$T/repo/scripts/"
tail -c +4 "$NOTICES" > "$T/repo/sws-editor/public/THIRD-PARTY-NOTICES.txt"
check "red when the notices file has no BOM" "! travel '$T/repo'"

exit $status
