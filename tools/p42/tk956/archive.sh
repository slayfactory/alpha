#!/bin/bash
# TK-956: move finished trimmed CHFT stores (pass 1 / ext2 output) from srv to the Storage Box; srv keeps only the working set.
#   systemd-run --unit tk956-arch -p CPUQuota=50% -p Nice=15 bash /data/tk956/code/tk956/archive.sh
# store/<sym>/<day>.t956 -> box:alpha/tk956/store/  once walls.py has the coin-day in walls/days.jsonl (no "err");
# setstore/... -> box:alpha/tk956/setstore/         once pipe.log has «step 2 fires» (apply.py done).
# Each batch: rclone copy (--files-from) -> rclone check --one-way (size + hash) -> delete only the matched files on srv.
# Ends when tk956-ext, tk956-walls, tk956-ext2, tk956-pipe are all inactive and nothing is left to move.
set -uo pipefail
R=/data/tk956
P=/data/tk943/venv/bin/python
RC="rclone --config /etc/rclone/box.conf"
LOG=$R/arch.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
move() {  # $1 local root, $2 box path, $3 list file (paths relative to $1)
    local n; n=$(wc -l < "$3"); [ "$n" -gt 0 ] || return 0
    $RC copy "$1" "box:$2" --files-from "$3" --transfers 4 --log-level ERROR >> $LOG 2>&1 || { say "copy FAIL $2"; return 1; }
    $RC check "$1" "box:$2" --files-from "$3" --one-way --match "$3.ok" --log-level ERROR >> $LOG 2>&1
    local ok; ok=$(wc -l < "$3.ok")
    (cd "$1" && xargs -d '\n' rm -f < "$3.ok")
    say "$2: $ok / $n moved ($(du -s --block-size=1M $1 | cut -f1) MB left on srv, free $(df --output=avail -BG /data | tail -1))"
}
any_active() { for u in tk956-ext tk956-walls tk956-ext2 tk956-pipe; do systemctl is-active --quiet $u && return 0; done; return 1; }
say "start"
while true; do
    active=0; any_active && active=1
    $P - > $R/arch.store.lst <<'PY'
import json, os
R = "/data/tk956"
for d in map(json.loads, open(f"{R}/walls/days.jsonl")):
    if "err" in d:
        continue
    p = f"{d['sym']}/{d['day']}.t956"
    if os.path.exists(f"{R}/store/{p}"):
        print(p)
PY
    move $R/store alpha/tk956/store $R/arch.store.lst
    if grep -q "step 2 fires" $R/pipe.log 2>/dev/null && [ -d $R/setstore ]; then
        (cd $R/setstore && find . -name '*.t956' -printf '%P\n') > $R/arch.set.lst
        move $R/setstore alpha/tk956/setstore $R/arch.set.lst
    fi
    [ $active -eq 1 ] || { say "done"; break; }
    sleep 600
done
