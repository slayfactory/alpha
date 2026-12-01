"""TK-822: lots of the R2 trades rebuilt from the engine order log (+ short-setup.csv level price) - inputs of replica.run_lot."""
import sys

import pandas as pd

sys.path.insert(0, __import__("os").path.dirname(__file__))
import lib822 as L

KEY = ["win", "sym", "sig_ms"]


def load_setup(orders_root=None, var="r2"):
    fr = []
    for w, (t0, lo, hi, od) in L.WIN.items():
        df = pd.read_csv(f"{orders_root or od}/{w}/{var}/short-setup.csv", keep_default_na=False)
        df["win"] = w
        fr.append(df)
    return pd.concat(fr, ignore_index=True)


def build_lots(trades, orders, setup):
    """-> list of dicts: one per filled lot (lot 0 = e1, lot 1 = e2) with absolute times."""
    lvl = setup[setup.role == "zone_near"].drop_duplicates(KEY).set_index(KEY).px_e8.astype("int64")
    tick = setup[setup.role == "tick"].drop_duplicates(KEY).set_index(KEY).reason
    out = []
    own = set(map(tuple, trades[KEY].values))
    for k, g in orders.groupby(KEY, sort=False):
        if k not in own:
            continue
        w, sym, sig = k
        z = L.t0_ms(w)
        lp = int(lvl.loc[k])
        tk = dict(x.split("=") for x in tick.loc[k].split(";") if "=" in x)
        e1p = g[(g.role == "e1") & (g.event == "place")].iloc[0]
        for lot in (0, 1):
            role = "e1" if lot == 0 else "e2"
            f = g[(g.role == role) & (g.event == "fill")]
            if f.empty:
                continue
            f = f.iloc[0]
            gl = g[g.lot == lot]
            takes = [int(gl[(gl.role == f"take{i}") & (gl.event == "place")].iloc[0].px_e8) for i in range(1, 9)]
            stop = int(gl[(gl.role == "stop") & (gl.event == "place")].iloc[0].px_e8)
            fills = gl[(gl.event == "fill") & (gl.role != role)].sort_values("ms", kind="stable")
            legs = [(int(r.ms) + z, int(r.px_e8), int(r.size_u), r.role.startswith("take")) for r in fills.itertuples()]
            xr = fills[~fills.role.str.startswith("take")]
            out.append({
                "win": w, "sym": sym, "sig_ms": int(sig), "lot": lot, "sig_abs": int(sig) + z, "entry_abs": int(f.ms) + z, "e": int(f.px_e8),
                "p0": int(e1p.px_e8) if lot == 0 else None, "note": f.note, "takes": takes, "stop": stop, "lp": lp, "size_u": int(f.size_u),
                "tick_e8": int(tk.get("tick_e8", 0)), "legs": legs, "xrole": xr.iloc[0].role if len(xr) else "", "xnote": xr.iloc[0].note if len(xr) else "",
                "trig_abs": int(xr.iloc[0].aux_ms) + z if len(xr) and int(xr.iloc[0].aux_ms) > 0 else (int(xr.iloc[0].ms) + z if len(xr) else 0),
            })
    return out
