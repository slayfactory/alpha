# Glue: TK-1125 print by print (`kb/task/TK-1125/print-by-print.md`), the variables of one range of one mode on srv.
# Sourced after `MODE R`: MODE = twin (the present cells, `br=w`) or p (the same without it); R = fj | oct | as | dec.
export LC_ALL=C
MODE=${MODE:?twin|p}
W=/data/tk1125/print-by-print/$MODE; A=/data/tk1125/all-coins; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
ENGINE=${ENGINE:-/tmp/tk1125-br/bin-engine/alpha-wickentry}; DAY=/dev/shm/tk1125-day29; AS=/data/tk1125/augsep; H=/tmp/tk1125-po
ROWS_LOOK=/dev/shm/tk1125-rows/bin/alpha-look; DD_LOOK=/dev/shm/tk1125-dd/tgt/release/alpha-look
TEMPLATE=/data/tk1125/newdays/2026-10-01_2026-12-18-warm/run
GRIDS="0 500 250 750"
block() {
  R=$1
  case $R in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31; TICKS=/data/p42-tk599/tick-store
      BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31
      CELLSDIR=$N/run; LIST=/tmp/tk1125-dset/fj-L2.tsv; BOOKS=/tmp/tk1125-dset/fj/books-read; STORED=/tmp/tk1125-dset/fj/pass2
      LOOK=$ROWS_LOOK; OWN=$ROWS_LOOK; WALK=$NEW; QWALK=/tmp/tk1125-site/bin/alpha-wickentry; TAPE=; CHARGE=$H/fj/new4/sn; SINCE=0; QSTOP=3,4,6,8,106,108,112,116 ;;
    oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18; TICKS=/data/p42-tk599/tick-store
      BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
      CELLSDIR=$N/run; LIST=/tmp/tk1125-dset/oct-L2.tsv; BOOKS=/tmp/tk1125-dset/oct/books-read; STORED=/tmp/tk1125-dset/oct/pass2
      LOOK=$ROWS_LOOK; OWN=$ROWS_LOOK; WALK=$NEW; QWALK=/tmp/tk1125-site/bin/alpha-wickentry; TAPE=; CHARGE=$H/oct/new4/sn; SINCE=0; QSTOP=3,4,6,8,106,108,112,116 ;;
    as) N=$AS; FROM=2026-08-01; TO=2026-09-30; TICKS=/data/p42-tk599/tick-store
      BLOCKS=2026-08:2026-08-01:2026-08-31,2026-09:2026-09-01:2026-09-30
      CELLSDIR=$TEMPLATE; LIST=/tmp/tk1125-dd/as/L2.tsv; BOOKS=/tmp/tk1125-dd/as/books; STORED=/tmp/tk1125-dd/as/pass2
      LOOK=$DD_LOOK; OWN=$DD_LOOK; WALK=$NEW; QWALK=/tmp/tk1125-site/bin/alpha-wickentry; TAPE=; CHARGE=$AS/sealed-final/sn; SINCE=0 ;;
    dec) N=$DAY/range; FROM=2026-12-19; TO=2026-12-29; TICKS=$DAY/store; BLOCKS=2026-12:2026-12-19:2026-12-29
      CELLSDIR=$TEMPLATE; LIST=/tmp/tk1125-dd/dec/L2.tsv; BOOKS=/tmp/tk1125-dd/dec/books; STORED=/tmp/tk1125-dd/dec/pass2
      LOOK=/dev/shm/tk1125-dec29/bin/alpha-look; OWN=$DD_LOOK; WALK=/dev/shm/tk1125-dec29/bin/alpha-wickentry; QWALK=$WALK
      TAPE="--tape $DAY/store"; CHARGE=$DAY/pass/new/sn; SINCE=1797638400000 ;;
    *) echo "range fj|oct|as|dec"; exit 2 ;;
  esac
  S=$W/$R; V=$S/v; mkdir -p $S
  case $R in as|dec) QSTOP=4 ;; esac
}
wall() { echo "wall $MODE $R $1 $(( $(date +%s) - s )) s"; }
room() { [ "$(df --output=avail -BM /data | tail -1 | tr -dc 0-9)" -ge 8000 ] || { echo "STOP: under 8000 MB on /data"; exit 1; }; }
ram() { while [ "$(free -g | awk '/^Mem/{print $7}')" -lt 8 ]; do echo "waiting for RAM $(date -u +%T)"; sleep 30; done; }
