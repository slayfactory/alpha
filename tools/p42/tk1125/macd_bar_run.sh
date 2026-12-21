#!/usr/bin/env bash
# TK-1125 MACD on 0.1-s bars against 0.25-s bars, launcher from the PC (pre-registration kb/task/TK-1125/macd-exit/bar100-prereg.md, Chronicle section named there;
# owner: «и кажется щас макди толще сильно чем лента тиков, за счет этого медленнее. Может попробуем макди 0.1с сделать?»).
#   bash tools/p42/tk1125/macd_bar_run.sh            guard, build the binary on srv from THIS tree, generate the cells, copy, start ONE systemd unit (passes wait for the engine lock)
#   DRY=1 bash tools/p42/tk1125/macd_bar_run.sh      guard + generate + key check (every base parses in the engine's grammar, by a Python mirror of the keys) + print what would run; no ssh, no build, no engine
#   BIN=<srv path> ...                               skip the build, use that binary (it must be built from a tree that passes the guard)
#   GUARD_REF=<git ref> ...                          run the guard on that ref instead of the working tree
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/../../.." && pwd); cd "$ROOT"
R=/data/tk1125/retune-macd; D=$R/bar100; UNIT=tk1125-macd-bar100; HOST=root@5.231.25.224
RJ=kb/task/TK-1125/retune/result/run-j
# the guard: the bar key `mw` (this branch) and the audit-fix code it is built on (the stop as an order, the drawdown axis D with the verifier's tie fix)
REF=${GUARD_REF:-}
have() { if [ -n "$REF" ]; then git grep -q -e "$1" "$REF" -- "$2"; else grep -q -e "$1" "$2" 2>/dev/null; fi; }
exists() { if [ -n "$REF" ]; then git cat-file -e "$REF:$1" 2>/dev/null; else [ -s "$1" ]; fi; }
MISS=()
have '"mw" => ex.macd.bar_ms' src/wickentry/run.rs || MISS+=("the bar key mw (run.rs)")
have "'P' => RULE_P" src/wickentry/run.rs || MISS+=("the peak rule P (В-354, run.rs)")
have 'p_newhigh_pct' src/wickentry/retune/combos_tables.rs || MISS+=("combos_tables rule-P labels")
have 'p_brk_silent_pct' src/wickentry/retune/combos_tables.rs || MISS+=("combos_tables rule-P labels of PS-1455 amendment 1 (bar-free breaks, silent breaks, the readings of ours)")
have 'mx_brk_x_silent' src/wickentry/macd.rs || MISS+=("macd.rs shape columns of PS-1455 amendment 1")
have "pub struct TakerFill" src/wickentry/walk.rs || MISS+=("walk::TakerFill (cost rows c1 / c2)")
have "_dd_lower_pct" src/wickentry/retune/combos_tables.rs || MISS+=("combos_tables drawdown axis D")
! have "share <= 1.0 - DD_SHARE" src/wickentry/retune/combos_tables.rs || MISS+=("the DdV tie fix")
have 'ONLY_COINS' tools/p42/tk1125/macd_pass.sh || MISS+=("macd_pass.sh ONLY_COINS (the coin-out set)")
for F in tools/p42/tk1125/combos_gate.py tools/p42/tk1125/macd_bar_gate.py tools/p42/tk1125/macd_bar_srv.sh tools/p42/tk1125/macd_bar_cells.py; do exists "$F" || MISS+=("$F"); done
exists src/wickentry/retune/offstop_tables.rs || echo "note: retune offstop-tables is not in this tree: the row without 2026-10-23 is read after it lands (macd_bar_srv.sh prints NOT RUN, the passes are kept)"
GUARD="guard on ${REF:-working tree $(git rev-parse --short=9 HEAD)}: ${#MISS[@]} missing${MISS[*]:+ - ${MISS[*]}}"
echo "$GUARD"
[ ${#MISS[@]} -eq 0 ] || [ -n "${DRY:-}" ] || { echo "REFUSED: the tree lacks the code of the pre-registration"; exit 2; }
T="${TEMP:-/tmp}/macd-bar-run-$$"; mkdir -p "$T/main"
python "$HERE/macd_bar_cells.py" "$RJ/cells-j.tsv" "$T/main"
mv "$T/main/views.txt" "$T/views.txt"
N=$(($(wc -l < "$T/main/H-J-p0/cells.tsv") - 1)); NV=$(wc -l < "$T/views.txt")
echo "cells: $N rows a pass x 8 passes x 2 sets (main, coin-out) = $((N * 16)) cell-phases; views: $NV a set; staged in $T"
# the key check: every MACD tail of every pass, the grammar of `parse_extras` for the keys used here (mx, mr, mi, mf, ms, mg, mo, mw, ml, mt)
python - "$T/main" <<'EOF'
import csv, os, sys
root = sys.argv[1]
bad = n = 0
for p in sorted(os.listdir(root)):
    cm = os.path.join(root, p, "cellmap.tsv")
    if not os.path.isfile(cm):
        continue
    for r in csv.DictReader(open(cm, encoding="utf-8"), delimiter="\t"):
        kv = dict(x.split("=", 1) for x in r["tail"].split(";") if x)
        n += 1
        w = int(kv.get("mw", 250))
        ok = w in (100, 250) and 0 <= int(kv.get("mo", 0)) < w and int(kv.get("ml", -1)) in (-1, 100, 250) and int(kv.get("mt", 0)) in (0, 2)
        if r["role"] != "off":
            f, s, g = int(kv["mf"]), int(kv["ms"]), int(kv["mg"])
            ok = ok and 1 <= f < s <= 2000 and 1 <= g <= 2000 and kv["mr"] in ("R", "T", "P") and kv["mx"] in ("1", "2") and kv["mi"] == "0"
            ok = ok and (w, (f, s, g)) in ((250, (2, 39, 15)), (100, (2, 39, 15)), (100, (5, 98, 38))) and int(r["bar_ms"]) == w
        else:
            ok = ok and not ({"mx", "mr", "mw", "mo"} & set(kv))
        if not ok:
            bad += 1
            print("BAD KEYS", p, r["id"], r["tail"])
print("key check: %d rows, %d bad" % (n, bad))
sys.exit(1 if bad else 0)
EOF
if [ -n "${DRY:-}" ]; then
  echo "DRY: would build:  BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh $R/bin/alpha-wickentry-bar100 build"
  echo "DRY: would copy:   8 pass dirs (main/) + views.txt + macd_pass.sh + macd_bar_srv.sh + combos_gate.py + macd_bar_gate.py + $RJ/book.tsv -> $HOST:$D"
  echo "DRY: would start:  systemd-run --unit=$UNIT -p MemoryMax=40G -p Nice=10 /bin/bash $D/macd_bar_srv.sh $D <bin>"
  exit 0
fi
. "$ROOT/tools/_ssh.sh"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
if [ -z "${BIN:-}" ]; then
  BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh "$R/bin/alpha-wickentry-bar100" build
  BIN=$(ssh "${KEY[@]}" "$HOST" "readlink -f $R/bin/alpha-wickentry-bar100")
fi
ssh "${KEY[@]}" "$HOST" "test -x $BIN && ! systemctl is-active --quiet $UNIT && mkdir -p $D" || { echo "REFUSED: no binary $BIN or $UNIT already active"; exit 2; }
tar -C "$T" -cf - . | ssh "${KEY[@]}" "$HOST" "tar -C $D -xf -"
for F in "$HERE/macd_pass.sh" "$HERE/macd_bar_srv.sh" "$HERE/combos_gate.py" "$HERE/macd_bar_gate.py"; do ssh "${KEY[@]}" "$HOST" "cat > $D/$(basename "$F")" < "$F"; done
ssh "${KEY[@]}" "$HOST" "cat > $D/run-j-book.tsv" < "$RJ/book.tsv"
ssh "${KEY[@]}" "$HOST" "systemctl reset-failed $UNIT 2>/dev/null; systemd-run --quiet --unit=$UNIT --collect -p MemoryMax=40G -p Nice=10 /bin/bash $D/macd_bar_srv.sh $D $BIN > /dev/null; sleep 1; systemctl is-active $UNIT; echo unit=$UNIT dir=$D bin=$BIN"
