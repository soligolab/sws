#!/bin/sh
# Installs the LogicLab bridge of SWS on a device with LLExec. Run as root.
#   install.sh              copy the plugin and the ensure script, add the drop-in
#   install.sh --enable     after a crash loop: allow the plugin line again
#   install.sh --writes     allow SWS to write variables of the program (DATA and RETAIN);
#                           the project must also say `writes: true` in its source
#   install.sh --no-writes  read only again (the default)
#   install.sh --remove     take everything away and give LLExec its configuration back
# LLExec loads the plugin at its next start: `systemctl restart logiclab`
# stops the PLC for some seconds, so it is left to who installs.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
DIR=/data/logiclab/sws-llx
DROPIN=/etc/systemd/system/logiclab.service.d/50-sws-llx.conf
case "${1:-}" in
  --enable) rm -f "$DIR/disabled" /run/sws-llx/starts; echo "enabled: the line goes back at the next start"; exit 0 ;;
  --writes) mkdir -p "$DIR"; date '+%F %T' > "$DIR/writes"; echo "writes allowed from the next start of logiclab"; exit 0 ;;
  --no-writes) rm -f "$DIR/writes"; echo "read only from the next start of logiclab"; exit 0 ;;
  --remove)
    rm -f "$DROPIN"; systemctl daemon-reload
    CONF=$(readlink -f /data/logiclab/LLExecLinux.conf)
    sed -i 's|<!-- sws-llx-begin -->.*<!-- sws-llx-end -->||' "$CONF"
    rm -f /data/logiclab/lib/LLXPlugin_SwsBridge.so
    echo "removed; restart logiclab to unload the plugin"; exit 0 ;;
esac
# A new file and a rename: LLExec may have the old library mapped, and writing
# over a mapped library stops LLExec with SIGBUS.
install -D -m 0755 "$HERE/LLXPlugin_SwsBridge.so" /data/logiclab/lib/.LLXPlugin_SwsBridge.so.new
mv -f /data/logiclab/lib/.LLXPlugin_SwsBridge.so.new /data/logiclab/lib/LLXPlugin_SwsBridge.so
install -D -m 0755 "$HERE/llx-ensure.sh" "$DIR/llx-ensure.sh"
mkdir -p "$(dirname "$DROPIN")"
cat > "$DROPIN" <<CONF
# SWS: the LogicLab bridge (LLXPlugin_SwsBridge). install.sh --remove takes it away.
[Service]
ExecStartPre=$DIR/llx-ensure.sh
CONF
systemctl daemon-reload
echo "installed; restart logiclab to load the plugin (the PLC stops for some seconds)"
