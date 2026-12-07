#!/usr/bin/env python3
"""TK-934: the coin's short liquidations after the entry as an EXIT (or stop → entry) of the P-42 short — counterfactual from the engine fills.

  python cf.py gate                     CF gate (TK-932) + fee gate + trade counts per base / period (no outcome split)
  python cf.py thr <out.json>           outcome-free thresholds: coin controls (TK-931: same coin, signal − 1 d / − 7 d, 60 min) and market random hours
  python cf.py need <plan.csv>          all-symbol hours the far parts of the H10 cells need that TK-931 did not download (extract.py plan)
  python cf.py run <thr.json> <out dir> the prereg rules on c0 / cn / c5n → rows.csv (one row per base × rule × trade)

Exit at decision ms t_d (the event time of the liquidation that crosses X): every engine fill of the trade at window ms ≥ T = the next minute start is replaced by a
market close of that size at the open of that minute × (1 + 1 bp) with the taker fee (the replaced fills' fees given back); a lot entered at ≥ T is dropped (its net).
Stop → entry (BE): per lot open at t_d, the first minute k ≥ next minute whose high reaches the lot entry E: the lot's fills from k on are replaced by a close at
max(E, open_k) × (1 + 1 bp) + taker fee, except fills inside minute k below E (assumed first: the price passes them on the way up). Funding is not re-computed.
"""
import collections
import json
import math
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib as L  # noqa: E402

TAKER_ROLES = {"e1", "e2", "stop", "rt"}


def fee(role, px, sz, E):
    return (L.FEE_T if role in TAKER_ROLES else L.FEE_M) * sz * px / E


def lots_of(t):
    """{lot: (E px_e8, entry window ms, [(role, ms, px, sz)] closing fills)}"""
    out = {}
    for lot, ev in t["fills"].items():
        ent = [f for f in ev if f[0] in ("e1", "e2")]
        if not ent:
            continue
        out[lot] = (ent[0][3], ent[0][2], [(f[0], f[2], f[3], f[4]) for f in ev if f[0] not in ("e1", "e2")], ent[0][4])
    return out


def cf_exit(t, T, P):
    """Δ engine units of closing the open size at window ms T at price P (e8)."""
    d = 0.0
    for lot, (E, te, fl, _) in lots_of(t).items():
        if te >= T:
            d -= t["nets"].get(lot, 0.0)
            continue
        for role, m, px, sz in fl:
            if m < T:
                continue
            d += sz * (px - P) / E + fee(role, px, sz, E) - L.FEE_T * sz * P / E
    return d


def cf_be(t, td, F):
    """Δ of moving every open lot's stop to its entry at window ms td (F = window bars). Returns (Δ, n lots changed, ambiguous minutes)."""
    d, nch, amb = 0.0, 0, 0
    m0 = td // L.MIN + 1
    for lot, (E, te, fl, _) in lots_of(t).items():
        if te > td or not fl:
            continue
        last = max(m for _, m, _, _ in fl)
        k = None
        for kk in range(m0, min(last // L.MIN + 1, F.shape[1] - 1) + 1):
            if F[0, kk] and F[1, kk] >= E:
                k = kk
                break
        if k is None:
            continue
        P = max(E, int(F[0, k])) * (1 + L.SLIP)
        Tk = k * L.MIN
        rest = 0.0
        for role, m, px, sz in fl:
            if m < Tk:
                continue
            if m < Tk + L.MIN and px < E:
                amb += 1
                continue
            rest += sz
            d += sz * (px - P) / E + fee(role, px, sz, E) - L.FEE_T * sz * P / E
        nch += rest > 0
    return d, nch, amb


def cmd_gate():
    present, ok_all, ok_coin, first = L.coverage()
    print("first covered hour", L.tstr(first))
    for name, cell in L.BASES:
        tr = L.load(cell, first)
        n = bad = 0
        worst = wf = 0.0
        badf = 0
        for t in tr:
            lots = lots_of(t)
            # fee gate: Σ fees of all fills = trade fees
            fs = sum(fee(f[0], f[3], f[4], lots[lot][0]) for lot, ev in t["fills"].items() for f in ev if lot in lots)
            wf = max(wf, abs(fs - t["fees"]))
            badf += abs(fs - t["fees"]) > 1e-4
            if 1 in t["fills"] or 0 not in lots:
                continue
            E, te, fl, _ = lots[0]
            # CF gate: close lot 1 at its entry price right after its fill → Δ = −gross − (exit fees − taker fee at E)
            d = cf_exit(t, te + 1, E)
            exp = -t["gross"] + sum(fee(r, px, sz, E) for r, m, px, sz in fl if m >= te + 1) - sum(L.FEE_T * sz for r, m, px, sz in fl if m >= te + 1)
            err = abs(d - exp)
            n += 1
            worst = max(worst, err)
            bad += err > 1e-6
        per = collections.Counter(t["period"] for t in tr)
        # tick reader gate: the last tick of the minute after the entry = the window bar close
        import ticks as TK
        tg = [0, 0, 0]
        for t in tr:
            F = L.bars(t["w"], t["sym"])
            k = (t["ent"] - t["t0"]) // L.MIN + 1
            dd = TK.day(t["sym"], L.dstr(t["t0"] + k * L.MIN))
            if F is None or dd is None or k >= F.shape[1]:
                tg[2] += 1
                continue
            a_ = t["t0"] + k * L.MIN
            i = np.searchsorted(dd[0], a_ + L.MIN, "left") - 1
            if i < 0 or dd[0][i] < a_:
                tg[2] += 1
                continue
            tg[0] += 1
            tg[1] += int(dd[1][i]) != int(F[3, k])
        print(f"{name}: tick gate {tg[0]} minutes, {tg[1]} last-tick != bar close, {tg[2]} without ticks")
        print(f"{name}: trades {dict(per)}; CF gate {n} single-lot trades, {bad} bad, worst {worst:.2e}; fee gate {len(tr)} trades, {badf} off > 1e-4, worst {wf:.2e}")


def cmd_thr(out):
    present, ok_all, ok_coin, first = L.coverage()
    liq = L.liquidations()
    idx = L.Index(liq)
    res = {"coin": {}, "market": {}}
    # coin controls: unique signals of the three bases, same coin at sig − 1 d and − 7 d, window [t − 60 min, t]
    sigs = set()
    for _, cell in L.BASES:
        sigs |= {(t["sym"], t["sig"]) for t in L.load(cell, first, fills=False)}
    wins = []
    for sym, s in sorted(sigs):
        for lag in (L.DAY, 7 * L.DAY):
            t = s - lag
            hs = range((t - 60 * L.MIN) // L.H, t // L.H + 1)
            if all(h * L.H in present and (h * L.H in ok_all or (h * L.H, sym) in ok_coin) for h in hs):
                wins.append((sym, t - 60 * L.MIN, t))
    for W in (10, 60, 300):
        mx = []
        for sym, a, b in wins:
            arr = idx.get(sym, "BUY")
            if arr is None:
                mx.append(0.0)
                continue
            tt, _, _, v = arr
            i0, i1 = np.searchsorted(tt, a, "left"), np.searchsorted(tt, b, "right")
            if i1 <= i0:
                mx.append(0.0)
                continue
            x, vv = tt[i0:i1], v[i0:i1]
            c = np.concatenate([[0.0], np.cumsum(vv)])
            lo = np.searchsorted(x, x - W * 1000, "right")
            mx.append(float((c[1:] - c[lo]).max()))
        mx = np.array(mx)
        res["coin"][str(W)] = {"n_windows": len(mx), "share_any": float((mx > 0).mean()),
                               **{f"p{q}": float(np.quantile(mx, q / 100)) for q in (50, 75, 90, 97)}}
    # market: 300 random covered hours (TK-931 sample), all USDT symbols, BUY side
    samp = [int(x) for x in L.hour_ms(pd.Series(open(f"{L.LIQ}/plan0.csv.sample").read().split("\n")))]
    samp = [h for h in samp if h in present and h in ok_all]
    mk = liq[liq.side == "BUY"].sort_values("trade_time")
    tt, v = mk.trade_time.to_numpy(np.int64), mk.notional.to_numpy()
    c = np.concatenate([[0.0], np.cumsum(v)])
    for W in (5, 60):
        vals = []
        for h in samp:
            if W == 60:
                ends = [h + L.H]
            else:
                ends = [h + k * L.MIN for k in range(W, 61)]
            s = [c[np.searchsorted(tt, e, "left")] - c[np.searchsorted(tt, e - W * L.MIN, "left")] for e in ends]
            vals.append(max(s))
        vals = np.array(vals)
        res["market"][str(W)] = {"n_hours": len(vals), **{f"p{q}": float(np.quantile(vals, q / 100)) for q in (50, 75, 90, 97, 99)}}
    json.dump(res, open(out, "w"), indent=1)
    print(json.dumps(res, indent=1))


def cmd_need(out):
    present, ok_all, ok_coin, first = L.coverage()
    need = set()
    for _, cell in L.BASES:
        for t in L.load(cell + "f50s25t24", first, fills=False):
            for h in range((t["ent"] - 60 * L.MIN) // L.H, t["ext"] // L.H + 1):
                need.add(h * L.H)
    miss = sorted(h for h in need if h in present and h not in ok_all)
    dead = sum(1 for h in need if h not in present)
    with open(out, "w") as f:
        f.write("kind,hour,symbol,why\n")
        for h in miss:
            f.write(f"all,{L.tstr(h)[:13]},,far\n")
    print(f"far-part hours {len(need)}, have {len(need) - len(miss) - dead}, missing {len(miss)}, dead stream {dead}")


def cmd_run(thr, out):
    os.makedirs(out, exist_ok=True)
    th = json.load(open(thr))
    present, ok_all, ok_coin, first = L.coverage()
    idx = L.Index(L.liquidations())
    cells = [(f"W{W}X{q}", int(W) * 1000, th["coin"][W][q]) for W in ("10", "60", "300") for q in ("p50", "p90")] + [("Xany", 1000, 0.0)]  # PS-1206
    import ticks as TK
    keep = []
    rows = []
    for name, cell in L.BASES:
        for t in L.load(cell, first):
            hs = range(t["ent"] // L.H, t["ext"] // L.H + 1)
            cov = all(h * L.H in present and (h * L.H in ok_all or (h * L.H, t["sym"]) in ok_coin) for h in hs)
            lots = lots_of(t)
            base = dict(base=name, w=t["w"], sym=t["sym"], sig=t["sig"], ent=t["ent"], ext=t["ext"], day=t["day"], period=t["period"], kind=t["kind"],
                        takes=t["takes"], usd=t["usd"], cov=int(cov), lot2=int(1 in lots))
            line = "stop" if t["kind"] == "stop" else ("minus" if t["usd"] <= 0 else "win")
            base["line"] = line
            E1 = lots[0][0] if 0 in lots else None
            stop_ms = [m + t["t0"] for lot in lots.values() for r, m, px, sz in lot[2] if r == "stop"]
            stop_px = [px for lot in lots.values() for r, m, px, sz in lot[2] if r == "stop"]
            F = L.bars(t["w"], t["sym"])
            arr = idx.get(t["sym"], "BUY")
            for cname, Wms, X in cells:
                r = dict(base, cell=cname, trig=0, dE=0.0, dB=0.0)
                if cov and F is not None and E1 is not None:
                    hit = L.first_cross(arr, t["ent"], t["ext"], X, Wms)
                    if hit is not None:
                        _, tt, ev, rc, s = hit
                        for tag, td_abs in (("", max(ev, tt)), ("_rc", max(rc, tt))):
                            td = td_abs - t["t0"]
                            m = td // L.MIN + 1
                            if td_abs >= t["ext"] or m >= F.shape[1] or not F[0, m]:
                                if tag == "":
                                    break
                                continue
                            P = int(F[0, m]) * (1 + L.SLIP)
                            dE = cf_exit(t, m * L.MIN, P) * L.USD
                            if tag == "":
                                dB, nch, amb = cf_be(t, td, F)
                                r.update(trig=1, t_liq=tt, t_dec=td_abs, t_rc=rc, wsum=s, dE=dE, dB=dB * L.USD, B_lots=nch, B_amb=amb,
                                         exit_bp=(P / E1 - 1) * 1e4, dec_s_after_ent=(td_abs - t["ent"]) / 1000)
                                if stop_ms:
                                    r["s_before_stop"] = (min(stop_ms) - td_abs) / 1000
                                    r["stop_bp"] = (min(stop_px) / E1 - 1) * 1e4
                            else:
                                r["dE_rc"] = dE
                        if r["trig"]:
                            # sensitivity (PS-1205): exit at the first futures tick after the decision + 1 bp
                            tk = TK.first_after(t["sym"], r["t_dec"])
                            if tk is not None:
                                r["dE_tk"] = cf_exit(t, tk[0] - t["t0"], tk[1] * (1 + L.SLIP)) * L.USD
                                r["tk_lag_ms"] = tk[0] - r["t_dec"]
                                r["exit_bp_tk"] = (tk[1] / E1 - 1) * 1e4
                rows.append(r)
            keep.append((base, t, cov, F, E1))
    # PS-1206 placebo: price-only exit at entry + Y bp, Y = median exit bp of the Xany E triggers per base × period
    df = pd.DataFrame(rows)
    Y = df[(df.cell == "Xany") & (df.trig == 1)].groupby(["base", "period"]).exit_bp.median().to_dict()
    for base, t, cov, F, E1 in keep:
        r = dict(base, cell="placebo", trig=0, dE=0.0, dB=0.0)
        y = Y.get((base["base"], t["period"]))
        if cov and F is not None and E1 is not None and y is not None:
            r["Y"] = y
            a, b = (t["ent"] - t["t0"]) // L.MIN, (t["ext"] - t["t0"]) // L.MIN
            for k in range(a + 1, min(b, F.shape[1] - 2) + 1):
                if F[0, k] and F[1, k] >= E1 * (1 + y / 1e4):
                    if (k + 1) * L.MIN + t["t0"] < t["ext"] and F[0, k + 1]:
                        P = int(F[0, k + 1]) * (1 + L.SLIP)
                        r.update(trig=1, dE=cf_exit(t, (k + 1) * L.MIN, P) * L.USD, exit_bp=(P / E1 - 1) * 1e4)
                    break
        rows.append(r)
    pd.DataFrame(rows).to_csv(f"{out}/rows.csv", index=False)
    print("rows", len(rows))


if __name__ == "__main__":
    {"gate": cmd_gate, "thr": cmd_thr, "need": cmd_need, "run": cmd_run}[sys.argv[1]](*sys.argv[2:])
