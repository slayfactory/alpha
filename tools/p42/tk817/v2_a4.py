"""TK-817 v2 step 4: one line per stop with at-entry facts and cause group (markdown rows for the card)."""
import pandas as pd, numpy as np
t = pd.read_csv("/data/p42-tk817/v2/table.csv")
s = t[t.kind == "stop"].sort_values(["day", "sig_min_of_day"]).copy()
s["g"] = np.select([s.app15 <= -4, s.mv24 <= -12, s.hold_min <= 20, s.hold_min >= 60], ["A", "B", "C", "D"], "E")
print(s.groupby("g").net.agg(["count", "sum"]).round(1).to_string())
for _, r in s.iterrows():
    print(f"| {r.day[5:]} | {r.sym.replace('USDT', '')} | {r.net:+.1f} | {r.hold_min:.0f} | {r.app15:+.1f} | {r.mv24:+.1f} | {r.rng1h:.1f} | {r.t24 / 1e6:.0f} | {int(r.coin_n)} / {r.coin_sum:+.1f} | {r.g} |")
