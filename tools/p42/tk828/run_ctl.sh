#!/usr/bin/env bash
# TK-828 control of T1 itself: the UNCHANGED table refit with the planted runs' settings (--threads 2, steps nstar + months) — must reproduce the work's own lines.
#   systemd-run --unit=tk828-ctl -p MemoryMax=40G bash /data/p42-tk828/code/run_ctl.sh   (waits for tk828-t1c to finish: <= 6 cores at a time)
set -uo pipefail
R=/data/p42-tk828; C=/data/p42-tk671/code/p; PY=/data/tk592/venv/bin/python; D=$R/orig-data; O=$R/ctl-k0/fit; L=$R/log/ctl-k0.log
while [ "$(systemctl is-active tk828-t1c)" = active ]; do sleep 10; done
mkdir -p $O; [ -e $O/long ] || ln -s /data/p42-tk671/fit/long $O/long
$PY $C/tk671_fit.py --side short --data $D/short.parquet --out $O/short --threads 2 --step nstar >> $L 2>&1; echo "nstar rc=$?" >> $L
$PY $C/tk671_fit.py --side short --data $D/short.parquet --out $O/short --threads 2 --step months >> $L 2>&1; echo "months rc=$?" >> $L
$PY $C/tk671_report.py --data-dir $D --fit-dir $O --out $R/ctl-k0/report --sb-dir /data/p42-tk671/code/sb --threads 2 >> $L 2>&1; echo "report rc=$?" >> $L
$PY - >> $L 2>&1 <<'PYEOF'
import json, pandas as pd, numpy as np
a = json.load(open("/data/p42-tk671/report/tables.json")); b = json.load(open("/data/p42-tk828/ctl-k0/report/tables.json"))
for k in a["cells"]:
    if a["cells"][k]["side"] == "short" and k.endswith("primary"):
        print("CTL", k, "orig sum %.4f n %d | ctl sum %.4f n %d" % (a["cells"][k]["sum_model"], sum(a["cells"][k]["model_months_n"]), b["cells"][k]["sum_model"], sum(b["cells"][k]["model_months_n"])))
p0 = pd.read_parquet("/data/p42-tk671/fit/short/pred.parquet"); p1 = pd.read_parquet("/data/p42-tk828/ctl-k0/fit/short/pred.parquet")
m = p0.merge(p1, on=["win", "row_id"], suffixes=("_o", "_c"))
d = (m["s_hat_o"] - m["s_hat_c"]).abs()
print("CTL pred rows %d max|d s_hat| %.3g share identical %.4f" % (len(m), d.max(), float((d == 0).mean())))
PYEOF
echo done > $R/ctl-DONE
