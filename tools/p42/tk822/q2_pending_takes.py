import sys
sys.path.insert(0, "/data/p42-tk822/code")
import lib822 as L, pandas as pd, numpy as np
pd.set_option("display.width", 250)
t = L.load_trades(); o = L.load_orders()
key = ["win", "sym", "sig_ms"]
o = o.merge(t[key + ["period"]], on=key, how="inner")
x = o[(o.event == "fill") & (o.role.isin(["rt", "stop"]))]
xx = x[key + ["lot", "ms", "aux_ms", "role", "px_e8", "note"]].rename(columns={"ms": "xms", "role": "xrole", "aux_ms": "trig", "px_e8": "xpx", "note": "xnote"})
tk = o[(o.event == "fill") & (o.role.str.startswith("take"))]
j = tk.merge(xx, on=key + ["lot"])
pend = j[(j.trig > 0) & (j.ms > j.trig) & (j.ms <= j.xms)]
print(len(tk), len(pend), "same ms as exit:", (pend.ms == pend.xms).sum(), "lots:", pend.groupby(key + ["lot"]).ngroups)
print(pend[["win", "sym", "sig_ms", "lot", "role", "ms", "px_e8", "trig", "xms", "xpx", "xnote", "size_u"]].head(12).to_string())
g = pend.groupby(key + ["lot"]).size()
print(g.describe().to_string())
k0 = pend.iloc[0]
print(o[(o.win == k0.win) & (o.sym == k0.sym) & (o.sig_ms == k0.sig_ms) & (o.event != "cancel")][["lot", "role", "event", "ms", "px_e8", "size_u", "aux_ms", "note"]].to_string())
