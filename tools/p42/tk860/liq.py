#!/usr/bin/env python3
"""TK-860 (srv): sequential account, isolated, L = 1 … 50 — the first L where the account dies (prereg PS-1158, amended PS-1159).

  python3 liq.py          -> /data/p42-tk860/liq.json       (PS-1159 full-margin sizing, the reading run)
  python3 liq.py --maxn   -> /data/p42-tk860/liq-maxn.json  (PS-1158 max-notional sizing = TK-859 feas_size, sensitivity)
  python3 liq.py --stopfirst -> liq-stopfirst.json (sensitivity: a stop filled on the print that would liquidate goes first)

Reuses TK-859: fill emitters (var859.build, per-trade net = TK-858 MODEL), lev.Path, lev.MM, lev.feas_size, brackets.json.
Start 500 $, full reinvest; trades one by one in lot-1 order (overlaps ignored). Per trade N, lev = full_size / feas_size; s = N / 500.
Isolated: margin = remaining entry notional / lev; liquidated at the first print with margin + unrealized <= MM -> account dead at L.
Diagnostic: each trade alone, 500 $ margin, lev = min(L, cap) -> n liquidated.
"""
import json
import sys

import numpy as np

sys.path.insert(0, "/data/p42-tk858/code")
sys.path.insert(0, "/data/p42-tk859/code")
import lib858 as LB  # noqa: E402
import lev as LV  # noqa: E402

OUT = "/data/p42-tk860"
START = 500.0
LMAX = 50
G = {}


class T1:
    """one trade: Path + cached state at its own prints (independent of the scale)."""

    def __init__(self, x):
        self.x = x
        if STOPFIRST:  # sensitivity: fills at the print's ms are applied before the check (a stop on its own print goes first)
            nf = np.searchsorted(x.fms, x.t, "right")
            self.c = x.cash[nf]
            self.u, self.no, self.mb = np.zeros(len(x.t)), np.zeros(len(x.t)), np.zeros(len(x.t))
            for k in x.lots:
                r = x.rem[k][nf]
                self.u += r * (1 - x.p / x.epx[k])
                self.no += r * x.p / x.epx[k]
                self.mb += r
        else:
            self.c, self.u, self.no, self.mb = x.state(x.t, x.p)
        self.live = self.mb > 1e-12
        f0 = x.fills[0]
        self.e1 = float(x.epx[f0[1]])
        # entry states for the liquidation price: (remaining entry notional per lot, entry px per lot) after each entry fill
        self.ent = []
        for j, f in enumerate(x.fills):
            if f[5]:
                self.ent.append([(x.rem[k][j + 1], float(x.epx[k])) for k in x.lots if x.rem[k][j + 1] > 1e-12])


def lp_dist(t1, s, lev, tiers):
    """min over entry states of the isolated short liquidation price distance from lot-1 entry (%)."""
    best = np.inf
    for st in t1.ent:
        en = s * sum(r for r, _ in st)                     # entry notional $
        q = s * sum(r / px for r, px in st)               # coins (in px units)
        lp = None
        for i in range(len(tiers["floor"])):
            p = (en / lev + en + tiers["cum"][i]) / (q * (1 + tiers["mmr"][i]))
            hi = tiers["floor"][i + 1] if i + 1 < len(tiers["floor"]) else np.inf
            if tiers["floor"][i] <= q * p < hi:
                lp = p
                break
        if lp is None:  # no consistent tier (boundary): take the tier of the entry notional
            i = int(np.clip(np.searchsorted(tiers["floor"], en, "right") - 1, 0, len(tiers["floor"]) - 1))
            lp = (en / lev + en + tiers["cum"][i]) / (q * (1 + tiers["mmr"][i]))
        best = min(best, (lp / t1.e1 - 1) * 100)
    return float(best)


def liq_idx(t1, s, lev, mm):
    m = s * t1.mb / lev + s * t1.u - mm(t1.x.tr.sym, s * t1.no)
    h = np.nonzero(t1.live & (m <= 0))[0]
    return int(h[0]) if len(h) else None


FULL = "--maxn" not in sys.argv
STOPFIRST = "--stopfirst" in sys.argv


def full_size(br, sym, L, A):
    """PS-1159: lev = the largest l <= L allowed by the coin tier of the notional l x A; N = lev x A (margin = A)."""
    b = br.get(sym)
    if b is None:
        return L * A, L
    for lv in range(L, 0, -1):
        i = int(np.clip(np.searchsorted(b["floor"], lv * A, "right") - 1, 0, len(b["floor"]) - 1))
        if lv <= int(b["maxlev"][i]):
            return lv * A, lv
    return A, 1


def cap_lev(br, sym, L, A):
    return full_size(br, sym, L, A) if FULL else LV.feas_size(br, sym, L, A)


def run(ts, L, mm, br):
    E, peak, mdd = START, START, 0.0
    rows, dead, dists, ncap = [], None, [], 0
    for t1 in ts:
        x = t1.x
        N, lv = cap_lev(br, x.tr.sym, L, E)
        s = N / 500.0
        ncap += lv < L
        dists.append(lp_dist(t1, s, lv, mm.tiers(x.tr.sym)))
        k = liq_idx(t1, s, lv, mm)
        n = len(x.t) if k is None else k + 1
        eq = E + s * (t1.c[:n] + t1.u[:n])
        pk = np.maximum.accumulate(np.r_[peak, eq])[1:]
        mdd = max(mdd, float(((pk - eq) / pk).max()))
        peak = float(pk[-1])
        if k is not None:
            dead = {"i": x.tr.i, "sym": x.tr.sym, "date": str(LB.day(int(x.t[k]))), "ms": int(x.t[k]), "per": x.tr.per, "lev": lv,
                    "E": E, "N": N, "margin": float(s * t1.mb[k] / lv), "net": float(s * t1.c[k] - s * t1.mb[k] / lv), "move": float((x.p[k] / t1.e1 - 1) * 100), "dist": dists[-1],
                    "n_before": len(rows)}
            rows.append({"i": x.tr.i, "r": dead["net"] / E, "net": dead["net"]})
            mdd = max(mdd, 1.0)
            break
        net = s * x.net
        rows.append({"i": x.tr.i, "r": net / E, "net": net})
        E += net
        peak = max(peak, E)
    worst = min((r["r"] for r in rows), default=0.0)
    w3, st = 0.0, []
    for r in rows:
        if r["net"] < 0:
            st.append(r["r"])
            if len(st) >= 3:
                w3 = min(w3, float(np.prod([1 + v for v in st[-3:]]) - 1))
        else:
            st = []
    d = np.array(dists)
    return {"L": L, "dead": dead, "final": None if dead else E, "max_dd_pct": mdd * 100, "worst_pct": worst * 100, "w3_pct": w3 * 100,
            "dist_med": float(np.median(d)), "dist_min": float(d.min()), "n": len(rows), "n_cap": int(ncap)}


def standalone(ts, L, mm, br):
    """the per-trade version: every trade alone, 500 $ margin, lev = min(L, cap)."""
    n, lost, first = 0, 0.0, None
    for t1 in ts:
        N, lv = cap_lev(br, t1.x.tr.sym, L, START)
        s = N / 500.0
        k = liq_idx(t1, s, lv, mm)
        if k is not None:
            n += 1
            lost += s * t1.mb[k] / lv
            first = first or {"sym": t1.x.tr.sym, "date": str(LB.day(int(t1.x.t[k])))}
    return {"n": n, "margin_lost": lost, "first": first}


def _init(ex):
    G["T"] = LB.load()
    G["br"] = LV.load_brackets()
    G["ex"] = ex


def one_variant(name):
    import var859 as V
    T = G["T"]
    fills = V.build(name, T, G["ex"])
    TT = {tr.i: tr for tr in T}
    ts = sorted((T1(LV.Path(TT[i], fl)) for i, fl in fills.items()), key=lambda t: t.x.e1ms)
    mm = LV.MM("br", G["br"])
    res = []
    for per in ("ALL", "B"):
        tp = [t for t in ts if per == "ALL" or t.x.tr.per == "B"]
        for L in range(1, LMAX + 1):
            m = run(tp, L, mm, G["br"])
            m.update(per=per, line=name, solo=standalone(tp, L, mm, G["br"]))
            res.append(m)
    return name, res


def main():
    from concurrent.futures import ProcessPoolExecutor
    import var859 as V
    T = LB.load()
    ex = V.s_extras(T)
    names = V.names()
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if args:
        names = args[0].split(",")
    print(len(names), "variants", flush=True)
    out = []
    with ProcessPoolExecutor(6, initializer=_init, initargs=(ex,)) as pool:
        for name, res in pool.map(one_variant, names):
            out += res
            fd = next((r["L"] for r in res if r["per"] == "ALL" and r["dead"]), None)
            print(name, "first death L", fd, flush=True)
    tag = ("" if FULL else "-maxn") + ("-stopfirst" if STOPFIRST else "") + ("-" + args[0].replace(",", "_") if args else "")
    json.dump({"variants": names, "runs": out}, open(f"{OUT}/liq{tag}.json", "w"), default=float)


if __name__ == "__main__":
    main()
