#!/usr/bin/env python3
"""TK-832 (PS-1129 item 4, п. 43): causes. New trades (entry by re-break: a `sweep` row in short-setup.csv) apart from the R0 trades they displaced.

  python3 causes.py  -> tables ps1129_groups, ps1129_new_case, ps1129_new_depth, ps1129_funnel in /data/p42-tk832/tk832.sqlite; markdown /data/p42-tk832/ps1129_causes.md
Groups per (regime, variant, p, period): new (sweep row), other_new (V trade not in R0 and without a sweep row = displaced-in), common (same win/sym/sig_ms in R0),
lost (R0 trade absent in V); delta = sum(new) + sum(other_new) + (common V - common R0) - sum(lost). Money x3, periods by entry day. Found on these data.
"""
import json
import os
import sys

import pandas as pd

import importlib.util  # noqa: E402

sys.path.insert(0, "/data/p42-tk824/code")
import lib824 as G  # noqa: E402
from lib824 import L  # noqa: E402

_spec = importlib.util.spec_from_file_location("ev832", os.path.join(os.path.dirname(os.path.abspath(__file__)), "eval.py"))  # not `import eval`: tk824 has its own eval.py
E = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(E)

KEY = ["win", "sym", "sig_ms"]
BINS = [(0, 500, "<0.5"), (500, 1000, "0.5-1"), (1000, 2000, "1-2"), (2000, 10 ** 9, ">2")]


def sweeps(rg, v, p):
    fr = []
    for w in L.WIN:
        f = f"{E.BATCH}/{w}/{rg}_{v}{'p' if p == 1 else ''}/short-setup.csv"
        d = pd.read_csv(f, keep_default_na=False)
        d = d[d.role == "sweep"].copy()
        d["win"] = w
        kv = d.reason.str.split(";").apply(lambda xs: dict(x.split("=") for x in xs))
        d["case"] = kv.map(lambda m: m["case"])
        d["depth_m"] = kv.map(lambda m: int(m["depth_milli_natr"]))
        d["back_min"] = kv.map(lambda m: int(m["back_min"]))
        fr.append(d[KEY + ["case", "depth_m", "back_min"]])
    return pd.concat(fr, ignore_index=True)


def agg(t):
    if len(t) == 0:
        return {"n": 0, "sum_usd": 0.0, "win_n": 0, "win_avg": 0.0, "loss_n": 0, "loss_avg": 0.0, "stops_n": 0, "stops_usd": 0.0}
    w, l, s = t[t.usd > 0], t[t.usd < 0], t[t.kind == "stop"]
    return {"n": len(t), "sum_usd": float(t.usd.sum()), "win_n": len(w), "win_avg": float(w.usd.mean()) if len(w) else 0.0,
            "loss_n": len(l), "loss_avg": float(l.usd.mean()) if len(l) else 0.0, "stops_n": len(s), "stops_usd": float(s.usd.sum())}


def main():
    groups, bycase, bydepth, funnel = [], [], [], []
    for pp in (3, 1):
        for rg in E.RG:
            r0 = E.load(rg, "r0", pp)
            for v in E.VARS:
                tv = E.load(rg, v, pp)
                sw = sweeps(rg, v, pp)
                k0 = set(map(tuple, r0[KEY].values))
                tv = tv.merge(sw, on=KEY, how="left")
                is_new = tv.case.notna()
                kv = set(map(tuple, tv[~is_new][KEY].values))   # keys of V trades without a sweep row: an R0 trade whose key is only in a sweep trade is displaced
                key_v = pd.Series(list(map(tuple, tv[KEY].values)), index=tv.index)
                new = tv[is_new]
                other = tv[~is_new & ~key_v.isin(k0)]
                common_v = tv[~is_new & key_v.isin(k0)]
                key_0 = pd.Series(list(map(tuple, r0[KEY].values)), index=r0.index)
                common_0 = r0[key_0.isin(kv)]
                lost = r0[~key_0.isin(kv)]
                for per in ("A", "B"):
                    g = {"new": new, "other_new": other, "common_V": common_v, "common_R0": common_0, "lost_R0": lost}
                    for name, t in g.items():
                        a = agg(t[t.period == per])
                        a.update({"id": f"{rg}_{v}" + ("p" if pp == 1 else ""), "regime": E.RG[rg], "p": pp, "period": per, "group": name})
                        groups.append(a)
                    nn = new[new.period == per]
                    for cs, t in nn.groupby("case"):
                        a = agg(t)
                        a.update({"id": f"{rg}_{v}" + ("p" if pp == 1 else ""), "regime": E.RG[rg], "p": pp, "period": per, "case": cs})
                        bycase.append(a)
                    for lo, hi, nm in BINS:
                        t = nn[(nn.depth_m >= lo) & (nn.depth_m < hi)]
                        if len(t):
                            a = agg(t)
                            a.update({"id": f"{rg}_{v}" + ("p" if pp == 1 else ""), "regime": E.RG[rg], "p": pp, "period": per, "depth_natr": nm})
                            bydepth.append(a)
                # funnel: sums of meta.json short.sw_ / sw_sig_ over the windows
                s1 = [0] * 11
                s2 = [0] * 7
                for w in L.WIN:
                    m = json.load(open(f"{E.BATCH}/{w}/{rg}_{v}{'p' if pp == 1 else ''}/meta.json"))["short"]
                    for i, x in enumerate(m["sw_[pierced,no_return,returned,case_b,case_v,case_a,not_in_mask,too_deep,late,cand_minutes,signals]"]):
                        s1[i] += x
                    for i, x in enumerate(m["sw_sig_[level_spent,coin_busy,coin_pause,global_pause,no_slots,no_outcome,traded]"]):
                        s2[i] += x
                nm1 = "pierced,no_return,returned,case_b,case_v,case_a,not_in_mask,too_deep,late,cand_minutes,signals".split(",")
                nm2 = "level_spent,coin_busy,coin_pause,global_pause,no_slots,no_outcome,traded".split(",")
                row = {"id": f"{rg}_{v}" + ("p" if pp == 1 else ""), "regime": E.RG[rg], "p": pp}
                row.update(dict(zip(nm1, s1)))
                row.update({"sig_" + k: x for k, x in zip(nm2, s2)})
                funnel.append(row)
    gr, bc, bd, fu = (pd.DataFrame(x) for x in (groups, bycase, bydepth, funnel))
    for nm, df in (("ps1129_groups", gr), ("ps1129_new_case", bc), ("ps1129_new_depth", bd), ("ps1129_funnel", fu)):
        G.put(nm, df, E.DB)
    pd.set_option("display.width", 340, "display.max_columns", 80, "display.float_format", "{:.2f}".format)
    cols = ["id", "period", "group", "n", "sum_usd", "win_n", "win_avg", "loss_n", "loss_avg", "stops_n", "stops_usd"]
    sel = gr[(gr.p == 3) & gr.regime.isin(["E0", "E200"])][cols]
    print(sel.to_string(index=False))
    print(bc[bc.p == 3][["id", "period", "case", "n", "sum_usd", "win_n", "loss_n", "stops_n", "stops_usd"]].to_string(index=False))
    print(bd[bd.p == 3][["id", "period", "depth_natr", "n", "sum_usd", "win_n", "loss_n", "stops_n", "stops_usd"]].to_string(index=False))
    print(fu.to_string(index=False))
    with open("/data/p42-tk832/ps1129_causes.md", "w", encoding="utf-8") as f:
        f.write(G.md(gr[cols + ["regime", "p"]]) + "\n\n" + G.md(bc) + "\n\n" + G.md(bd) + "\n\n" + G.md(fu) + "\n")


if __name__ == "__main__":
    main()
