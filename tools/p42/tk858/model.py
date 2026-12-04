#!/usr/bin/env python3
"""TK-858 phase 2 (MODEL, srv): structure stops on the 429 trades of the base В-254, what-if on the Binance tape (lib858.simulate).

  python3 model.py -> /data/p42-tk858/model.json, model.md, model-trades.csv

Every rule gives a COMMON stop price for both lots (unless per-lot), defined only from data known at its activation time (causal):
bars are 1m bars from aggTrades; a candle's high is used only from its close. Buffer b = 0,1 % of the lot-1 entry above the structure.
Cap: 3 % per lot from the lot's entry (owner 04.12 «максимально допустимый стоп на одну пачку - 3 процента»); stop ≥ entry + 1e-8.
Short: stop ABOVE. Money lev 3 (× 3 of engine $), % of the 500 $ margin. Periods: A 01.01–24.09, B 25.09–24.11, F 25.11–02.12 (forward).
"""
import csv
import json
import sys

import numpy as np

sys.path.insert(0, "/data/p42-tk858/code")
import lib858 as L  # noqa: E402

OUT = "/data/p42-tk858"
B = 0.001      # buffer above the structure, share of lot-1 entry
CAP = 3000     # % x1000


def touch_ms(tr):
    i = np.nonzero(tr.p <= tr.L)[0]
    return int(tr.t[i[0]]) if len(i) else None


def atr5(tr, m):
    """mean high-low of the 12 closed clock 5m candles before minute m (price e8)."""
    c0 = m - m % 5
    r = []
    for k in range(1, 13):
        h, lo = tr.H(c0 - 5 * k, c0 - 5 * (k - 1)), tr.Lo(c0 - 5 * k, c0 - 5 * (k - 1))
        if h is not None:
            r.append(h - lo)
    return float(np.mean(r)) if r else 0.0


def pivot(tr, m, k, step, back):
    """last pivot high on `step`-minute clock candles, confirmed before minute m, above lot-1 entry, within `back` minutes."""
    c0 = m - m % step
    hs = []
    for j in range(back // step, 0, -1):
        a = c0 - j * step
        hs.append((a, tr.H(a, a + step)))
    best = None
    for i in range(k, len(hs) - k):
        a, h = hs[i]
        if h is None or h <= tr.e1:
            continue
        win = [x[1] for x in hs[i - k:i + k + 1] if x[1] is not None]
        if h >= max(win):
            best = h
    return best


def rules():
    """name -> fn(tr) -> (sched | None, per_lot | None). sched = [(active_ms, stop_px)], piecewise (each entry replaces the previous)."""
    R = {}

    def b(tr):
        return tr.e1 * B

    def em(tr):
        return tr.entry_ms // 60000

    def c5(tr, m=None):
        m = em(tr) if m is None else m
        return m - m % 5

    R["flat3"] = lambda tr: (None, None)
    R["flat2"] = lambda tr: (None, {0: [(0, tr.ent[0][1] * 1.02)], 1: [(0, tr.ent.get(1, tr.ent[0])[1] * 1.02)]})
    R["flat2.5"] = lambda tr: (None, {0: [(0, tr.ent[0][1] * 1.025)], 1: [(0, tr.ent.get(1, tr.ent[0])[1] * 1.025)]})
    # owner 1: above the high of the 5m candle of the entry (armed at its close)
    R["o1_c5"] = lambda tr: ([((c5(tr) + 5) * 60000, tr.H(c5(tr), c5(tr) + 5) + b(tr))], None)
    # owner 2: above the higher high of 2 5m candles (entry + previous), armed at the entry candle close
    R["o2_c5x2"] = lambda tr: ([((c5(tr) + 5) * 60000, tr.H(c5(tr) - 5, c5(tr) + 5) + b(tr))], None)
    # owner 2, early: previous 5m high from the entry, then the 2-candle high at the close
    R["o2e_c5x2"] = lambda tr: ([(tr.entry_ms, (tr.H(c5(tr) - 5, c5(tr)) or 0) + b(tr)),
                                  ((c5(tr) + 5) * 60000, tr.H(c5(tr) - 5, c5(tr) + 5) + b(tr))], None)
    R["p5_prev"] = lambda tr: ([(tr.entry_ms, (tr.H(c5(tr) - 5, c5(tr)) or 0) + b(tr))], None)
    R["c1x3"] = lambda tr: ([((em(tr) + 1) * 60000, tr.H(em(tr) - 2, em(tr) + 1) + b(tr))], None)
    R["c15"] = lambda tr: ([((em(tr) - em(tr) % 15 + 15) * 60000, tr.H(em(tr) - em(tr) % 15, em(tr) - em(tr) % 15 + 15) + b(tr))], None)
    for w in (5, 10, 15, 30, 60):
        R[f"cw{w}"] = (lambda w: lambda tr: ([(tr.entry_ms, (tr.H(tr.sig // 60000 - w, tr.sig // 60000) or 0) + b(tr))], None))(w)
    R["cw15_atr"] = lambda tr: ([(tr.entry_ms, (tr.H(tr.sig // 60000 - 15, tr.sig // 60000) or 0) + 0.5 * atr5(tr, em(tr)))], None)
    R["pv1"] = lambda tr: ([(tr.entry_ms, (pivot(tr, em(tr), 3, 1, 240) or 1e30) + b(tr))], None)
    R["pv5"] = lambda tr: ([(tr.entry_ms, (pivot(tr, em(tr), 2, 5, 720) or 1e30) + b(tr))], None)

    def leg(tr):
        """high of the approach leg: max high since the price was last at / below the level (within 24 h before the signal)."""
        sm = tr.sig // 60000
        i1 = np.searchsorted(tr.bmin, sm, "left")
        i0 = np.searchsorted(tr.bmin, sm - 1440, "left")
        lows = np.nonzero(tr.bl[i0:i1] <= tr.L)[0]
        a = i0 + lows[-1] + 1 if len(lows) else i0
        return int(tr.bh[a:i1].max()) if i1 > a else 1e30
    R["leg"] = lambda tr: ([(tr.entry_ms, leg(tr) + b(tr))], None)

    def th(tr):
        """after the first touch of the level: above the max price between entry and the touch."""
        tm = touch_ms(tr)
        if tm is None:
            return []
        k = np.searchsorted(tr.t, tm, "right")
        return [(tm + 1, int(tr.p[:k].max()) + b(tr))]
    R["touch_hi"] = lambda tr: (th(tr), None)

    def rat(tr):
        """ratchet from the entry 5m close: at each 5m close stop = min(prev, max high of the last 2 closed 5m candles + b)."""
        c = c5(tr) + 5
        end = tr.last_ms // 60000 + 5
        out, cur = [], np.inf
        while c <= end:
            h = tr.H(c - 10, c)
            if h is not None:
                cur = min(cur, h + b(tr))
                out.append((c * 60000, cur))
            c += 5
        return out
    R["ratchet5"] = lambda tr: (rat(tr), None)

    def per_lot(tr):
        d = {}
        for k, (ms, px, _, _) in tr.ent.items():
            m = ms // 60000
            a = m - m % 5
            d[k] = [((a + 5) * 60000, tr.H(a, a + 5) + b(tr))]
        return d
    R["o1_perlot"] = lambda tr: (None, per_lot(tr))

    def o2_th(tr):
        s = R["o2_c5x2"](tr)[0] + th(tr)
        s.sort()
        out, cur = [], np.inf
        for a, px in s:
            cur = min(cur, px)
            out.append((a, cur))
        return out
    R["o2_touch"] = lambda tr: (o2_th(tr), None)

    def pre_o2(tr):
        """owner 2 only before the touch of the level; after the touch the cap alone (the return exit works there)."""
        s = R["o2_c5x2"](tr)[0]
        tm = touch_ms(tr)
        if tm is not None:
            s = [x for x in s if x[0] < tm] + [(tm + 1, np.inf)]
        return s
    R["o2_pretouch"] = lambda tr: (pre_o2(tr), None)

    def tarm(tr, T, mode):
        """time-armed structure stop: if the level is not touched within T min of the entry, the stop moves to the structure
        (mode c5x2: the high of the last 2 closed 5m candles at entry + T; mode hi: the max price since the entry) + b."""
        a = tr.entry_ms + T * 60000
        tm = touch_ms(tr)
        if tm is not None and tm <= a:
            return []
        if mode == "c5x2":
            m = a // 60000
            c = m - m % 5
            h = tr.H(c - 10, c)
        else:
            k = np.searchsorted(tr.t, a, "right")
            h = int(tr.p[:k].max()) if k else None
        return [(a, h + b(tr))] if h is not None else []
    for T in (15, 30, 60):
        for mode in ("c5x2", "hi"):
            R[f"t{T}_{mode}"] = (lambda T, mode: lambda tr: (tarm(tr, T, mode), None))(T, mode)
    return R


def main():
    T = L.load()
    R = rules()
    base = {tr.i: tr.pnl for tr in T}
    res, rows = {}, []
    for nm in ("o1_c5", "o2_c5x2", "c15", "t30_c5x2"):
        R[nm + "_re"] = R[nm]
    for name, fn in [("base4", None)] + list(R.items()):
        per = {}
        for tr in T:
            if fn is None:
                net, cut, _ = L.simulate(tr, None, 4000)
                sdist = 4.0
            else:
                re_ = name.endswith("_re")
                sched, pl = (R[name[:-3]] if re_ else fn)(tr)
                net, cut, _ = L.simulate(tr, sched, CAP, pl, reentry=re_)
                first = (pl or {}).get(0, sched) if pl is not None else sched
                sdist = min([CAP / 1000] + [(px / tr.e1 - 1) * 100 for _, px in (first or [])[:1]])
            per[tr.i] = (net, cut, sdist)
            rows.append([name, tr.i, tr.sym, tr.per, round(tr.pnl * 3, 3), round(net * 3, 3), int(bool(cut)),
                         min((c[0] for c in cut.values()), default=0), round(sdist, 3)])
        res[name] = per
    json.dump({k: {i: [v[0], bool(v[1]), v[2]] for i, v in per.items()} for k, per in res.items()}, open(f"{OUT}/model.json", "w"))
    with open(f"{OUT}/model-trades.csv", "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["rule", "i", "sym", "per", "base_usd3", "model_usd3", "stopped", "stop_ms", "stop_dist_pct_at_entry"])
        w.writerows(rows)
    TT = {tr.i: tr for tr in T}
    s3 = res["flat3"]
    lines = ["| rule | A+B Σ $ (% margin) | Δ A / Δ B vs base 4 % | Δ A+B vs flat 3 % | F Σ $ | stops n / $ / avg | max loss % margin | worst 3 stops in a row % margin | winners cut n / $ | losers cut n / $ | Δ on base stops / other losers / winners $ | median stop dist % | dd $ (%) | re-high d |",
             "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    summ = {}
    for name, per in res.items():
        ab = {"A": 0.0, "B": 0.0, "F": 0.0}
        dA = {"A": 0.0, "B": 0.0}
        d3 = 0.0
        st, wc, lc = [], [0, 0.0], [0, 0.0]
        days = {}
        dists = []
        grp = {"stop": 0.0, "lose": 0.0, "win": 0.0}
        for i, (net, cut, sd) in per.items():
            tr = TT[i]
            ab[tr.per] += net * 3
            if tr.per in dA:
                dA[tr.per] += (net - base[i]) * 3
                d3 += (net - s3[i][0]) * 3
                days[tr.day] = days.get(tr.day, 0.0) + net
            dists.append(sd)
            g = "stop" if tr.kind == "stop" else ("win" if base[i] > 0 else "lose")
            grp[g] += (net - base[i]) * 3
            if cut:
                st.append((min(c[0] for c in cut.values()), net * 3))
                if base[i] > 0:
                    wc[0] += 1
                    wc[1] += (net - base[i]) * 3
                else:
                    lc[0] += 1
                    lc[1] += (net - base[i]) * 3
        st.sort()
        sl = [x[1] for x in st]
        w3 = min((sum(sl[k:k + 3]) for k in range(len(sl) - 2)), default=0.0)
        mx = min(v[0] for v in per.values()) * 3
        dd, rh = L.daily_dd(days)
        tot = ab["A"] + ab["B"]
        summ[name] = dict(AB=tot, A=ab["A"], B=ab["B"], F=ab["F"], dA=dA["A"], dB=dA["B"], d3=d3, stops=len(sl), stops_usd=sum(sl),
                          max_loss_pct=mx / 5, w3_pct=w3 / 5, wc=wc, lc=lc, med_dist=float(np.median(dists)), dd=dd, rehigh=rh, grp=grp)
        lines.append(f"| {name} | {tot:+.2f} ({tot / 5:+.1f} %) | {dA['A']:+.2f} / {dA['B']:+.2f} | {d3:+.2f} | {ab['F']:+.2f} | "
                     f"{len(sl)} / {sum(sl):+.2f} / {(sum(sl) / len(sl) if sl else 0):+.2f} | {mx / 5:+.1f} | {w3 / 5:+.1f} | "
                     f"{wc[0]} / {wc[1]:+.2f} | {lc[0]} / {lc[1]:+.2f} | {grp['stop']:+.2f} / {grp['lose']:+.2f} / {grp['win']:+.2f} | {np.median(dists):.2f} | {dd:.2f} ({dd / 5:.1f}) | {rh} |")
    json.dump(summ, open(f"{OUT}/model-summary.json", "w"), indent=1)
    open(f"{OUT}/model.md", "w").write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
