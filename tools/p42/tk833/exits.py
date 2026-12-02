#!/usr/bin/env python3
"""TK-833 (PS-1130): every market exit and every lot-1 entry of the base R2 lots against the tape (tick store, read only).

Exit models of a short lot (engine path sim.rs:252-342 re-run by a copy of tools/p42/tk822/replica.py with the exit latency as a parameter):
  D4      first buyer-aggressor print with time >= trigger + 4 ms (engine base; must equal the engine order log)
  T0      on the trigger print if it is a buyer print, else the first buyer print after it (engine key latx=0)
  TX(W)   worst buyer print within [trigger, trigger + W ms], never better than T0; W = 0, 4, 50, 200
  D(W)    engine rule at latx = W (look-ahead: first buyer print >= trigger + W); W = 50, 200
  LB(W)   look-back proxy of the ask at arrival: last buyer print <= trigger + W; W = 4, 50, 200
Lot set = the base run (composition fixed). Writes tables `exits`, `entries` into /data/p42-tk833/tk833.sqlite.
"""
import sqlite3
import sys

import numba
import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
import lib822 as L  # noqa: E402
import lots as LT  # noqa: E402
import replica as R  # noqa: E402

import os  # noqa: E402

# run under the tape: root / variant / entry latency (ew = max(5, lat)) / table suffix; default - the base R2 run
BASE = os.environ.get("TK833_ROOT", "/data/p42-tk822/base")
VAR = os.environ.get("TK833_VAR", "r2")
LATV = int(os.environ.get("TK833_LAT", "4"))
EWV = max(5, LATV)
TAG = os.environ.get("TK833_TAG", "")
DB = "/data/p42-tk833/tk833.sqlite"
I64_MIN = -(2 ** 62)
WS = (0, 4, 50, 200)


@numba.njit(cache=True)
def sim2(t, px, bm, i0, p0f, ef, tps, stop_base, lp, rt_d, a_dist, r_dist, touched0, latx):
    """Frame prices (short: -px). -> (trig_i, exit_i, kind, takes_at_trigger, takes_at_exit); exit_i = -1: no exit in the data."""
    n_tp = tps.shape[0]
    next_tp = 0
    armed = False
    trail = I64_MIN
    maxp = p0f
    touched = touched0
    pend_due = -1
    kind = 3
    trig_i = -1
    nt_trig = 0
    for i in range(i0, t.shape[0]):
        ms = t[i]
        p = -px[i]
        if pend_due >= 0:
            if ms >= pend_due and not bm[i]:
                return trig_i, i, kind, nt_trig, next_tp
            while next_tp < n_tp and p > tps[next_tp]:
                next_tp += 1
            continue
        trail_lvl = trail if armed else I64_MIN
        sp = stop_base if stop_base > trail_lvl else trail_lvl
        hit = False
        if p <= sp:
            kind = 1 if trail_lvl > stop_base else 0
            hit = True
        else:
            while next_tp < n_tp and p > tps[next_tp]:
                next_tp += 1
            if p > maxp:
                maxp = p
            if not armed and maxp - ef >= a_dist:
                armed = True
            if armed and maxp - r_dist > trail:
                trail = maxp - r_dist
            if not touched and p >= lp:
                touched = True
            if touched:
                rtd = 0 if next_tp > 0 else rt_d
                if p <= lp - rtd:
                    kind = 2
                    hit = True
        if hit:
            trig_i = i
            nt_trig = next_tp
            if latx == 0 and not bm[i]:
                return trig_i, i, kind, nt_trig, next_tp
            pend_due = ms + latx
    return trig_i, -1, 3, nt_trig, next_tp


def money(e, size_u, takes, n_takes, xp):
    """Lot net on the engine notional (as replica.run_lot): maker takes + one taker exit leg at xp + 1 bp."""
    lots = [size_u * 50 // (100 * 8)] * 8
    rem = size_u - sum(lots[:n_takes])
    legs = [(takes[j], lots[j], True) for j in range(n_takes)] + [(xp + xp // 10_000, rem, False)]
    gross = 0.0
    fees = size_u / 1e6 * R.TAKER_BPS / 1e4
    for lpx, u, maker in legs:
        uu = u / 1e6
        gross += -uu * (lpx - e) / e
        fees += uu * (lpx / e) * (R.MAKER_BPS if maker else R.TAKER_BPS) / 1e4
    return gross - fees, rem


def load_orders(root, var="r2"):
    fr = []
    for w in L.WIN:
        df = pd.read_csv(f"{root}/{w}/{var}/short-orders.csv", keep_default_na=False)
        df["win"] = w
        fr.append(df)
    return pd.concat(fr, ignore_index=True)


def main():
    trades = L.load_trades(BASE, VAR)
    per = trades.set_index(LT.KEY).period.to_dict()
    xday = trades.set_index(LT.KEY).exit_date.to_dict()
    lots = LT.build_lots(trades, load_orders(BASE, VAR), LT.load_setup(BASE, VAR))
    lots.sort(key=lambda x: (x["sym"], x["entry_abs"]))
    tapes = R.Tapes()
    rows, ents, bad = [], [], 0
    for lt in lots:
        sym, ea, sa = lt["sym"], lt["entry_abs"], lt["sig_abs"]
        k = (lt["win"], sym, lt["sig_ms"])
        if lt["p0"] is None or lt["lot"] == 1:
            t, px, q, bm = tapes.span(sym, ea - EWV - 5, ea)
            ls = R.last_seller(t, px, bm, ea, cap=EWV)
            p0 = ls[0] if ls else None
            if p0 is None or p0 - p0 // 10_000 != lt["e"]:
                c = [p for p in range(lt["e"] * 10_000 // 9_999 - 2, lt["e"] * 10_000 // 9_999 + 3) if p - p // 10_000 == lt["e"]]
                p0 = c[0] if c else None
        else:
            p0 = lt["p0"]
        e, takes, lp, size_u = lt["e"], lt["takes"], lt["lp"], lt["size_u"]
        a_dist, _, _ = R.ladder_units(e, takes)
        rt_d = lp * 200 // 100_000
        tps = np.array([-x for x in takes], np.int64)
        days = 2
        while True:
            t, px, q, bm = tapes.span(sym, sa - 10, (ea // R.DAY_MS + days) * R.DAY_MS - 1)
            i0 = int(np.searchsorted(t, ea, "right"))
            j0 = int(np.searchsorted(t, sa, "left"))
            touched0 = bool(np.any(px[j0:i0] <= lp))
            arg = (t, px, bm, i0, -p0, -e, tps, -lt["stop"], -lp, rt_d, a_dist, a_dist, touched0)
            tr4, x4, kind, nt_tr, nt4 = sim2(*arg, 4)
            if x4 >= 0 or days > 40:
                break
            days += 8
        if lt["lot"] == 0:
            # entry proxy of the engine: last seller print <= signal + 4 ms not older than 5 ms; alternatives on the tape
            s_idx = np.flatnonzero(bm[: int(np.searchsorted(t, sa + LATV, "right"))])
            pr = int(s_idx[-1]) if len(s_idx) else -1
            fs = R.first_seller(t, px, bm, sa)
            fa = R.first_seller(t, px, bm, sa + LATV)
            ents.append({"win": k[0], "sym": sym, "sig_ms": k[2], "period": per[k], "note": lt["note"], "p0": p0, "size_u": size_u,
                         "proxy_dt": int(t[pr] - sa) if pr >= 0 else None, "proxy_px": int(px[pr]) if pr >= 0 else None,
                         "fs_dt": fs[0] - sa if fs else None, "fs_px": fs[1] if fs else None, "fa_dt": fa[0] - sa if fa else None, "fa_px": fa[1] if fa else None})
        if x4 < 0:
            continue
        tr0, x0, kind0, _, nt0 = sim2(*arg, 0)
        net4, rem4 = money(e, size_u, takes, nt4, int(px[x4]))
        net0, rem0 = money(e, size_u, takes, nt0, int(px[x0]))
        eng = [(a, b, c) for a, b, c, _ in lt["legs"]]
        xleg = eng[-1] if eng else None
        ok = xleg is not None and xleg[0] == int(t[x4]) and xleg[1] == int(px[x4]) + int(px[x4]) // 10_000 and xleg[2] == rem4
        bad += not ok
        r = {"win": k[0], "sym": sym, "sig_ms": k[2], "lot": lt["lot"], "period": per[k], "exit_date": str(xday[k]), "kind": R.KIND[kind], "size_u": size_u, "e": e,
             "tick_e8": lt["tick_e8"], "trig_ms": int(t[tr4]), "trig_px": int(px[tr4]), "trig_bm": bool(bm[tr4]), "same_ms_after": int(np.searchsorted(t, t[tr4], "right") - tr4 - 1),
             "d4_ms": int(t[x4]), "d4_px": int(px[x4]), "d4_takes": nt4, "t0_ms": int(t[x0]), "t0_px": int(px[x0]), "t0_takes": nt0, "takes_trig": nt_tr,
             "net_d4": net4 * L.MULT, "net_t0": net0 * L.MULT, "rem_usd": rem4 / 1e6 * L.MULT, "eng_ok": bool(ok)}
        for w in WS:
            hi = int(np.searchsorted(t, t[tr4] + w, "right"))
            b = np.flatnonzero(~bm[tr4:hi]) + tr4
            wpx = max(int(px[x0]), int(px[b].max())) if len(b) else int(px[x0])
            r[f"tx{w}_px"] = wpx
            r[f"net_tx{w}"] = money(e, size_u, takes, nt0, wpx)[0] * L.MULT
            if w:
                # LB(W): look-back proxy of the ask at arrival - last buyer print with time <= trigger + W (from the trigger print on); none - the T0 print
                lpx = int(px[b[-1]]) if len(b) else int(px[x0])
                r[f"lb{w}_px"] = lpx
                r[f"net_lb{w}"] = money(e, size_u, takes, nt0, lpx)[0] * L.MULT
        for w in (50, 200):
            # D(W): engine rule at latx = W - first buyer print with time >= trigger + W, takes keep filling in the wait
            _, xw, _, _, ntw = sim2(*arg, w)
            if xw < 0:
                xw, ntw = x4, nt4
            r[f"d{w}_px"], r[f"d{w}_ms"] = int(px[xw]), int(t[xw])
            r[f"net_d{w}"] = money(e, size_u, takes, ntw, int(px[xw]))[0] * L.MULT
        rows.append(r)
    df, en = pd.DataFrame(rows), pd.DataFrame(ents)
    con = sqlite3.connect(DB)
    df.to_sql("exits" + TAG, con, if_exists="replace", index=False)
    en.to_sql("entries" + TAG, con, if_exists="replace", index=False)
    con.commit()
    print(f"lots {len(lots)} market exits {len(df)} engine-leg mismatch {bad}; entries {len(en)}")
    print("SELF-CHECK", "OK" if bad == 0 else "FAILED - do not read")


if __name__ == "__main__":
    main()
