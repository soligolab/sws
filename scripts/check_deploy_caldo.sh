#!/usr/bin/env bash
# The hot deploy, between two real runtimes (13-12-2026, plan
# docs/plans/2026-12-13-quattro-semi-in-una-sessione.md, part 5).
#
# SOURCE is the IDE, TARGET is the panel. The same project goes to the panel
# with a restart, then a hot deploy changes one tag only. The guard checks:
#   1. the hot deploy does not restart the source («starting Host metrics task»
#      once in the panel log);
#   2. the `state` of an unchanged script goes on (its counter does not start
#      again from 1);
#   3. an unchanged tag keeps its value, a new tag appears;
#   4. a change that cannot go hot (the page size) is refused with 409 and
#      nothing is written;
#   5. the deploy with a restart does the opposite of 1 and 2.
set -u
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="$REPO/sws-runtime/target/debug/sws-runtime"
SCR="$REPO/tmp/check-deploy-caldo"
SRC_PORT=8581
TGT_PORT=8583
rm -rf "$SCR"; mkdir -p "$SCR"/src/{config,projects} "$SCR"/tgt/{config,projects}

start() {  # $1=dir $2=port [$3=viewer port] [$4=other flag]
  SWS_SCRIPT_SENZA_SANDBOX=1 "$BIN" --config "$SCR/$1/config" --projects-root "$SCR/$1/projects" \
    --templates-root "$REPO/examples/templates" --admin-port "$2" ${3:+--viewer-port "$3"} ${4:-} \
    > "$SCR/$1.log" 2>&1 &
  echo $!
}
SRC_PID=$(start src "$SRC_PORT" "" --senza-autenticazione); TGT_PID=$(start tgt "$TGT_PORT" "$((TGT_PORT + 1))")
trap 'kill -TERM "$SRC_PID" "$TGT_PID" 2>/dev/null' EXIT
sleep 8

S="http://localhost:$SRC_PORT/api"
T="http://localhost:$TGT_PORT/api"
ESITO=0
ok() { echo "  ✓ $1"; }
ko() { echo "  ✗ $1"; ESITO=1; }

. "$REPO/scripts/accesso_guardie.sh"
TOK=$(abbina_pannello "$TGT_PORT" "$SCR/tgt/config" capo segretissima) || ko "pairing of the target refused"
AUT=(-H "Authorization: Bearer $TOK")
for pair in "$S src" "$T tgt"; do
  set -- $pair
  curl -s "${AUT[@]}" -X POST "$1/projects" -H 'Content-Type: application/json' -d '{"name":"impianto"}' >/dev/null
  curl -s "${AUT[@]}" -X POST "$1/projects/impianto/open" >/dev/null
done

SRC_YAML="$SCR/src/projects/impianto/project.yaml"
write_project() {  # $1 = extra tags, $2 = page width
  cat > "$SRC_YAML" <<EOF
meta:
  name: impianto
  version: 0.1.0
page_layout:
  size_mode: fixed
  default_width: $2
  default_height: 480
tags:
  - { id: fisso, data_type: f64 }
  - { id: contatore, data_type: f64 }
$1
sources:
  - kind: host
    id: host1
    poll_interval_ms: 1000
    metrics: []
global_scripts:
  - id: conta
    trigger: { kind: interval, interval_s: 1 }
    code: |
      n = state.get("n", 0) + 1
      state.set("n", n)
      tags.write("contatore", n)
EOF
}
# One session for the reads, taken again after a deploy with a restart (that
# closes the sessions): a login for every read locks the account.
relogin() { RTOK=$(accedi "$TGT_PORT" capo segretissima 2>/dev/null); }
tag() {  # $1 = tag id → its value on the target
  curl -s -H "Authorization: Bearer $RTOK" "$T/tags/$1" | python3 -c "
import json,sys
try:
    v=json.load(sys.stdin).get('value')
except Exception:
    v=None
if isinstance(v,dict): v=list(v.values())[0]
print('' if v is None else v)
"
}
starts() { grep -c "starting Host metrics task" "$SCR/tgt.log"; }

CONNECT='{"url":"http://localhost:'"$TGT_PORT"'","username":"capo","password":"segretissima"}'
curl -s -o /dev/null -X POST "$S/remote/connect" -H 'Content-Type: application/json' -d "$CONNECT"

echo "=== 0. first deploy, with a restart ==="
write_project "" 800
curl -s -N -X POST "$S/remote/deploy" -H 'Content-Type: application/json' \
  -d '{"replace_users":false,"confirm_replace":true}' | tail -2 | sed 's/^/  /'
sleep 4
relogin
curl -s -o /dev/null -H "Authorization: Bearer $RTOK" \
  -X PUT "$T/tags/fisso" -H 'Content-Type: application/json' -d '{"value":42}'
sleep 1
N0=$(tag contatore); S0=$(starts)
echo "  counter: $N0, source starts: $S0, fisso: $(tag fisso)"

echo "=== 1. hot deploy: one new tag ==="
write_project "  - { id: nuovo, data_type: i32 }" 800
COD=$(curl -s -o "$SCR/preview.json" -w '%{http_code}' -X POST "$S/remote/deploy/preview" \
  -H 'Content-Type: application/json' -d '{"replace_users":false,"con_segreti":false}')
echo "  preview: HTTP $COD $(head -c 200 "$SCR/preview.json")"
grep -q '"possible":true' "$SCR/preview.json" && ok "the preview says possible" || ko "the preview does not say possible"
grep -q '"tags_added":\["nuovo"\]' "$SCR/preview.json" && ok "the preview lists the new tag" || ko "new tag not in the preview"
curl -s -N -X POST "$S/remote/deploy" -H 'Content-Type: application/json' \
  -d '{"replace_users":false,"mode":"hot"}' | sed 's/^/  /'
sleep 2
N1=$(tag contatore); S1=$(starts)
echo "  counter: $N1 (before $N0), source starts: $S1 (before $S0)"
[ "$S1" = "$S0" ] && ok "the source did not restart" || ko "the source restarted ($S0 → $S1)"
python3 -c "import sys; sys.exit(0 if float('$N1') > float('$N0') else 1)" 2>/dev/null \
  && ok "the script kept its state ($N0 → $N1)" || ko "the script started again ($N0 → $N1)"
[ "$(tag fisso)" = "42.0" ] || [ "$(tag fisso)" = "42" ] && ok "the unchanged tag kept its value" || ko "fisso is $(tag fisso), not 42"
[ -n "$(tag nuovo)" ] && ok "the new tag is there" || ko "the new tag is missing: $(curl -s -H "Authorization: Bearer $RTOK" "$T/tags/nuovo" | head -c 200)"

echo "=== 2. a new page size cannot go hot ==="
write_project "  - { id: nuovo, data_type: i32 }" 1024
curl -s -N -X POST "$S/remote/deploy" -H 'Content-Type: application/json' \
  -d '{"replace_users":false,"mode":"hot"}' | tail -1 | sed 's/^/  /' > "$SCR/refused.txt"
cat "$SCR/refused.txt"
grep -q "non possibile" "$SCR/refused.txt" && ok "refused, with the reason" || ko "not refused"
grep -q "default_width: 800" "$SCR/tgt/projects/impianto/project.yaml" \
  && ok "nothing written on the panel" || ko "the panel project changed"

echo "=== 3. deploy with a restart ==="
curl -s -N -X POST "$S/remote/deploy" -H 'Content-Type: application/json' \
  -d '{"replace_users":false,"confirm_rotation":true}' | tail -1 | sed 's/^/  /'
sleep 3
relogin
S3=$(starts); N3=$(tag contatore)
echo "  counter: $N3, source starts: $S3"
[ "$S3" -gt "$S1" ] && ok "the restart restarts the source" || ko "the source did not restart"
python3 -c "import sys; sys.exit(0 if float('$N3') < float('$N1') else 1)" 2>/dev/null \
  && ok "the restart starts the script again" || ko "the script kept its state through a restart ($N1 → $N3)"

echo
[ "$ESITO" = 0 ] && echo "=== ALL GREEN ===" || echo "=== SOME CHECKS ARE RED ==="
exit "$ESITO"
