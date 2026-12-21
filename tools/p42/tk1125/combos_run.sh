#!/usr/bin/env bash
# TK-1125 MACD + stop combos, launcher from the PC (pre-registration: kb/task/TK-1125/macd-exit.md, section «Combos»): generate the cells files, copy them to srv, start the passes as ONE systemd unit
# (each pass under /data/p42-engine.lock via macd_pass.sh; the stop rule of that script is off here: the model of the grid is another one).
#   combos_run.sh smoke '<stop tail>'            OFF + OFF-and-stop + C1 + C4 (best setting) with the stop, host H-J, phase 0 (the smoke of the pre-registration; the stop levels are NOT the grid's)
#   combos_run.sh grid grid12|'<stop tails joined by |>' [H-J|H-H ...]   the grid: per host the 4 phases (the stop tails come from the impulse-breathing record; NOT run before the critic read the pre-registration)
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../_ssh.sh"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes); HOST=root@5.231.25.224
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/../../.." && pwd)
RJ=$ROOT/kb/task/TK-1125/retune/result/run-j/cells-j.tsv
R=/data/tk1125/retune-macd; BIN=${BIN:-$R/bin/alpha-wickentry}
MODE=${1:?smoke|grid}; STOPS=${2:?stop tails, joined by | (or - for none, or grid12 for the registered 12)}; shift 2 || true
# the registered grid (pre-registration § 3, the critic's FIX 2): G in {10, 30, 60} s x X in {2, 5, 7.5, 10} %, 12 tails; the position's window (sp = 1), the wick reference (sr = w), both defaults
# amendment 1 (owner order): X in {0.1, 0.3, 0.5, 0.7, 1} % x the same G, 15 tails (mode grid2 writes to combos-grid2)
[ "$STOPS" = gridlow ] && STOPS=$(for G in 10 30 60; do for X in 0.1 0.3 0.5 0.7 1; do printf 'ihs=%s;sg=%s|' "$X" "$G"; done; done | sed 's/|$//')
[ "$STOPS" = grid12 ] && STOPS=$(for G in 10 30 60; do for X in 2 5 7.5 10; do printf 'ihs=%s;sg=%s|' "$X" "$G"; done; done | sed 's/|$//')
T="${TEMP:-/tmp}/combos-run-$$"; mkdir -p "$T"
IDS=(); UNIT=tk1125-combos-$MODE
if [ "$MODE" = smoke ]; then
  ID=smoke-H-J-p0; python "$HERE/combos_cells.py" "$RJ" H-J 0 "$T/$ID" "$STOPS" smoke; IDS+=("$ID")
else
  HOSTS=("$@"); [ ${#HOSTS[@]} -gt 0 ] || HOSTS=(H-J H-H)
  for H in "${HOSTS[@]}"; do for P in 0 250 500 750; do ID=$H-p$P; python "$HERE/combos_cells.py" "$RJ" "$H" "$P" "$T/$ID" "$STOPS"; IDS+=("$ID"); done; done
fi
D=$R/combos-$MODE; ssh "${KEY[@]}" "$HOST" "mkdir -p $D"
for ID in "${IDS[@]}"; do
  ssh "${KEY[@]}" "$HOST" "mkdir -p $D/$ID && cat > $D/$ID/cells.tsv" < "$T/$ID/cells.tsv"
  ssh "${KEY[@]}" "$HOST" "cat > $D/$ID/cellmap.tsv" < "$T/$ID/cellmap.tsv"
done
ssh "${KEY[@]}" "$HOST" "cat > $D/macd_pass.sh" < "$HERE/macd_pass.sh"
ssh "${KEY[@]}" "$HOST" "systemctl reset-failed $UNIT 2>/dev/null; NO_STOP_RULE=1 systemd-run --quiet --unit=$UNIT --collect -p MemoryMax=40G -p Nice=10 --setenv=NO_STOP_RULE=1 /bin/bash $D/macd_pass.sh $D $BIN ${IDS[*]} > /dev/null; sleep 1; systemctl is-active $UNIT; echo unit=$UNIT dir=$D"
