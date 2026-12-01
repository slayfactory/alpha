"""TK-816: check of limit take fills against the tape (PS-1109 "Тейки"): through-rule consistent? filled before the order could be live (place + 200 ms)? Writes table takes_check."""
import os, sqlite3, sys, collections
import numpy as np, pandas as pd
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import recon as R
from tape import Tape
LIVE = 200
rows = []
for w in R.WIN:
    orders, base = R.load_orders(w), R.base_ms(w)
    tr = R.load_trades(w)
    tapes = {}
    for k in sorted(orders, key=lambda x: (x[0], x[2])):
        if k not in tr:
            continue
        tp = tapes.setdefault(k[0], Tape(k[0]))
        for lot, rs in orders[k].items():
            place = {r["oid"]: r for r in rs if r["role"].startswith("take") and r["event"] == "place"}
            for r in rs:
                if r["role"].startswith("take") and r["event"] == "fill":
                    pl = place.get(r["oid"])
                    T = base + r["ms"]
                    t, p, q, bm = tp.span(T - 1, T + 1)
                    # short: take = buy limit below; filled by a print strictly below the level (engine rule); seller-aggressor print expected
                    thr = np.where(t == T)[0]
                    through = bool(len(thr) and (p[thr] < r["px"]).any())
                    through_seller = bool(len(thr) and ((p[thr] < r["px"]) & bm[thr]).any())
                    touch = bool(len(thr) and (p[thr] <= r["px"]).any())
                    rows.append(dict(win=w, sym=k[0], level=k[1], sig_ms=k[2], lot=lot, role=r["role"], level_px=r["px"], fill_ms=r["ms"], place_ms=pl["ms"] if pl else None,
                                     dt_live=(r["ms"] - pl["ms"]) if pl else None, print_through=int(through), print_through_seller=int(through_seller), print_touch=int(touch), q_usd=r["u"] / 1e6 * 3))
df = pd.DataFrame(rows)
con = sqlite3.connect("/data/p42-tk816/tk816.sqlite")
df.to_sql("takes_check", con, index=False, if_exists="replace")
print("take fills", len(df), "through-print at fill ms:", int(df.print_through.sum()), "by seller aggressor:", int(df.print_through_seller.sum()), "touch only:", int(((df.print_touch == 1) & (df.print_through == 0)).sum()),
      "no print at fill ms:", int((df.print_touch == 0).sum()))
print("filled earlier than place+%d ms:" % LIVE, int((df.dt_live < LIVE).sum()), " earlier than place+1000 ms:", int((df.dt_live < 1000).sum()), " min dt %s" % df.dt_live.min())
print(df.groupby("role").size().to_dict())
print("$ of takes filled < 200 ms after placement (1500 $ pos):", round(df.loc[df.dt_live < LIVE, "q_usd"].sum(), 1))
