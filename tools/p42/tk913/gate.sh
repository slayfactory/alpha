#!/usr/bin/env bash
# TK-913 gate: parse_day µs fix. Futures coin-days — old vs new binary give byte-equal minute bars (convert .b42 and bars-add .m42);
# spot 2025 coin-days (grid P42_T0 = day − 14) — the new binary gives 1440 bars equal to the zip CSV (gate_spot.py). Usage: gate.sh <old bin> <new bin> <workdir>
set -euo pipefail
OLD=$1; NEW=$2; W=$3
FUT="BTCUSDT:2025-02-10 DOGEUSDT:2025-08-20 SOLUSDT:2026-11-20"
SPOT="DOGEUSDT:2025-01-01 ARBUSDT:2025-07-15"
BASE=https://data.binance.vision/data
mkdir -p "$W"
fetch() { # market sym day dir
  local z="$4/$2-1m-$3.zip"
  [ -s "$z" ] || curl -sf -o "$z" "$BASE/$1/daily/klines/$2/1m/$2-1m-$3.zip"
  [ -s "$z.CHECKSUM" ] || curl -sf -o "$z.CHECKSUM" "$BASE/$1/daily/klines/$2/1m/$2-1m-$3.zip.CHECKSUM"
  (cd "$4" && sha256sum -c --quiet "$(basename "$z").CHECKSUM")
}
one() { # kind sym day zipdir
  local kind=$1 s=$2 d=$3 zd=$4 g="$W/$1-$2-$3"
  local t0; t0=$(date -u -d "$d -14 day" +%F)   # the day = grid day 14 (START_DAY): convert keeps coins with a file in the traded part
  rm -rf "$g"; mkdir -p "$g/zip/$s" "$g/csv/$s"
  cp "$zd/$s-1m-$d.zip" "$g/zip/$s/"
  unzip -p "$g/zip/$s/$s-1m-$d.zip" > "$g/csv/$s/$d.csv"
  for b in old new; do
    local bin=$OLD; [ $b = new ] && bin=$NEW
    P42_T0=$t0 "$bin" breakout convert --src "$g/csv" --out "$g/b42-$b" --threads 1 > "$g/convert-$b.log" 2>&1
    P42_T0=$t0 "$bin" breakout bars-add --src "$g/zip" --store "$g/m42-$b" --threads 1 > "$g/barsadd-$b.log" 2>&1
  done
  local r1 r2
  cmp -s "$g/b42-old/$s.b42" "$g/b42-new/$s.b42" && r1=equal || r1=DIFF
  if [ -e "$g/m42-old/$s.m42" ] || [ -e "$g/m42-new/$s.m42" ]; then
    cmp -s "$g/m42-old/$s.m42" "$g/m42-new/$s.m42" && r2=equal || r2=DIFF
  else r2=both-absent; fi
  echo "$kind $s $d rows(csv)=$(grep -c '^[0-9]' "$g/csv/$s/$d.csv") b42 old-vs-new=$r1 m42 old-vs-new=$r2 md5new=$(md5sum < "$g/b42-new/$s.b42" | cut -c1-12)"
  echo "  old: $(tail -1 "$g/convert-old.log") | $(tail -1 "$g/barsadd-old.log")"
  echo "  new: $(tail -1 "$g/convert-new.log") | $(tail -1 "$g/barsadd-new.log")"
}
mkdir -p "$W/fz"
for x in $FUT; do s=${x%:*}; d=${x#*:}; fetch futures/um "$s" "$d" "$W/fz"; one futures "$s" "$d" "$W/fz"; done
for x in $SPOT; do s=${x%:*}; d=${x#*:}
  # the stored spot zip (TK-907, sha256-verified on download)
  one spot "$s" "$d" "/data/spot/klines/$s"
  python3 "$(dirname "$0")/gate_spot.py" "$W/spot-$s-$d/b42-new/$s.b42" "$W/spot-$s-$d/csv/$s/$d.csv" "$(date -u -d "$d -14 day" +%F)"
done
