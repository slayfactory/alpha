#!/usr/bin/env bash
# TK-845 step 4 (PS-1142): the Rust feature chain on the candidate rows of every window (tables c_<w> of cand_all.py): f12 -> flow (no deriv: dropped for the whole study, ruling 4) -> tcount -> tsize -> tox.
# Same binary and arguments as the pilot (feat_m02.sh); --tf-min 30 = R2's 30-minute levels. Usage (srv): bash feat_all.sh [windows]   -> /data/p42-tk845/featb/<w>/ , featb/steps.log
set -uo pipefail
WINS=${1:-"m01 m02 m03 m04 m05 m06 wa wb wc n1"}
PY=/data/tk592/venv/bin/python
BIN=/data/p42-tk845/bin/alpha-feat; STORE=/data/p42-tk599/tick-store; T=/data/p42-tk621; R=/data/p42-tk845; TH=${TH:-6}
declare -A T0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
mkdir -p $R/featb; : > $R/featb/steps.log
for w in $WINS; do
  O=$R/featb/$w; mkdir -p $O; cd $O || exit 2
  DAYS=$($PY -c "import struct;b=open('$T/$w/cache/BTCUSDT.b42','rb').read(8);print(struct.unpack('<I',b[4:8])[0]//1440)")
  $PY $R/code/prep_feat.py $R/build/$w/x2/short-sigsx.csv $R/tk845.sqlite $O c_$w > prep.log 2>&1
  tm() { echo "$w $1 rc=$2 sec=$(( $(date +%s) - $3 )) rows=$(( $(wc -l < eps-ts.csv) - 1 )) days=$DAYS $(grep -h ^PEAK $4 | sed 's/user_s.*//')" | tee -a $R/featb/steps.log; }
  awk 'NR==1{print $0",side";next}{print $0",short"}' eps-ts.csv > eps-tox.csv
  S=$(date +%s)
  python3 $R/code/peak.py $BIN f12 --sigsx sigsx.csv --side short --out f12.csv --cache $T/$w/cache --trades $T/$w/aggtrades --base-date ${T0[$w]} --days $DAYS --tf-min 30 --threads $TH --store $STORE > f12.log 2>&1; tm f12 $? $S f12.log
  $PY - <<PY2
import pandas as pd
d = pd.read_csv("f12.csv", usecols=["sym", "sig_ms", "side", "turn24h"])
d["ep_id"] = ["e%d" % i for i in range(len(d))]
d[["ep_id", "sym", "side", "sig_ms", "turn24h"]].to_csv("eps-flow.csv", index=False)
PY2
  S=$(date +%s)
  python3 $R/code/peak.py $BIN flow --eps eps-flow.csv --out flow.csv --base-date ${T0[$w]} --trades $T/$w/aggtrades --store $STORE --threads $TH > flow.log 2>&1; tm flow $? $S flow.log
  for m in tcount tsize; do
    S=$(date +%s)
    python3 $R/code/peak.py $BIN $m --eps eps-ts.csv --out $m.csv --base-date ${T0[$w]} --trades $T/$w/aggtrades --store $STORE --threads $TH > $m.log 2>&1; tm $m $? $S $m.log
  done
  S=$(date +%s)
  python3 $R/code/peak.py $BIN tox --eps eps-tox.csv --out tox.csv --base-date ${T0[$w]} --trades $T/$w/aggtrades --store $STORE --threads $TH > tox.log 2>&1; tm tox $? $S tox.log
  touch $O/DONE
done
date -u +%FT%TZ > $R/featb/DONE
