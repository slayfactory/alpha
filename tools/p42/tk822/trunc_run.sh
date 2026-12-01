#!/bin/bash
# TK-822 T1 (PS-1117): future-truncation invariance of one engine binary.
#   trunc_run.sh <tag> <binary> <variants-file> [full-out-root]
# Windows and cut days are fixed by the prereg: m03 D=35, wb D=47, wc D=50. Truncated inputs are prepared once per binary tag
# (the minute cache is rebuilt by the tested binary itself: `breakout convert`). Compares r2 trades with exit_ms < D*86400000
# of the full run (<full-out-root>/<win>, default: run it) and the truncated run as sets of text lines.
set -u
TAG=$1; BIN=$2; VAR=$3; FULL=${4:-}
C=/data/p42-tk822/code; R=/data/p42-tk822/trunc-$TAG
declare -A T0=([m03]=2026-02-09 [wb]=2026-07-25 [wc]=2026-09-01)
declare -A DD=([m03]=35 [wb]=47 [wc]=50)
declare -A SY=([m03]=/data/p42-tk700/universe/m03.txt [wb]=/data/p42-tk621/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt)
mkdir -p "$R"
if [ ! -e "$R/PREP" ]; then
  J="$R/prep.sh"
  { echo "#!/bin/bash"
    for w in m03 wb wc; do
      echo "python3 $C/trunc_prep.py $w ${T0[$w]} ${DD[$w]} $R >> $R/prep.log 2>&1"
      echo "P42_T0=${T0[$w]} $BIN breakout convert --src $R/$w/klines --out $R/$w/cache --threads 6 >> $R/prep.log 2>&1; echo \"$w convert rc=\$?\" >> $R/prep.log"
    done
    echo "touch $R/PREP"; } > "$J"; chmod +x "$J"
  systemd-run --unit="tk822-prep-$TAG" -p MemoryMax=40G -p CPUQuota=700% --wait --collect --quiet "$J"
  tail -4 "$R/prep.log"
fi
if [ -z "$FULL" ]; then
  FULL=$R/full
  bash $C/run_r2.sh "full-$TAG" "$BIN" "$FULL" "$VAR" m03 wb wc | tr '\n' ' '
fi
for w in m03 wb wc; do
  # coins of the list that still have a cache after the cut
  python3 - "$w" "${SY[$w]}" "$R" <<'EOF'
import os, sys
w, sf, r = sys.argv[1:]
t = open(sf).read().strip()
syms = __import__("json").loads(t) if t.startswith("[") else t.replace(",", " ").split()
keep = [s for s in syms if os.path.exists(f"{r}/{w}/cache/{s}.b42")]
open(f"{r}/syms-{w}.txt", "w").write(",".join(keep))
print(w, "symbols", len(syms), "with cache", len(keep), end="; ")
EOF
  TK822_CACHE_ROOT=$R TK822_TRADES_ROOT=$R TK822_SYMS=$R/syms-$w.txt bash $C/run_r2.sh "trunc-$TAG-$w" "$BIN" "$R/out" "$VAR" $w | tail -1
done
python3 $C/trunc_cmp.py "$FULL" "$R/out"
