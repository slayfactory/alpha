#!/usr/bin/env bash
# Glue: TK-1125 H-493 / PS-1517 - sequences the Rust binary (`alpha-wickentry other`: events, mark, blind, read, quotes); it computes no number.
# systemd-run --unit=tk1125-otherex-<step> --collect -p MemoryMax=12G -p CPUQuota=200% bash /data/tk1125/other-exchange/other_exchange.sh <step>
#   <step> = events | mark | blind | read | quotes. `read` opens the money and runs only after the blind counts are pushed.
#   `quotes` (H-509, counts only) reads Bybit's book at the blows of the marks: BIN=<its binary> may be set from outside.
# No engine pass, so no lock. The vendor's key comes from /root/.chft.env into the environment and is never printed.
set -eu
STEP=$1
P=/data/tk1125/other-exchange
BIN=${BIN:-$P/alpha-wickentry}
mkdir -p $P/out
free() { f=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$f" -ge 15 ] || { echo "only $f GB free on /"; exit 1; }; }
free
md5sum $BIN
s=$(date +%s)
case $STEP in
events)
  $BIN other events --base /data/tk1125/thin-window --out $P/events ;;
mark)
  set -a; . /root/.chft.env; set +a
  $BIN other mark --events $P/events/events.tsv --names /data/tk1125/bybit/u2/symbols.tsv --candles $P/candles --candles-read /data/tk1125/bybit/candles --out $P/marks ${MARK_ARGS:-} ;;
blind)
  $BIN other blind --dir $P/events --marks $P/marks/marks.tsv --out $P/out ;;
read)
  $BIN other read --dir $P/events --marks $P/marks/marks.tsv --out $P/out ;;
quotes)
  set -a; . /root/.chft.env; set +a
  $BIN other quotes --events $P/events/events.tsv --marks $P/marks/marks.tsv --names /data/tk1125/bybit/u2/symbols.tsv --out $P/quotes ;;
late)
  set -a; . /root/.chft.env; set +a
  $BIN other late --events $P/events/events.tsv --marks $P/marks/marks.tsv --names /data/tk1125/bybit/u2/symbols.tsv --symbols /data/tk1125/late-venues/symbols --out /data/tk1125/late-venues/out ;;
*) echo "unknown step $STEP"; exit 2 ;;
esac
echo "$STEP wall $(( $(date +%s) - s )) s peak $(cat /sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/memory.peak 2>/dev/null || echo 0) bytes"
du -sh $P; df -h / | tail -1
