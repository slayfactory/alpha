#!/usr/bin/env bash
# TK-845 (PS-1142 step 2): the Rust feature chain of TK-671 (tools on srv /data/p42-tk671/code/p/tk671_feat.sh) on the m02 candidate rows, short side: f12 -> all (flow + deriv) -> tcount -> tsize -> tox.
# Same binaries, same arguments as TK-671; only window/paths changed. Usage: feat_m02.sh <threads>   (srv; output /data/p42-tk845/feat/, step times in steps.log)
set -uo pipefail
TH=${1:-6}; SIDE=short; WIN=m02; T0=2026-01-12
PY=/data/tk592/venv/bin/python
F12=/data/p42-tk845/bin/alpha-feat
BT=/data/p42-tk845/bin/alpha-feat
TOX=/data/p42-tk845/bin/alpha-feat
STORE=/data/p42-tk599/tick-store
W=/data/p42-tk621/$WIN
O=/data/p42-tk845/feat
mkdir -p "$O"; cd "$O" || exit 2
$PY /data/p42-tk845/code/prep_feat.py /data/p42-tk845/sens1/m02/s_zone/short-sigsx.csv /data/p42-tk845/tk845.sqlite "$O" > prep.log 2>&1
export TK594_TRADES=$W/aggtrades TK594_METRICS=/data/p42-tk600/metrics-all TK594_PREMIUM=/data/p42-tk600/premium-all TK594_FUNDING_M=/data/p42-tk600/fund-all
tm() { echo "$1 rc=$2 sec=$(( $(date +%s) - $3 )) threads=$TH rows=$(( $(wc -l < eps-ts.csv) - 1 )) load=$(cut -d' ' -f1 /proc/loadavg)" | tee -a steps.log; }
awk -v s=$SIDE 'NR==1{print $0",side";next}{print $0","s}' eps-ts.csv > eps-tox.csv
S=$(date +%s)
python3 /data/p42-tk845/code/peak.py $F12 f12 --sigsx sigsx.csv --side "$SIDE" --out f12.csv --cache $W/cache --trades $W/aggtrades --base-date $T0 --days 80 --tf-min 30 --threads "$TH" --store $STORE > f12.log 2>&1; tm f12 $? $S
$PY - <<'PY'
import pandas as pd
d = pd.read_csv("f12.csv", usecols=["sym", "sig_ms", "side", "turn24h"])
d["ep_id"] = ["e%d" % i for i in range(len(d))]
d[["ep_id", "sym", "side", "sig_ms", "turn24h"]].to_csv("eps-flow.csv", index=False)
PY
S=$(date +%s)
python3 /data/p42-tk845/code/peak.py $BT all --eps eps-flow.csv --out all.csv --base-date $T0 --trades $W/aggtrades --store $STORE --threads "$TH" > all.log 2>&1; tm all_flow_deriv $? $S
for m in tcount tsize; do
  S=$(date +%s)
  python3 /data/p42-tk845/code/peak.py $BT $m --eps eps-ts.csv --out $m.csv --base-date $T0 --trades $W/aggtrades --store $STORE --threads "$TH" > $m.log 2>&1; tm $m $? $S
done
S=$(date +%s)
python3 /data/p42-tk845/code/peak.py $TOX tox --eps eps-tox.csv --out tox.csv --base-date $T0 --trades $W/aggtrades --store $STORE --threads "$TH" > tox.log 2>&1; tm tox $? $S
echo "feat $WIN $SIDE done" >> steps.log
