#!/usr/bin/env bash
# TK-1125 OFF + tight stop vs MACD C2 / C4 at equal drawdown, launcher from the PC (pre-registration kb/task/TK-1125/macd-exit/offstop-prereg.md, Chronicle section named there).
#   bash tools/p42/tk1125/offstop_run.sh            guard, build the binary on srv from THIS tree, generate the cells, copy, start ONE systemd unit (passes wait for the engine lock)
#   DRY=1 bash tools/p42/tk1125/offstop_run.sh      guard + generate + key check + print what would run; no ssh, no build, no engine
#   BIN=<srv path> ...                              skip the build, use that binary (it must be built from a tree that passes the guard)
#   GUARD_REF=<git ref> ...                         run the guard on that ref instead of the working tree (dry check of a branch not yet landed)
#   DRY=1 P_BAR=250|100a ...                        offline dry check: skip the Chronicle read of the bar-order entry (PS-1459 § 2); a real launch ignores P_BAR
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/../../.." && pwd); cd "$ROOT"
R=/data/tk1125/retune-macd; D=$R/offstop; UNIT=tk1125-offstop; HOST=root@5.231.25.224
RJ=kb/task/TK-1125/retune/result/run-j
# the guard: the run must use the audit-fix code (branch t3/tk1125-macd-sabotage-fixes: the stop is an order with delay ml / slippage mt, the drawdown axis D in the tables)
REF=${GUARD_REF:-}
have() { if [ -n "$REF" ]; then git grep -q -e "$1" "$REF" -- "$2"; else grep -q -e "$1" "$2" 2>/dev/null; fi; }
exists() { if [ -n "$REF" ]; then git cat-file -e "$REF:$1" 2>/dev/null; else [ -s "$1" ]; fi; }
MISS=()
have "pub struct TakerFill" src/wickentry/walk.rs || MISS+=("walk::TakerFill (stop latency / slippage)")
have "_dd_lower_pct" src/wickentry/retune/combos_tables.rs || MISS+=("combos_tables drawdown axis D")
# the verifier's RETURN of 464a911f7: DdV::of called an equal drawdown «higher» (share of lower draws <= 5 %); the fixed head counts the higher draws on their own
! have "share <= 1.0 - DD_SHARE" src/wickentry/retune/combos_tables.rs || MISS+=("the DdV tie fix (464a911f7 labels an equal drawdown higher)")
# the code to run (PS-1451): the fixed head 45167a829 of t3/tk1125-macd-sabotage-fixes or its LAND successor
git merge-base --is-ancestor 45167a829 "${REF:-HEAD}" 2>/dev/null || MISS+=("45167a829 (the DdV tie fix head) not in the tree")
# amendment 6 (the C2P / C4P rows, `mr=P`, decision В-354): the peak rule P is on the branch t3/tk1125-macd-01s-exit-rule-p (head cb89a2a2b at the registration, or its LAND successor), NOT on master;
# the run needs it merged first. The engine refuses `mr=P` without it, so every guard line below is a key / column of that branch (the same lines as macd_bar_run.sh)
have "'P' => RULE_P" src/wickentry/run.rs || MISS+=("the peak rule P, key mr=P (В-354: merge t3/tk1125-macd-01s-exit-rule-p first)")
have 'mx_brk_x_silent' src/wickentry/macd.rs || MISS+=("macd.rs shape columns of PS-1455 amendment 1 (rule P)")
have 'p_brk_silent_pct' src/wickentry/retune/combos_tables.rs || MISS+=("combos_tables rule-P labels of PS-1455 amendment 1")
# PS-1459 = amendment 7 (F2, the critic's re-check 3): the run launches only after the 0.1-s reading of rule P (PS-1455 / PS-1456 / PS-1457) is recorded in the Chronicle: an entry of kind `result` whose
# title holds OFFSTOP-BAR-ORDER and whose body holds exactly one line `P-BAR: 250` or `P-BAR: 100a` (the bar of the rule-P rows, copied from the 0.1-s run's decision; text: PS-1459 § 2).
# The read is read-only (chron.py runs on srv over ssh); a failed read counts as «not recorded». The value goes to the generator, which has no default.
PBAR=""
if [ -n "${DRY:-}" ] && [ -n "${P_BAR:-}" ]; then
  PBAR=$P_BAR; BARNOTE="bar-order entry NOT read (DRY, P_BAR=$P_BAR given)"
else
  EID=$(PYTHONIOENCODING=utf-8 python "$ROOT/tools/chron.py" find OFFSTOP-BAR-ORDER --kind result -n 20 2>/dev/null | tr -d '\r' \
    | awk '$1 ~ /^L-[0-9]+$/ && index($0, "OFFSTOP-BAR-ORDER") && index($0, "исправлена") == 0 {print $1}' | head -1 || true)
  if [ -n "$EID" ]; then
    PB=$(PYTHONIOENCODING=utf-8 python "$ROOT/tools/chron.py" show "$EID" 2>/dev/null | tr -d '\r' | grep -E '^P-BAR: (250|100a)[[:space:]]*$' || true)
    [ "$(printf '%s\n' "$PB" | grep -c .)" -eq 1 ] && PBAR=$(printf '%s' "$PB" | awk '{print $2}')
  fi
  if [ -n "$PBAR" ]; then BARNOTE="bar-order entry ${EID}: P-BAR $PBAR"; else BARNOTE="bar-order entry not found, or it has no single P-BAR line"; fi
fi
[ -n "$PBAR" ] || MISS+=("the 0.1-s reading of rule P is not recorded: no Chronicle result entry titled OFFSTOP-BAR-ORDER with one line «P-BAR: 250|100a» (amendment 7 § 2: record the 0.1-s run first)")
exists tools/p42/tk1125/combos_gate.py || MISS+=("tools/p42/tk1125/combos_gate.py")
exists src/wickentry/retune/offstop_tables.rs || MISS+=("retune offstop-tables (PS-1448 amendment 1)")
exists tools/p42/tk1125/macd_pass.sh || MISS+=("tools/p42/tk1125/macd_pass.sh")
GUARD="guard on ${REF:-working tree $(git rev-parse --short=9 HEAD)}: ${#MISS[@]} missing${MISS[*]:+ - ${MISS[*]}}"
echo "$GUARD"; echo "$BARNOTE"
[ ${#MISS[@]} -eq 0 ] || [ -n "${DRY:-}" ] || { echo "REFUSED: land 45167a829 of t3/tk1125-macd-sabotage-fixes (or its LAND successor; not 464a911f7) and t3/tk1125-macd-01s-exit-rule-p (rule P, amendment 6) first, and record the 0.1-s reading (OFFSTOP-BAR-ORDER entry, amendment 7)"; exit 2; }
T="${TEMP:-/tmp}/offstop-run-$$"; mkdir -p "$T"
python "$HERE/offstop_cells.py" "$RJ/cells-j.tsv" "$T" "${PBAR:-250}"  # DRY with no recorded bar prints the counts for 250 only (the counts do not depend on the bar)
N=$(($(wc -l < "$T/H-J-p0/cells.tsv") - 1)); NV=$(wc -l < "$T/views.txt")
echo "cells: $N rows a pass x 8 passes = $((N * 8)) cell-phases; views: $NV; staged in $T"
if [ -n "${DRY:-}" ]; then
  echo "DRY: would build:  BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh $R/bin/alpha-wickentry-offstop build"
  echo "DRY: would copy:   8 pass dirs + views.txt + macd_pass.sh + offstop_srv.sh + combos_gate.py + $RJ/book.tsv -> $HOST:$D"
  echo "DRY: would start:  systemd-run --unit=$UNIT -p MemoryMax=40G -p Nice=10 /bin/bash $D/offstop_srv.sh $D <bin>"
  exit 0
fi
. "$ROOT/tools/_ssh.sh"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
if [ -z "${BIN:-}" ]; then
  BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh "$R/bin/alpha-wickentry-offstop" build
  BIN=$(ssh "${KEY[@]}" "$HOST" "readlink -f $R/bin/alpha-wickentry-offstop")
fi
ssh "${KEY[@]}" "$HOST" "test -x $BIN && ! systemctl is-active --quiet $UNIT && mkdir -p $D" || { echo "REFUSED: no binary $BIN or $UNIT already active"; exit 2; }
tar -C "$T" -cf - . | ssh "${KEY[@]}" "$HOST" "tar -C $D -xf -"
for F in "$HERE/macd_pass.sh" "$HERE/offstop_srv.sh" "$HERE/combos_gate.py"; do ssh "${KEY[@]}" "$HOST" "cat > $D/$(basename "$F")" < "$F"; done
ssh "${KEY[@]}" "$HOST" "cat > $D/run-j-book.tsv" < "$RJ/book.tsv"
ssh "${KEY[@]}" "$HOST" "systemctl reset-failed $UNIT 2>/dev/null; systemd-run --quiet --unit=$UNIT --collect -p MemoryMax=40G -p Nice=10 /bin/bash $D/offstop_srv.sh $D $BIN > /dev/null; sleep 1; systemctl is-active $UNIT; echo unit=$UNIT dir=$D bin=$BIN"
