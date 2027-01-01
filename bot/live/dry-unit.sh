#!/bin/sh
# The long dry run on srv: `sh bot/live/dry-unit.sh <built alpha-bot-live>`. Stops nothing: `systemctl stop tk1129-dry` first.
set -e
D=/root/tk1129-dry
mkdir -p "$D"
install -m 755 "$1" "$D/alpha-bot-live"
cat > "$D/stopped.sh" <<'END'
#!/bin/sh
# Every stop of the unit, a restart after a failure included, is a line of the day's events.
cd /root/tk1129-dry
printf '%s\tunit stopped\t%s, %s %s\n' "$(date +%s%N)" "$SERVICE_RESULT" "$EXIT_CODE" "$EXIT_STATUS" >> "events-$(date -u +%F).log"
END
# CPUWeight: ten times a build's share, so that a full host does not starve the feed.
systemd-run --collect --unit=tk1129-dry -p MemoryMax=4G -p CPUWeight=1000 -p Restart=on-failure -p RestartSec=5 \
    -p StartLimitIntervalSec=0 -p ExecStopPost="/bin/sh $D/stopped.sh" -p WorkingDirectory="$D" \
    -p StandardOutput=append:"$D/run.log" -p StandardError=append:"$D/run.log" \
    "$D/alpha-bot-live" run --dir "$D" --conns 2
