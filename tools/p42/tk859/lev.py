#!/usr/bin/env python3
"""TK-859 (srv): leverage and liquidation of flat 3 % per lot vs base 4 % on the 429 trades of the base В-254 (prereg PS-1155).

  python3 lev.py -> /data/p42-tk859/lev.json, lev-trades.json, lev.md

Fills, stop slippage and fees = TK-858 MODEL (lib858.simulate, no re-entry). Account 500 $, full reinvest: at each trade's lot-1 fill
N = L × E (E = marked equity), lots N / 2 each (engine lots 250 / 250 of 500 $ → scale s = N / 500 on every engine quantity).
Equity is marked at every tape print of every open position (last trade price). Short side: unrealized = q × (1 − p / entry).
At a print, fills with ms < print ms are applied, a fill at the same ms after the check (conservative for the stop print).
MM per symbol = |notional| × mmr(tier) − cum(tier), Binance USDⓈ-M brackets (brackets.json), or a constant MMR.
CROSS: dead at the first print with E ≤ Σ MM. ISOLATED: per trade, margin = remaining entry notional / L; liquidated at the first print with
margin + unrealized ≤ MM; each lot then loses its remaining margin (close at entry × (1 + 1 / L), no fee); the account continues.
"""
import json
import sys

import numpy as np

sys.path.insert(0, "/data/p42-tk858/code")
import lib858 as LB  # noqa: E402

OUT = "/data/p42-tk859"
START = 500.0
LMAX = 50


# ---- per-trade arrays at scale s = 1 (engine $) ---------------------------------------------------------------------------------------
def variant_fills(tr, cap_pm):
    """fills of the TK-858 what-if (no re-entry): [(ms, lot, px_e8, q, fee_type, is_entry)] sorted; and the model net (engine $)."""
    net, cut, lots = LB.simulate(tr, None, cap_pm)
    fl = []
    for k in lots:
        ems, epx, q, typ = tr.ent[k]
        fl.append((ems, k, epx, q, typ, 1))
        ex = [f for f in tr.exits if f[3] == k]
        if k in cut:
            cms, cpx, cq = cut[k]
            ex = [f for f in ex if f[0] < cms]
            fl += [(f[0], k, f[4], f[5] / 1e6, f[2], 0) for f in ex]
            fl.append((cms, k, cpx, cq, "stop", 0))
        else:
            fl += [(f[0], k, f[4], f[5] / 1e6, f[2], 0) for f in ex]
    fl.sort(key=lambda x: (x[0], -x[5]))
    return fl, net


class Path:
    """cumulative position state of one trade after each fill (engine units, s = 1)."""

    def __init__(self, tr, fills):
        self.tr, self.fills = tr, fills
        self.fms = np.array([f[0] for f in fills], dtype=np.int64)
        lots = sorted({f[1] for f in fills})
        self.epx = {f[1]: f[2] for f in fills if f[5]}
        n = len(fills)
        cash = np.zeros(n + 1)
        rem = {k: np.zeros(n + 1) for k in lots}
        c, r = 0.0, {k: 0.0 for k in lots}
        for j, (ms, k, px, q, typ, ent) in enumerate(fills):
            if ent:
                r[k] += q
            else:
                r[k] -= q
                c += q * (1 - px / self.epx[k])
            c -= 0.0 if typ in ("liq", "none") else LB.fee(typ, q)
            cash[j + 1] = c
            for kk in lots:
                rem[kk][j + 1] = max(r[kk], 0.0)
        self.cash, self.rem, self.lots = cash, rem, lots
        self.net = c
        self.end = int(self.fms[-1])
        self.e1ms = int(self.fms[0])
        t, p = tr.t, tr.p
        k1 = np.searchsorted(t, self.end, "right")
        self.t, self.p = t[:k1], p[:k1].astype(np.float64)

    def state(self, times, prices):
        """cash1, unreal1, notional1 (at price), margin1 (remaining entry notional) at eval times with the given prices."""
        nf = np.searchsorted(self.fms, times, "left")
        cash = self.cash[nf]
        un = np.zeros(len(times))
        no = np.zeros(len(times))
        mb = np.zeros(len(times))
        for k in self.lots:
            r = self.rem[k][nf]
            un += r * (1 - prices / self.epx[k])
            no += r * prices / self.epx[k]
            mb += r
        return cash, un, no, mb


# ---- maintenance margin ---------------------------------------------------------------------------------------------------------------
class MM:
    def __init__(self, mode, br):
        self.mode, self.br = mode, br

    def tiers(self, sym):
        if self.mode == "br" and sym in self.br:
            return self.br[sym]
        r = {"br": 0.025, "c1": 0.01, "c25": 0.025}[self.mode]
        return {"floor": np.array([0.0]), "mmr": np.array([r]), "cum": np.array([0.0]), "maxlev": np.array([125])}

    def __call__(self, sym, notional):
        b = self.tiers(sym)
        i = np.clip(np.searchsorted(b["floor"], notional, "right") - 1, 0, len(b["floor"]) - 1)
        return notional * b["mmr"][i] - b["cum"][i]

    def maxlev(self, sym, notional):
        b = self.tiers(sym)
        i = int(np.clip(np.searchsorted(b["floor"], notional, "right") - 1, 0, len(b["floor"]) - 1))
        return int(b["maxlev"][i])


def load_brackets():
    d = json.load(open(f"{OUT}/brackets.json"))["data"]["brackets"]
    out = {}
    for x in d:
        rb = sorted(x["riskBrackets"], key=lambda r: r["bracketNotionalFloor"])
        out[x["symbol"]] = {"floor": np.array([r["bracketNotionalFloor"] for r in rb], float),
                            "mmr": np.array([r["bracketMaintenanceMarginRate"] for r in rb], float),
                            "cum": np.array([r["cumFastMaintenanceAmount"] for r in rb], float),
                            "maxlev": np.array([r["maxOpenPosLeverage"] for r in rb], int)}
    return out


# ---- one run ---------------------------------------------------------------------------------------------------------------------------
def groups(paths):
    """trades in lot-1 order, grouped when their [lot-1 fill, last fill] intervals overlap."""
    ps = sorted(paths, key=lambda x: x.e1ms)
    g, cur, end = [], [], -1
    for x in ps:
        if cur and x.e1ms <= end:
            cur.append(x)
            end = max(end, x.end)
        else:
            if cur:
                g.append(cur)
            cur, end = [x], x.end
    if cur:
        g.append(cur)
    return g


def feas_size(br, sym, L, A):
    """PS-1157: the largest notional N with N <= min(L, coin max leverage of N's tier) x A (A = available margin); returns (N, lev)."""
    b = br.get(sym)
    if b is None:
        return L * A, L
    best = (0.0, L)
    for t in range(len(b["floor"])):
        cap = b["floor"][t + 1] - 1e-6 if t + 1 < len(b["floor"]) else np.inf
        lv = min(L, int(b["maxlev"][t]))
        n = min(lv * A, cap)
        if n >= b["floor"][t] and n > best[0]:
            best = (n, lv)
    return best


def iso_liq(x, s, L, mm):
    """isolated: first own-print index of liquidation of trade x at scale s, or None (a zero-size trade cannot be liquidated)."""
    if s * 500.0 < 1.0:
        return None
    cash, un, no, mb = x.state(x.t, x.p)
    live = mb > 1e-12
    m = s * mb / L + s * un - mm(x.tr.sym, s * no)
    h = np.nonzero(live & (m <= 0))[0]
    return int(h[0]) if len(h) else None


def run(paths_by_i, order, L, mm, mode, feas=False):
    """mode 'cross' | 'iso'; feas = PS-1157 sizing (coin leverage cap, free margin). Returns metrics dict + per-trade rows."""
    E = START
    peak, mind, mineq = START, 0.0, START
    rows, dead = [], None
    over = 0
    nlev = 0
    iso_n, iso_lost, iso_delta = 0, 0.0, 0.0
    iso_first = None
    nzero = 0
    for grp in order:
        xs = [paths_by_i[i] for i in grp]
        # sizing in lot-1 order; isolated liquidation per trade (independent of the account)
        sc, act, lv = [], [], []
        for j, x in enumerate(xs):
            if j == 0:
                Ee = E
            else:
                Ee = E
                for y, sy in zip(act, sc):
                    pi = max(np.searchsorted(y.t, x.e1ms, "right") - 1, 0)
                    c, u, _, _ = y.state(np.array([x.e1ms]), np.array([y.p[pi]]))
                    Ee += sy * (c[0] + u[0])
            if feas:
                im = sum(sy * y.state(np.array([x.e1ms]), np.array([y.p[0]]))[3][0] / ly for y, sy, ly in zip(act, sc, lv))
                N, lx = feas_size(mm.br, x.tr.sym, L, max(Ee - im, 0.0))
                s = N / 500.0
            else:
                s, lx = L * Ee / 500.0, L
            if mode == "iso" and len(xs) > 1 and j > 0 and not feas:
                used = sum(sy * y.state(np.array([x.e1ms]), np.array([y.p[0]]))[3][0] / L for y, sy in zip(act, sc))
                over += used + s * 500.0 / L > Ee + 1e-9
            nzero += s * 500.0 < 1.0
            if lx > mm.maxlev(x.tr.sym, s * 500.0):
                nlev += 1
            y = x
            if mode == "iso":
                k = iso_liq(x, s, lx, mm)
                if k is not None:
                    tk = int(x.t[k])
                    fl = [f for f in x.fills if f[0] < tk]
                    _, _, _, mb = x.state(np.array([tk]), np.array([x.p[k]]))
                    for lot in x.lots:
                        r = x.rem[lot][np.searchsorted(x.fms, tk, "left")]
                        if r > 1e-12:
                            fl.append((tk, lot, x.epx[lot] * (1 + 1 / lx), r, "liq", 0))
                    y = Path(x.tr, fl)
                    y.t, y.p = x.t[:k + 1], x.p[:k + 1]
                    iso_n += 1
                    iso_first = iso_first or {"i": x.tr.i, "sym": x.tr.sym, "date": str(LB.day(tk)), "move": float((x.p[k] / x.tr.e1 - 1) * 100), "lev": lx}
                    iso_lost += s * mb[0] / lx
                    iso_delta += s * (y.net - x.net)
            sc.append(s)
            act.append(y)
            lv.append(lx)
            rows.append({"i": x.tr.i, "sym": x.tr.sym, "per": x.tr.per, "e1": x.e1ms, "end": y.end, "E": Ee, "s": s, "net": s * y.net,
                         "r": s * y.net / Ee if Ee > 0 else 0.0, "liq": y is not x, "lev": lx})
        # marked equity over the group's prints
        if len(act) == 1:
            y, s = act[0], sc[0]
            c, u, no, _ = y.state(y.t, y.p)
            eq = E + s * (c + u)
            mmv = mm(y.tr.sym, s * no)
            tt = y.t
        else:
            tt = np.concatenate([y.t for y in act])
            own = np.concatenate([np.full(len(y.t), j) for j, y in enumerate(act)])
            idx = np.concatenate([np.arange(len(y.t)) for y in act])
            o = np.argsort(tt, kind="stable")
            tt, own, idx = tt[o], own[o], idx[o]
            eq = np.full(len(tt), E)
            nos = {}
            for j, (y, s) in enumerate(zip(act, sc)):
                pi = np.where(own == j, idx, np.clip(np.searchsorted(y.t, tt, "right") - 1, 0, None))
                c, u, no, _ = y.state(tt, y.p[pi])
                eq += s * (c + u)
                nos[y.tr.sym] = nos.get(y.tr.sym, 0.0) + s * no
            mmv = sum(mm(sym, v) for sym, v in nos.items())
        if mode == "cross":
            h = np.nonzero(eq <= mmv)[0]
            if len(h):
                k = int(h[0])
                eq = eq[:k + 1]
                wj = int(own[k]) if len(act) > 1 else 0
                who = act[wj]
                pw = who.p[max(np.searchsorted(who.t, int(tt[k]), "right") - 1, 0)]
                dead = {"i": who.tr.i, "sym": who.tr.sym, "ms": int(tt[k]), "date": str(LB.day(int(tt[k]))), "eq": float(eq[-1]),
                        "mm": float(mmv[k]), "e1": who.e1ms, "per": who.tr.per, "move": float((pw / who.tr.e1 - 1) * 100), "lev": lv[wj],
                        "open": len(act)}
        pk = np.maximum.accumulate(np.r_[peak, eq])[1:]
        mind = max(mind, float(((pk - eq) / pk).max()))
        peak = float(pk[-1])
        mineq = min(mineq, float(eq.min()))
        if dead:
            break
        E += sum(s * y.net for y, s in zip(act, sc))
        peak = max(peak, E)
        if E <= 0:
            dead = {"i": act[-1].tr.i, "sym": act[-1].tr.sym, "ms": act[-1].end, "date": str(LB.day(act[-1].end)), "eq": E, "mm": 0.0,
                    "e1": act[-1].e1ms, "per": act[-1].tr.per}
            break
    # worst trade, worst 3 losses in a row (closed trades, close order, compounded)
    rr = sorted(rows, key=lambda r: (r["end"], r["e1"]))
    worst = min((r["r"] for r in rr), default=0.0)
    w3, streak = 0.0, []
    for r in rr:
        if r["net"] < 0:
            streak.append(r["r"])
            if len(streak) >= 3:
                w3 = min(w3, float(np.prod([1 + v for v in streak[-3:]]) - 1))
        else:
            streak = []
    return {"L": L, "mode": mode, "dead": dead, "final": E if not dead else None, "min_eq_pct": mineq / START * 100, "max_dd_pct": mind * 100,
            "worst_pct": worst * 100, "w3_pct": w3 * 100, "n": len(rows), "iso_n": iso_n, "iso_lost": iso_lost, "iso_delta": iso_delta,
            "iso_over": over, "iso_first": iso_first, "n_zero": nzero, "n_over_maxlev": nlev}, rows


G = {}
FEAS = "--feas" in sys.argv


def _init(ex):
    G["T"] = LB.load()
    G["br"] = load_brackets()
    G["ex"] = ex


def one_variant(name):
    """all runs of one variant: periods ALL / B, MM br / c1 / c25, CROSS and ISOLATED, L = 1 … until both have liquidated (all 50 for
    base4 / flat3, PS-1155)."""
    import var859 as V
    T = G["T"]
    fills = V.build(name, T, G["ex"])
    TT = {tr.i: tr for tr in T}
    P = {i: Path(TT[i], fl) for i, fl in fills.items()}
    tot = {"A": 0.0, "B": 0.0, "F": 0.0}
    for x in P.values():
        tot[x.tr.per] += x.net * 3
    res = []
    for per in ("ALL", "B"):
        ps = [x for x in P.values() if per == "ALL" or x.tr.per == "B"]
        order = [[x.tr.i for x in g] for g in groups(ps)]
        for mmode in ("br", "c1", "c25"):
            mm = MM(mmode, G["br"])
            got = {"cross": False, "iso": False}
            for L in range(1, LMAX + 1):
                for mode in ("cross", "iso"):
                    if got[mode] and L > 3 and name not in ("base4", "flat3"):
                        continue
                    m, _ = run(P, order, L, mm, mode, FEAS)
                    m.update(per=per, line=name, mm=mmode)
                    res.append(m)
                    if (mode == "cross" and m["dead"]) or (mode == "iso" and m["iso_n"] > 0):
                        got[mode] = True
                if got["cross"] and got["iso"] and L >= 3 and name not in ("base4", "flat3"):
                    break
    return name, {"AB3": tot["A"] + tot["B"], "F3": tot["F"], "n": len(P)}, res


def main():
    from concurrent.futures import ProcessPoolExecutor

    sys.path.insert(0, "/data/p42-tk859/code")
    import var859 as V
    T = LB.load()
    ex = V.s_extras(T)
    names = V.names()
    print(len(names), "variants", flush=True)
    out, summ = [], {}
    with ProcessPoolExecutor(6, initializer=_init, initargs=(ex,)) as pool:
        for name, s, res in pool.map(one_variant, names):
            summ[name] = s
            out += res
            print(name, round(s["AB3"], 2), s["n"], flush=True)
    json.dump({"variants": names, "summ": summ, "runs": out}, open(f"{OUT}/lev-{'feas' if FEAS else 'all'}.json", "w"), default=float)


if __name__ == "__main__":
    main()
