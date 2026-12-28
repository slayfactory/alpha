#!/usr/bin/env bash
# Glue: TK-1125 H-620 / H-622 (`kb/task/TK-1125/exits-v4.md`), from the PC: makes `alpha-look` of this checkout in srv's memory disk
# (the root disk was full on 27.12), runs `assembly --exits` in a unit of its own at nice and brings the tables back. Computes nothing
# itself. usage: bash tools/p42/tk1125/exits-v4/run.sh make | start <ranges file on srv> <name> <flight> [reader flags] | fetch <name>
# (`--no-levers` = the exits' tables alone; `--few-lever-draws` = levers without their random control; one thread a unit)
set -euo pipefail
cd "$(dirname "$0")/../../../.."
. tools/_ssh.sh
H=root@5.231.25.224; W=/tmp/tk1125-exitsv4
FILES="exit-months.tsv falls-exit.tsv exits.tsv exit-picks.txt falls.tsv levers.tsv lever-picks.txt gone.tsv gone-lots.tsv gone-picks.txt together.tsv months.tsv falls-together.tsv run.log"
case "${1:?make | start | fetch}" in
  make)
    # made on Sofia by the queue's script (srv is loaded by engine passes), installed into srv's memory disk
    BUILD_ON=auto BIN_NAME=alpha-look bash tools/p42/build-srv.sh $W/alpha-look build ;;
  start)
    RANGES="${2:?ranges file on srv}"; NAME="${3:?name}"; F="${4:?flight}"; EXTRA="${5:-}"
    ssh "${SSH_ID[@]}" "$H" "mkdir -p $W/$NAME && rm -f $W/$NAME/run.log && cp -L $W/alpha-look $W/$NAME/alpha-look &&
      systemd-run --unit=tk1125-exitsv4-$NAME --collect -p Nice=10 -p MemoryMax=16G -p CPUQuota=100% \
        -p StandardOutput=file:$W/$NAME/run.log -p StandardError=file:$W/$NAME/run.log \
        $W/$NAME/alpha-look assembly \$(cat $RANGES) --exits --flights $F $EXTRA --threads 1 --out $W/$NAME" ;;
  fetch)
    NAME="${2:?name}"; mkdir -p "kb/task/TK-1125/exits-v4/$NAME"
    for f in $FILES; do scp -q "${SSH_ID[@]}" "$H:$W/$NAME/$f" "kb/task/TK-1125/exits-v4/$NAME/" 2>/dev/null || echo "no $f"; done
    ls -l "kb/task/TK-1125/exits-v4/$NAME" ;;
  *) echo "make | start | fetch"; exit 2 ;;
esac
