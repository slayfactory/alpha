#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/room-left.md`, srv: the stored lots' tables and order lists out of the box, the sent-orders
# tables of 4 ms written again by the reader (`--sends`, as `robot-room/run.sh`: those were in memory and are gone). No engine pass.
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-rl
BOX="rclone --config /etc/rclone/box.conf"
DSET=/tmp/tk1125-dset; DD=$W/dd; T=$W/tables
TICKS=/data/p42-tk599/tick-store; DAY=/dev/shm/tk1125-day29
ND=/data/tk1125/newdays
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH
export CARGO_INCREMENTAL=0 HOME=/root CARGO_TARGET_DIR=$W/tgt
(cd $W/src && nice -n 10 cargo build --release -p alpha-looks -j 4 2>&1 | tail -2)
mkdir -p $DD $T
$BOX copy box:offload-srv-2026-12-30/tk1125-double-days-tables/ $T/
(cd $T && sha256sum -c --quiet SHA256SUMS)
$BOX cat box:offload-srv-2026-12-30/tk1125-double-days-lots.tar.zst | tar -I zstd -xf - -C $DD --wildcards '*/v/sn/p*/blow-orders.tsv'

one() { # <range dir> <from> <to> <work dir of sn/> <tick store> [minute bars, else the full history's]
  nice -n 10 $W/tgt/release/alpha-look assembly --range $1 $2 $3 $4 0 0 0 --sends --stick-cells 4:8504:8704 --tape $5 ${6:+--bars $6} --threads 4 --out $T \
    > $W/sends-$2.log 2>&1 || { tail -20 $W/sends-$2.log; exit 1; }
  grep -E '^sends' $W/sends-$2.log
}
one $ND/2026-02-01_2026-07-31 2026-02-01 2026-07-31 $DSET/fj/v $TICKS
one $ND/2026-10-01_2026-12-18-warm 2026-10-01 2026-12-18 $DSET/oct/v $TICKS
one /data/tk1125/augsep 2026-08-01 2026-09-30 $DD/as/v $TICKS
one $DAY/range 2026-12-19 2026-12-29 $DD/dec/v $DAY/store $DAY/m42
du -sh $W
echo TABLES-OK
