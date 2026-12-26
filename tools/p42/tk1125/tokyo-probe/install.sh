#!/bin/bash
# TK-1125, В-378: runs as root on the probe machine, beside `alpha`, `clock.sh`, `pool.json`. Sets the clock to Google's time server and starts
# three units: <UNIT>-rec (recorder), <UNIT>-way (the request lines), <UNIT>-clock (offset once a minute, disk guard).
# The units stop by themselves STOP_AFTER_S (71 h) after the first install, the machine's own end being 72 h.
# DRY=1 (the dry run on another machine): the clock's settings are not touched, the units are transient (/run), capped to 3 cores together,
# and nothing is enabled. PROBE_ARGS: extra arguments of `collect probe`.
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
UNIT="${UNIT:-tk1125-tokyo}"
DRY="${DRY:-}"
chmod 755 "$DIR/alpha" "$DIR/lib/ld-linux-x86-64.so.2"
# The binary runs on the loader and libc shipped beside it (setup.sh).
ALPHA="$DIR/lib/ld-linux-x86-64.so.2 --library-path $DIR/lib $DIR/alpha"
$ALPHA --help >/dev/null
if [ -z "$DRY" ]; then
  command -v chronyc >/dev/null || { apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq chrony; }
  printf 'server metadata.google.internal iburst\ndriftfile /var/lib/chrony/chrony.drift\nmakestep 1 3\nrtcsync\n' > /etc/chrony/chrony.conf
  systemctl restart chrony
  chronyc waitsync 30 0.001 >/dev/null || { echo "clock not in step"; chronyc tracking; exit 1; }
  chown -R "${SUDO_USER:-probe}" "$DIR"
  UNITDIR=/etc/systemd/system; WHO="User=${SUDO_USER:-probe}"
else
  UNITDIR=/run/systemd/system; WHO=""
fi
[ -s "$DIR/stop-at" ] || echo $(($(date +%s) + ${STOP_AFTER_S:-255600})) > "$DIR/stop-at"
unit() { # name, cpu cap for a dry run, extra lines, command
  { printf '[Unit]\nDescription=TK-1125 %s\nAfter=network-online.target chrony.service\nWants=network-online.target\n' "$1"
    printf '[Service]\n%s\nRestart=on-failure\nRestartSec=10\nLimitNOFILE=65536\n' "$3"
    [ -n "$DRY" ] && printf 'CPUQuota=%s\n' "$2"
    printf 'ExecStart=%s\n[Install]\nWantedBy=multi-user.target\n' "$4"
  } > "$UNITDIR/$UNIT-$1.service"
}
unit rec 200% "$WHO" "$ALPHA collect run --exchange binance --root $DIR/data --health $DIR/health.json --kinds book,trade --lanes 1 --reactor --worker-inline --reactor-window-us 5000 --rx-stamp kernel --no-pong-only-degrade --no-backfill --pool-file $DIR/pool.json"
unit way 80% "$WHO" "$ALPHA collect probe --out $DIR/probe --pool-file $DIR/pool.json ${PROBE_ARGS:-}"
unit clock 10% "" "/bin/bash $DIR/clock.sh $DIR $UNIT-rec.service $UNIT-way.service $UNIT-clock.service"
systemctl daemon-reload
[ -z "$DRY" ] && systemctl enable -q "$UNIT-rec" "$UNIT-way" "$UNIT-clock"
systemctl restart "$UNIT-rec" "$UNIT-way" "$UNIT-clock"
sleep 20
systemctl is-active "$UNIT-rec" "$UNIT-way" "$UNIT-clock" || true
tail -n 12 "$DIR/probe/probe-events.jsonl" || true
wc -l "$DIR/probe/probe.tsv" || true
