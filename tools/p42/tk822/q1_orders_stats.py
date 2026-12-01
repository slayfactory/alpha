import sys
sys.path.insert(0, "/data/p42-tk822/code")
import lib822 as L, pandas as pd, numpy as np
t = L.load_trades(); o = L.load_orders()
key = ["win", "sym", "sig_ms"]
own = t[key + ["period"]].rename(columns={})
o = o.merge(own, on=key, how="inner")
print("setup cols", list(pd.read_csv("/data/p42-tk789/orders/m01/r2/short-setup.csv").columns)); print("orders rows owned", len(o), "trades", o.groupby(key).ngroups)
print(o.groupby(["role", "type", "event"]).size().to_string())
print("--- notes e2")
print(o[o.role == "e2"].groupby(["period", "event", "note"]).size().to_string())
print("--- e1 notes")
print(o[o.role == "e1"].groupby(["period", "event", "note"]).size().to_string())
f = o[(o.role == "e1") & (o.event == "fill")]; p = o[(o.role == "e1") & (o.event == "place")]
m = f.merge(p, on=key, suffixes=("_f", "_p")); d = m.ms_f - m.ms_p
print("e1 fill-place ms:", d.describe().to_string())
# exits: fill with aux (trig)
x = o[(o.event == "fill") & (~o.role.str.startswith("take")) & (~o.role.isin(["e1", "e2"]))]
x = x.assign(wait=np.where(x.aux_ms > 0, x.ms - x.aux_ms, 0))
print("exit waits ms by role:"); print(x.groupby("role").wait.describe(percentiles=[.5, .9, .99]).to_string())
print("exit wait > 1000ms:", (x.wait > 1000).sum(), "of", len(x), " >10s:", (x.wait > 10000).sum(), " >60s:", (x.wait > 60000).sum())
# takes filled inside pending window: take fill ms in (trig, exit ms] of same lot
tk = o[(o.event == "fill") & (o.role.str.startswith("take"))]
xx = x[["win", "sym", "sig_ms", "lot", "ms", "aux_ms", "role"]].rename(columns={"ms": "xms", "role": "xrole", "aux_ms": "trig"})
j = tk.merge(xx, on=key + ["lot"])
pend = j[(j.trig > 0) & (j.ms > j.trig) & (j.ms <= j.xms)]
print("take fills total", len(tk), "in pending window", len(pend)); print(pend.groupby(["period", "xrole"]).size().to_string())
# takes soon after entry
ef = o[(o.event == "fill") & (o.role.isin(["e1", "e2"]))][key + ["lot", "ms"]].rename(columns={"ms": "ems"})
j2 = tk.merge(ef, on=key + ["lot"]); dt = j2.ms - j2.ems
for th in (0, 4, 10, 50, 100, 300, 1000): print("take fill within", th, "ms of lot entry:", int((dt <= th).sum()))
print(pd.read_csv("/data/p42-tk789/orders/m01/r2/short-setup.csv").head(3).to_string())
