import json, sys
import numpy as np
sys.path.insert(0, "/data/tk978/code/tk978")
import read978 as R
out, tk = "/data/tk978/fit", "/data/tk977/out"
P = dict(np.load(f"{out}/pool.npz"))
coins = [str(c) for c in P["coins"]]
REC = R.load_rec(out, coins)
FL = R.fitlog(out)
th956 = {mo: v["th"] for mo, v in json.load(open(f"{tk}/theta.json")).items()}
res = {}
for line in R.LINES:
    M9 = REC[f"{line}|W956|0"]
    k9 = R.fired(M9, th956)
    S9, _ = R.signals(M9, th956)
    d = {"W956_at_th956": {y: R.N_of(S9, S9["yr"] == y) for y in R.YEARS}}
    for sd in R.SEEDS:
        M = REC[f"{line}|W|{sd}"]
        k_common = {mo: k9[mo] for mo in k9 if mo in {m for (l_, st, s_, m) in FL if l_ == line and st == "W" and s_ == sd}}
        S, _ = R.signals(M, {mo: ("k", k) for mo, k in k_common.items()})
        S9c, _ = R.signals(M9, {mo: ("k", k) for mo, k in k_common.items()})
        d[f"Wrefit_s{sd}_at_k956"] = {y: R.N_of(S, S["yr"] == y) for y in R.YEARS}
        d[f"W956_same_months_s{sd}"] = {y: R.N_of(S9c, S9c["yr"] == y) for y in R.YEARS}
        thW = {mo: r["th"] for (l_, st, s_, mo), r in FL.items() if l_ == line and st == "W" and s_ == sd}
        kW = R.fired(M, thW)
        S9w, _ = R.signals(M9, {mo: ("k", k) for mo, k in kW.items()})
        SW, _ = R.signals(M, thW)
        d[f"W956_at_kW_s{sd}"] = {y: R.N_of(S9w, S9w["yr"] == y) for y in R.YEARS}
        d[f"Wrefit_at_thW_s{sd}"] = {y: R.N_of(SW, SW["yr"] == y) for y in R.YEARS}
    res[line] = d
    a = {f"{y}": dict(auc_te=float(np.mean([x["auc_te"] for (l_, st, s_, mo), x in FL.items() if l_ == line and st == "W" and mo[:4] == y])),
                      auc_tr=float(np.mean([x["auc_tr"] for (l_, st, s_, mo), x in FL.items() if l_ == line and st == "W" and mo[:4] == y]))) for y in R.YEARS}
    res[line]["W_auc"] = a
json.dump(res, open(f"{out}/gate3_diag.json", "w"), indent=1, default=float)
for line in R.LINES:
    for k, v in res[line].items():
        print(line, k, v)
