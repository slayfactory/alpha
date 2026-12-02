#!/usr/bin/env python3
"""TK-834 (PS-1132 item 5, cause detail): where the V1 / V2 / V3 Delta comes from. Reads engine outputs of the batch, seconds. Runs on srv.

  python3 causes2.py [regime xp=2] -> stdout (and /data/p42-tk834/causes2.txt)
Parts: (a) class «spike» of eval.py is the verifier's `move == False` flag; how many spike lots had a SELLER print as the trigger (bid crossed);
(b) V1 / V3 vs R0 per exit-kind transition and by delay of the final exit (ms, trade level), period A and B; (c) V2 minus V1 = the stop bit alone.
Every number is «found on these data» (PS-1120).
"""
import importlib.util
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("ev834", os.path.join(HERE, "eval.py"))
ev = importlib.util.module_from_spec(spec)
argv = sys.argv
sys.argv = [argv[0]]
spec.loader.exec_module(ev)
XP = argv[1] if len(argv) > 1 else "2"
ANA = pd.read_csv(ev.ANA)
ANA = ANA[(ANA.comp == "elat") & (ANA.lot == 0)][["win", "sym", "sig_ms", "move", "trig_bm", "k3", "kind"]].rename(columns={"kind": "kind_tape"})
ANA["cls"] = np.where(ANA.move, "move", "spike")
out = []


def trades(vid):
    fr = []
    for w in ev.L.WIN:
        tr, m = ev.own_trades(vid, w)
        x = tr[m][["sym", "sig_ms", "kind", "net", "exit_ms", "entry_ms", "day"]].copy()
        x["win"] = w
        fr.append(x)
    t = pd.concat(fr, ignore_index=True)
    t["usd"] = t.net * ev.G.MULT
    t["period"] = t.day.map(ev.L.period_of)
    return t[t.period.notna()]


r0 = trades(f"r0_x{XP}")
j0 = r0.merge(ANA, on=["win", "sym", "sig_ms"], how="left")
sp = j0[(j0.cls == "spike") & (j0.kind.isin(["rt", "trail"]))]
for p in ("A", "B"):
    x = j0[j0.period == p]
    s = x[x.cls == "spike"]
    out.append(f"(a) [{p}] R0 trades {len(x)}; class spike {len(s)} (Σ {s.usd.sum():+.2f} $); spike with a SELLER print as the trigger (bid already crossed) {int(s.trig_bm.sum())} (Σ {s[s.trig_bm == True].usd.sum():+.2f} $); "
               f"class move {int((x.cls == 'move').sum())}; no class {int(x.cls.isna().sum())}")
for vid, nm in (("v1", "V1 xc=3"), ("v2", "V2 xc=7"), ("v3", "V3 rs=1")):
    v = trades(f"{vid}_x{XP}")
    j = r0.merge(v, on=["win", "sym", "sig_ms"], suffixes=("_0", "_v"))
    j = j.merge(ANA[["win", "sym", "sig_ms", "cls", "trig_bm"]], on=["win", "sym", "sig_ms"], how="left")
    j["cls"] = j.cls.fillna("no class")
    j["dly"] = j.exit_ms_v - j.exit_ms_0
    j["dusd"] = j.usd_v - j.usd_0
    for p in ("A", "B"):
        x = j[(j.period_0 == p) & (j.dly.abs() + j.dusd.abs() > 1e-9)]
        out.append(f"(b) {nm} xp={XP} [{p}] trades with a changed exit {len(x)} of {int((j.period_0 == p).sum())}: ΣΔ {x.dusd.sum():+.2f} $")
        for (c, k0, kv), g in x.groupby(["cls", "kind_0", "kind_v"]):
            if len(g) < 3:
                continue
            q = g.dly.quantile([0.5, 0.9]).values
            out.append(f"     {c:8s} {k0}->{kv}: n {len(g):3d}  ΣΔ {g.dusd.sum():+8.2f} $  mean Δ {g.dusd.mean():+7.2f}  exit delay ms: median {q[0]:.0f}, p90 {q[1]:.0f}, max {g.dly.max():.0f}; "
                       f"delay<=200ms {int((g.dly <= 200).sum())} (ΣΔ {g[g.dly <= 200].dusd.sum():+.2f}), 200ms-2s {int(((g.dly > 200) & (g.dly <= 2000)).sum())} (ΣΔ {g[(g.dly > 200) & (g.dly <= 2000)].dusd.sum():+.2f}), "
                       f">2s {int((g.dly > 2000).sum())} (ΣΔ {g[g.dly > 2000].dusd.sum():+.2f})")
        # worst and best changed lots
        w = x.sort_values("dusd")
        out.append(f"     worst 3 Δ: " + "; ".join(f"{r.sym} {r.kind_0}->{r.kind_v} {r.dusd:+.1f} $ ({r.dly:.0f} ms)" for r in w.head(3).itertuples())
                   + " | best 3 Δ: " + "; ".join(f"{r.sym} {r.kind_0}->{r.kind_v} {r.dusd:+.1f} $ ({r.dly:.0f} ms)" for r in w.tail(3).itertuples()))
    if vid == "v2":
        v1 = trades(f"v1_x{XP}")
        k = v1.merge(v, on=["win", "sym", "sig_ms"], suffixes=("_1", "_2"))
        for p in ("A", "B"):
            x = k[k.period_1 == p]
            d = x[(x.usd_1 - x.usd_2).abs() > 1e-9]
            out.append(f"(c) V2 - V1 (the stop bit alone, xp={XP}) [{p}]: trades differing {len(d)}, ΣΔ {(d.usd_2 - d.usd_1).sum():+.2f} $; stops in both: {int((x.kind_1 == 'stop').sum())} / {int((x.kind_2 == 'stop').sum())}")
txt = chr(10).join(out)
open("/data/p42-tk834/causes2.txt", "w", encoding="utf-8").write(txt + chr(10))
print(txt)
