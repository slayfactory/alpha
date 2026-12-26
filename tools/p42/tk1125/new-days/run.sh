#!/bin/bash
# The honest look as one command (TK-1125; rule `kb/task/TK-1125/new-days-freeze.md`, page `new-days-ready.md`).
# usage: tools/p42/tk1125/new-days/run.sh <from> <to>        (UTC days, both inclusive)
# 0. the lock on dates (lock.sh); 1. for a range outside the seen days, the gate of § 2 first: the same chain on the seen days gives
# 1 000.70 $, 406 trades, fall 52.4 $ on the fine step; 2. the chain and the counts of § 5 ($ not joined; each may stop), the counts and
# the coin list committed and pushed; 3. the words of § 3, pushed at once, the full set, the rows of § 4. Read once.
# Tables -> kb/task/TK-1125/new-days-run/<from>_<to>[-warm]/. Seen days only: BOOK=warm reads them by the warm books (WARM_MIN, 90);
# outside them the books are warm and nothing else is taken.
set -euo pipefail
[ $# -eq 2 ] || { echo "usage: run.sh <from> <to>"; exit 2; }
FROM=$1; TO=$2
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/../../../.." && pwd); cd "$ROOT"
. "$HERE/lock.sh"
newdays_lock "$FROM" "$TO" || exit 1
. "$ROOT/tools/_ssh.sh"
HOST=root@5.231.25.224; P=/data/tk1125/newdays
remote() { ssh "${SSH_ID[@]}" -o BatchMode=yes -o ConnectTimeout=15 -o ServerAliveInterval=30 "$HOST" "$@"; }
# the share of prints outside the vendor's best bid and ask on the seen days (counts.tsv of the rehearsal): § 5 (5) stops over twice it
OUTSIDE_SEEN=$(cat "$HERE/seen-outside.txt" 2>/dev/null || true)
remote "mkdir -p $P"
for f in srv.sh coverage.sh ctx_db.py read_share.py; do remote "cat > $P/$f" < "$HERE/$f"; done
remote "test -x $P/alpha-wickentry" || { echo "no reader binary: BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh $P/alpha-wickentry"; exit 1; }

# where a range lands on srv and in the repository
tag() { # <from> <to>
  if [[ $1 < $SEEN_FROM || $2 > $SEEN_TO ]] || [ "${BOOK:-usual}" = usual ]; then echo "$1_$2"; else echo "$1_$2-warm$([ "${WARM_MIN:-90}" = 90 ] || echo "${WARM_MIN}")"; fi
}
stage() { # <from> <to> <build|read>
  local unit=tk1125-newdays-$(tag "$1" "$2")-$3 log=$P/$(tag "$1" "$2")-$3.log
  remote "systemd-run --unit=$unit --collect -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env -p StandardOutput=truncate:$log -p StandardError=inherit ${OUTSIDE_SEEN:+-E OUTSIDE_SEEN=$OUTSIDE_SEEN} ${BOOK:+-E BOOK=$BOOK} ${WARM_MIN:+-E WARM_MIN=$WARM_MIN} ${SCRATCH:+-E SCRATCH=$SCRATCH} bash $P/srv.sh $1 $2 $3"
  local said=
  until grep -q '^DONE ' <<< "$said"; do said=$(bash "$ROOT/tools/srv-wait.sh" "unit:$unit" 180 || true); done
  remote "tail -n 40 $log"
  said=$(remote "tail -n 1 $log")
  [ "$said" = DONE ] || remote "grep -q '^STOP' $log" || { echo "stage $3 of $1 .. $2 failed: $log on srv"; exit 1; }
}
fetch() { # <from> <to> <remote file under the range> ...
  local t; t=$(tag "$1" "$2"); shift 2
  local dir=kb/task/TK-1125/new-days-run/$t src=$P/$t f
  mkdir -p "$dir"
  for f in "$@"; do
    mkdir -p "$dir/$(dirname "$f")"
    if remote "test -f $src/$f"; then remote "cat $src/$f" > "$dir/$f"; fi
  done
}
# the fine-step row of the live cell, all sides: $ to the cent, whole trades, fall to 0.1 $
gate_row() {
  awk -F'\t' 'NR==1{for(i=1;i<=NF;i++)h[$i]=i; next} $h["cell"]==1504 && $h["set"]=="fine" && $h["side"]=="all"{printf "%.2f %d %.1f\n", $h["usd"], int($h["trades"]), $h["dd"]}' "$1"
}
look() { # <from> <to>
  stage "$1" "$2" build
  local dir=kb/task/TK-1125/new-days-run/$(tag "$1" "$2")
  rm -f "$dir/counts/counts.tsv"
  fetch "$1" "$2" coverage/coverage.tsv coverage/missing.tsv coverage/engine-missing.tsv list/symbols.txt counts/counts.tsv warm.tsv wall.tsv
  if ! grep -q '^engine_read_verdict.pass' "$dir/coverage/coverage.tsv" || [ ! -s "$dir/counts/counts.tsv" ] || grep -q 'STOP' "$dir/counts/counts.tsv"; then
    echo "STOPPED by a count of § 5: the days stay unread ($dir)"; exit 1
  fi
}
join_money() { # <from> <to>
  stage "$1" "$2" read
  fetch "$1" "$2" read/words.tsv read/full.tsv read/pairs.tsv read/rows.tsv read/lots.tsv one-clock-live/full.tsv one-clock-live/pairs.tsv one-clock/words.tsv one-clock/rows.tsv mended/full.tsv mended/pairs.tsv wall.tsv
}

if [[ $FROM < $SEEN_FROM || $TO > $SEEN_TO ]]; then
  [ -n "$OUTSIDE_SEEN" ] || { echo "STOPPED: no seen-outside.txt, the bound of § 5 (5) is not known"; exit 1; }
  dir=kb/task/TK-1125/new-days-run/$(tag "$FROM" "$TO")
  [ ! -s "$dir/read/words.tsv" ] || { echo "REFUSED: the words of $FROM .. $TO were read once ($dir)"; exit 1; }
  (unset BOOK WARM_MIN; look "$SEEN_FROM" "$SEEN_TO"; join_money "$SEEN_FROM" "$SEEN_TO")
  got=$(gate_row "kb/task/TK-1125/new-days-run/${SEEN_FROM}_$SEEN_TO/read/full.tsv")
  [ "$got" = "1000.70 406 52.4" ] || { echo "STOPPED by § 5 (1): the gate of § 2 fails: '$got' is not '1000.70 406 52.4'"; exit 1; }
  remote "echo '$FROM $TO' > $P/open.ok"
  look "$FROM" "$TO"
  # § 1: the counts are pushed before $ is joined
  git add "$dir"
  git commit -qm "TK-1125: new days $FROM .. $TO - the counts of § 5 and the coin list, before \$ is joined"
  git push -q origin HEAD
  remote "git_head=$(git rev-parse HEAD); echo \$git_head > $P/$(tag "$FROM" "$TO")/counts.pushed"
  # the words are read once: they are fetched and pushed even when a row of § 4 after them dies
  died=
  if ! (join_money "$FROM" "$TO"); then fetch "$FROM" "$TO" read/words.tsv; died=1; fi
  git add "$dir"
  git diff --cached --quiet || git commit -qm "TK-1125: new days $FROM .. $TO - the words, read once"
  git push -q origin HEAD
  [ -z "$died" ] || { echo "the read stage failed; the words, if they were read, are pushed; the rows of § 4 left need hand work"; exit 1; }
else
  look "$FROM" "$TO"
  join_money "$FROM" "$TO"
fi
dir=kb/task/TK-1125/new-days-run/$(tag "$FROM" "$TO")
[ "$FROM $TO" != "$SEEN_FROM $SEEN_TO" ] || echo "gate of § 2 (1000.70 406 52.4): $(gate_row "$dir/read/full.tsv")"
echo "--- words ($dir/read/words.tsv)"; cat "$dir/read/words.tsv"
echo "--- full set, live cell ($dir/read/full.tsv)"; awk -F'\t' 'NR==1||$1==1504' "$dir/read/full.tsv"
echo DONE
