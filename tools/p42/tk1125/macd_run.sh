#!/usr/bin/env bash
# TK-1125 MACD exit, launcher from the PC (pre-registration L-1058): generate the cells files, copy them to srv, start the passes as ONE systemd unit (each pass under /data/p42-engine.lock; never killed by us).
#   macd_run.sh pilot                       OFF + the 12 pre-named cells, host H-H, phase 0 (prints no money)
#   macd_run.sh stageb [H-J|H-H ...]        stage B (live ledger): per host the 4 phases, OFF + 384 cells a pass (default both hosts)
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes); HOST=root@5.231.25.224
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/../../.." && pwd)
RJ=$ROOT/kb/task/TK-1125/retune/result/run-j/cells-j.tsv
R=/data/tk1125/retune-macd; BIN=${BIN:-$R/bin/alpha-wickentry}
MODE=${1:?pilot|stageb}; shift || true
T="${TEMP:-/tmp}/macd-run-$$"; mkdir -p "$T"
IDS=(); UNIT=tk1125-macd-$MODE
if [ "$MODE" = pilot ]; then
  ID=pilot-H-H-p0; python "$HERE/macd_cells.py" "$RJ" H-H 0 "$T/$ID" pilot; IDS+=("$ID")
else
  HOSTS=("$@"); [ ${#HOSTS[@]} -gt 0 ] || HOSTS=(H-J H-H)
  for H in "${HOSTS[@]}"; do for P in 0 250 500 750; do ID=$H-p$P; python "$HERE/macd_cells.py" "$RJ" "$H" "$P" "$T/$ID"; IDS+=("$ID"); done; done
fi
D=$R/$MODE; ssh "${KEY[@]}" "$HOST" "mkdir -p $D"
for ID in "${IDS[@]}"; do
  ssh "${KEY[@]}" "$HOST" "mkdir -p $D/$ID && cat > $D/$ID/cells.tsv" < "$T/$ID/cells.tsv"
  ssh "${KEY[@]}" "$HOST" "cat > $D/$ID/cellmap.tsv" < "$T/$ID/cellmap.tsv"
done
ssh "${KEY[@]}" "$HOST" "cat > $D/macd_pass.sh" < "$HERE/macd_pass.sh"
ssh "${KEY[@]}" "$HOST" "systemctl reset-failed $UNIT 2>/dev/null; systemd-run --quiet --unit=$UNIT --collect -p MemoryMax=40G -p Nice=10 /bin/bash $D/macd_pass.sh $D $BIN ${IDS[*]} > /dev/null; sleep 1; systemctl is-active $UNIT; echo unit=$UNIT dir=$D"
