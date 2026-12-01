"""TK-816: realism of execution for R2 — per-order fill prices from the Binance tape (6 scenarios of PS-1109), per-trade recompute, DB tables.
Run on srv: python3 -I exec_audit.py build   -> /data/p42-tk816/tk816.sqlite (orders, trades)
            python3 -I exec_audit.py report  -> markdown tables (from the DB only)"""
import collections, os, sqlite3, sys, math, json
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import recon as R
from tape import Tape

DB = "/data/p42-tk816/tk816.sqlite"
SCALE = 3.0                                   # 500 $ position of the engine -> 1 500 $ (preferences п. 42)
SCEN = {  # name: (model, L ms, W ms)
    "A0": ("engine", 4, 0), "A1": ("single", 100, 0), "A2": ("single", 200, 0),
    "A3": ("walk", 4, 2000), "A4": ("walk", 200, 2000), "A5": ("walk", 300, 5000),
}
TARIFF = {"F0": (R.TAKER_BPS, R.MAKER_BPS), "F1": (5.0, 2.0), "F2": (4.5, 1.8)}   # taker, maker bps
TAKE_L = 200
COST = ["A1c", "A2c", "A3c", "A4c", "A5c"]          # post-hoc (PS-1109 amendment): cost-only - never take credit for a better price than the engine's
BSC = {  # post-hoc (PS-1111): per order type (model, L ms, W ms); "*" = default
    "B1": {"*": ("walk", 25, 100)},
    "B2": {"e1": ("walk", 200, 100), "*": ("walk", 25, 100)},
    "B2b": {"e1": ("walk", 300, 100), "*": ("walk", 25, 100)},
}
ALLS = list(SCEN) + COST + list(BSC)

def last_print_before(tp, A):
    t, p, q, bm = tp.span(A - 3_600_000, A - 1)
    return int(p[-1]) if len(t) else None

def fill_price(tp, A, q_usd, sell, model, W):
    """-> (px e8 float, flag). sell: entry short (hits bids = seller-aggressor prints, bm=True); else buy (buyer-aggressor, bm=False)."""
    horizon = W if model == "walk" else 60_000
    t, p, q, bm = tp.span(A, A + horizon)
    if len(t) == 0:
        lp = last_print_before(tp, A)
        return (float(lp), "empty") if lp is not None else (None, "nodata")
    side = bm if sell else ~bm
    ps, qs = p[side].astype(np.float64), q[side]
    worst = float(p.min() if sell else p.max())
    if model == "single":
        if len(ps):
            return float(ps[0]), "ok"
        return worst, "cap"
    if not len(ps):
        return worst, "cap"
    nt = ps / 1e8 * qs                                  # $ per print
    cum = np.cumsum(nt)
    if cum[-1] >= q_usd:
        k = int(np.searchsorted(cum, q_usd, "left"))     # first index where cum >= Q
        take = nt[:k + 1].copy()
        take[k] -= cum[k] - q_usd
        return float((ps[:k + 1] * take).sum() / q_usd), "ok"
    rest = q_usd - cum[-1]
    return float(((ps * nt).sum() + worst * rest) / q_usd), "cap"

def lot_net(entry_px, u_entry, legs, taker, maker):
    g, f = R.lot_money(entry_px, u_entry, legs, taker, maker)
    return g - f

def build():
    rows_o, rows_t = [], []
    for w in R.WIN:
        orders, trades = R.load_orders(w), R.load_trades(w)
        base = R.base_ms(w)
        tapes = {}
        for k in sorted(trades, key=lambda x: (x[0], x[2])):
            sym = k[0]
            tp = tapes.setdefault(sym, Tape(sym))
            lots = R.build_lots(orders[k])
            tr = trades[k]
            # orders to correct: (lot, idx or 'entry', type, sell, trigger_abs, q_usd, engine px)
            todo = []
            for lot, L in sorted(lots.items()):
                e = L["entry"]
                if e["role"] in R.ENTRY_ROLES:
                    trig = e["trig"] if e["trig"] else k[2]            # e1: signal print time (= sig_ms); e2: trigger print
                    todo.append((lot, -1, e["role"], True, trig, e["u"] / 1e6 * SCALE, e["px"], e["ms"]))
                for i, l in enumerate(L["legs"]):
                    if not l["maker"]:
                        trig = l["trig"] if l["trig"] else l["ms"] - 4
                        otype = "%s:%s" % (l["kind"], l["note"]) if l["kind"] == "stop" else l["kind"]
                        todo.append((lot, i, otype, False, trig, l["u"] / 1e6 * SCALE, l["px"], l["ms"]))
            # price per scenario
            price = {}                                                # (lot, idx) -> {S: px}
            for (lot, i, otype, sell, trig, qd, pxe, msf) in todo:
                d = {"A0": float(pxe)}
                fl = {}
                for S, (model, Lm, W) in SCEN.items():
                    if S == "A0":
                        continue
                    px, flag = fill_price(tp, base + trig + Lm, qd, sell, model, W)
                    d[S] = px if px is not None else float(pxe)
                    fl[S] = flag
                for S in ("A1", "A2", "A3", "A4", "A5"):
                    d[S + "c"] = min(d["A0"], d[S]) if sell else max(d["A0"], d[S])
                for S, cfg in BSC.items():
                    model, Lm, W = cfg.get(otype, cfg["*"])
                    px, flag = fill_price(tp, base + trig + Lm, qd, sell, model, W)
                    d[S] = px if px is not None else float(pxe)
                    fl[S] = flag
                ta, pa, qa, ba = tp.span(base + trig + 200, base + trig + 200 + 2000)
                sd = ba if sell else ~ba
                v2 = float((pa[sd] / 1e8 * qa[sd]).sum()) if len(ta) else 0.0
                price[(lot, i)] = d
                rows_o.append(dict(win=w, sym=sym, level=k[1], sig_ms=k[2], lot=lot, idx=i, otype=otype, sell=int(sell), q_usd=qd, trig_ms=trig, fill_ms=msf, day=tr["day"].isoformat(),
                                   vside_2s=v2, **{"px_" + S: d[S] for S in ALLS}, **{"fl_" + S: fl.get(S, "") for S in list(SCEN) + list(BSC)},
                                   **{"bps_" + S: ((d["A0"] - d[S]) if sell else (d[S] - d["A0"])) / d["A0"] * 1e4 for S in ALLS}))
            # recompute: every scenario x tariff, plus marginal by order type for A1..A5 at F0
            rec = dict(win=w, sym=sym, level=k[1], sig_ms=k[2], day=tr["day"].isoformat(), kind=tr["kind"], funding=tr["funding"], net_engine=tr["net"], entry_ms=tr["entry_ms"], exit_ms=tr["exit_ms"])
            types = sorted({t[2] for t in todo})
            def total(S, tf, only=None):
                taker, maker = TARIFF[tf]
                s = tr["funding"]
                for lot, L in lots.items():
                    e = L["entry"]
                    if e["role"] in R.ENTRY_ROLES:
                        ep = price[(lot, -1)][S] if (only is None or only == e["role"]) else e["px"]
                    else:
                        ep = e["px"]
                    legs = []
                    for i, l in enumerate(L["legs"]):
                        px = l["px"]
                        if not l["maker"] and (lot, i) in price:
                            ot = "%s:%s" % (l["kind"], l["note"]) if l["kind"] == "stop" else l["kind"]
                            if only is None or only == ot:
                                px = price[(lot, i)][S]
                        legs.append(dict(l, px=px))
                    s += lot_net(ep, e["u"], legs, taker, maker)
                return s
            for S in ALLS:
                for tf in TARIFF:
                    rec["net_%s_%s" % (S, tf)] = total(S, tf)
            for S in ("A1", "A2", "A3", "A4", "A5") + tuple(COST) + tuple(BSC):
                for ty in types:
                    rec["mg_%s__%s" % (S, ty)] = total(S, "F0", only=ty) - rec["net_A0_F0"]
            assert abs(rec["net_A0_F0"] - tr["net"]) < 3e-5, (k, rec["net_A0_F0"], tr["net"])
            rows_t.append(rec)
        print(w, "done", len(trades), flush=True)
    return rows_o, rows_t

def write_db(rows_o, rows_t):
    import pandas as pd
    if os.path.exists(DB):
        os.remove(DB)
    con = sqlite3.connect(DB)
    pd.DataFrame(rows_o).to_sql("orders", con, index=False)
    dft = pd.DataFrame(rows_t)
    dft.to_sql("trades", con, index=False)
    con.close()

if __name__ == "__main__":
    if sys.argv[1] == "build":
        o, t = build()
        write_db(o, t)
        print("orders", len(o), "trades", len(t))
