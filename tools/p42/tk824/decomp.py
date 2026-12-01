#!/usr/bin/env python3
"""TK-824 step 1: per-lot decomposition of the 547 R2 trades (840 lots) from the engine order log and the tape.

  python3 decomp.py            (srv, about 2 min, one core; reads /data/p42-tk822/base, writes tables `lots`, `lot_path`)

Per lot (750 $): legs money (takes / final exit), exit kind (rt = return to level, trail, stop), and from the tape
(tick store, read only): favourable / adverse move of a short during the lot life and the trade life, and after the
lot's final exit within 15 / 30 / 60 min (trough, peak, price at the end of the window, 1 bp slip on a later exit as on
the real one). `lot_path` keeps the price at fixed minutes after the lot entry (untouched-trade and stop analysis).
All money is in $ on the 1 500 $ position (lot = 750 $). No engine run, no strategy variant is computed here.
"""
import sys

import numpy as np
import pandas as pd

import lib824 as G
from lib824 import L, LOTS

import replica as R  # noqa: E402  (TK-822: tape cache only)

POST = (15, 30, 60)
GRID = (1, 2, 5, 10, 15, 30, 60, 120, 240, 480, 1440)
MIN = 60_000


def main():
    tr = G.load_trades()
    od = G.load_orders()
    su = G.load_setup()
    lots = LOTS.build_lots(tr, od, su)
    tix = tr.set_index(G.KEY)
    last_exit = {}
    for lt in lots:
        k = (lt["win"], lt["sym"], lt["sig_ms"])
        last_exit[k] = max(last_exit.get(k, 0), max(x[0] for x in lt["legs"]))
    # rt order placement = moment the level was touched (order log), per lot
    tch = od[(od.role == "rt") & (od.event == "place")].groupby(G.KEY + ["lot"]).ms.min()
    tapes = R.Tapes(keep=6)
    rows, path = [], []
    lots.sort(key=lambda x: (x["sym"], x["entry_abs"]))
    for n, lt in enumerate(lots):
        k = (lt["win"], lt["sym"], lt["sig_ms"])
        t = tix.loc[k]
        z = L.t0_ms(lt["win"])
        e = lt["e"]
        s_usd = lt["size_u"] / 1e6 * G.MULT
        legs = lt["legs"]
        xms = max(x[0] for x in legs)
        fin = [x for x in legs if not x[3]]
        x_px = fin[-1][1]
        rem_usd = sum(x[2] for x in fin) / 1e6 * G.MULT
        gross_take = sum(x[2] / 1e6 * (e - x[1]) / e for x in legs if x[3]) * G.MULT
        gross_exit = sum(x[2] / 1e6 * (e - x[1]) / e for x in fin) * G.MULT
        fees = lt["size_u"] / 1e6 * R.TAKER_BPS / 1e4 + sum(x[2] / 1e6 * (x[1] / e) * (R.MAKER_BPS if x[3] else R.TAKER_BPS) / 1e4 for x in legs)
        fees *= G.MULT
        T = last_exit[k]
        a = lt["entry_abs"]
        hi_t = max(xms, T) + max(POST) * MIN
        end = max(hi_t, a + GRID[-1] * MIN)
        tt, px, q, bm = tapes.span(lt["sym"], a, end)
        i0 = int(np.searchsorted(tt, a, "right"))
        ix = int(np.searchsorted(tt, xms, "right"))
        iT = int(np.searchsorted(tt, T, "right"))
        seg = px[i0:ix] if ix > i0 else np.array([e])
        segT = px[i0:iT] if iT > i0 else np.array([e])
        mn, mx = int(seg.min()), int(seg.max())
        i_mn = i0 + int(seg.argmin()) if ix > i0 else i0
        r = {
            "win": lt["win"], "sym": lt["sym"], "sig_ms": lt["sig_ms"], "lot": lt["lot"] + 1, "period": t.period, "day": str(t.entry_date),
            "entry_abs": a, "exit_abs": xms, "trade_exit_abs": T, "e": e, "lp": lt["lp"], "stop_px": lt["stop"], "take1": lt["takes"][0], "x_px": x_px,
            "kind": lt["xnote"] or lt["xrole"], "trade_kind": t.kind, "n_takes": sum(1 for x in legs if x[3]),
            "size_usd": s_usd, "rem_usd": rem_usd, "gross_take": gross_take, "gross_exit": gross_exit, "fees": fees,
            "net": gross_take + gross_exit - fees, "hold_min": (xms - a) / MIN,
            "natr_pct": (e - lt["takes"][0]) / e * 100, "e_lvl_pct": (e - lt["lp"]) / lt["lp"] * 100,
            "touch_min": (int(tch.get(k + (lt["lot"],), -1)) + z - a) / MIN if k + (lt["lot"],) in tch.index else -1.0,
            "mfe_lot": s_usd * (e - mn) / e, "mae_lot": s_usd * (mx - e) / e, "mfe_trade": s_usd * (e - int(segT.min())) / e,
            "mfe_min": (int(tt[i_mn]) - a) / MIN if ix > i0 else 0.0, "min_px": mn, "max_px": mx,
        }
        for w in POST:
            j = int(np.searchsorted(tt, xms + w * MIN, "right"))
            sg = px[ix:j]
            if len(sg) == 0:
                r[f"fav{w}"] = r[f"adv{w}"] = r[f"drift{w}"] = 0.0
                r[f"ext{w}"] = 0.0
                continue
            r[f"fav{w}"] = rem_usd * max(0, x_px - int(sg.min())) / e
            r[f"adv{w}"] = rem_usd * max(0, int(sg.max()) - x_px) / e
            pw = int(sg[-1])
            r[f"drift{w}"] = rem_usd * (x_px - (pw + pw // 10_000)) / e
            # new low below the lot-life low inside the window, on the full lot (move the whole lot never saw)
            r[f"ext{w}"] = s_usd * max(0, mn - int(sg.min())) / e
        rows.append(r)
        for g in GRID:
            j = int(np.searchsorted(tt, a + g * MIN, "right"))
            sg = px[i0:j]
            if len(sg) == 0:
                continue
            path.append((lt["win"], lt["sym"], lt["sig_ms"], lt["lot"] + 1, g, int(sg[-1]), int(sg.min()), int(sg.max())))
        if n % 100 == 0:
            print(n, len(lots), file=sys.stderr, flush=True)
    df = pd.DataFrame(rows)
    # check: lots rebuilt from the order log add up to the engine trades
    chk = df.groupby(G.KEY).net.sum().reset_index().merge(tr[G.KEY + ["net", "funding"]], on=G.KEY, suffixes=("_lot", ""))
    dmax = float((chk.net_lot - (chk.net - chk.funding) * G.MULT).abs().max())
    print(f"lots {len(df)} trades {len(chk)} max |lot sum - engine net| = {dmax:.6f} $; sum net lots {df.net.sum():.2f}")
    G.put("lots", df)
    G.put("lot_path", pd.DataFrame(path, columns=G.KEY + ["lot", "min_after", "px", "min_px", "max_px"]))
    G.put("trades", tr.assign(usd=tr.net * G.MULT, day=tr.entry_date.astype(str)).drop(columns=["entry_date", "exit_date"]))


if __name__ == "__main__":
    main()
