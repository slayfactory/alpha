#!/usr/bin/env python3
"""TK-935: the book microscope — per event the numbers of what the L2 book did ±60 s around it, a one-line description and a picture.

  python3 micro.py sample <rundir> <geom.csv> <outdir>      # pick the looked-at events (fixed rule, seed 935), facts + pictures
  python3 micro.py facts  <rundir> <geom.csv> <out.csv> [jobs=3]   # the same facts for every ok event (outcome-blind features)

<rundir> = TK-930 kept windows (`meta.jsonl` + `w/<sym>-<t>.npz`, srv /data/tk930/run). <geom.csv> = per trade the entry / stop /
first take / exit of the engine trade (geom.py); touches have no trade: entry = L + the trades' median entry distance, take / stop
at the trades' median distances (marked «nominal»).

Short-only geometry: the price sits above the level L, the bot shorts at E (10–30 bps above L), the break = the price falls through
the bids at L; the take sits below L, the stop above E. Zones (bids, at any moment, $ and ÷ the distance-matched normal = Σ of the
coin's median $ per tick at those tick distances from the best bid, TK-930 `norm1`):
  Zb «between»  bids from the best bid down to L + 3 ticks (what the price must eat before it reaches L)
  ZL «at L»     bids at L ± 2 ticks
  Zu «under»    bids from L − 3 ticks down to the take
asks: Za «above»  asks from the best ask up to + 50 bps (sellers over the short), its change t − 60 s → t; the biggest single ask
level within 1 % (bps from E, × normal of that level).
flow: taker sells $ (seller hits the bid) vs taker buys $ in [t − 10 s, t) and [t, t + 10 s).
"""
import csv
import datetime as dt
import json
import math
import os
import random
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk930"))
from report import Replay, EPS  # noqa: E402

WIN = 60_000
OUTS = ["win", "loss", "stop", "touch"]
NAMES = {"win": "win", "loss": "small minus", "stop": "stop", "touch": "held touch"}
RUN = None
GEOM = {}
NOMINAL = {}


def gmt4(t, f="%d.%m.%Y %H:%M:%S"):
    return (dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime(f)


def load_geom(path):
    """(sym, t_in) -> dict(E, stop, take, exit_ms, exit_px, kind); NOMINAL = median distances (bps of L) for touches."""
    g = {}
    for r in csv.DictReader(open(path)):
        g[(r["sym"], int(r["t_in"]))] = {k: (float(v) if k not in ("sym", "kind") and v not in ("", None) else v) for k, v in r.items()}
    ent = [1e4 * (x["E"] / x["L"] - 1) for x in g.values() if x.get("E") and x.get("L")]
    stp = [1e4 * (x["stop"] / x["L"] - 1) for x in g.values() if x.get("stop") and x.get("L")]
    tk = [1e4 * (x["take"] / x["L"] - 1) for x in g.values() if x.get("take") and x.get("L")]
    nom = dict(E=float(np.median(ent)) if ent else 20.0, stop=float(np.median(stp)) if stp else 160.0, take=float(np.median(tk)) if tk else -60.0)
    return g, nom


def geometry(meta):
    L = float(meta["L"])
    x = GEOM.get((meta["sym"], int(meta["t_in"])))
    if x and x.get("E"):
        return dict(E=x["E"], stop=x.get("stop") or L * (1 + NOMINAL["stop"] / 1e4), take=x.get("take") or L * (1 + NOMINAL["take"] / 1e4),
                    exit_ms=x.get("exit_ms"), exit_px=x.get("exit_px"), nominal=False)
    return dict(E=L * (1 + NOMINAL["E"] / 1e4), stop=L * (1 + NOMINAL["stop"] / 1e4), take=L * (1 + NOMINAL["take"] / 1e4), exit_ms=None, exit_px=None,
                nominal=True)


class Prof:
    """the coin's normal $ per tick distance from the best price (TK-930 norm1, n_norm >= 300) -> normal of any price range."""

    def __init__(self, z, tick, D):
        self.ok = "norm1" in z and D
        self.n1 = z["norm1"] if self.ok else None
        self.tick, self.D = tick, D
        # the picture's unit (amendment L-799): the coin's mean $ per tick within 1 % = median Σ$ within 1 % ÷ ticks in 1 %
        self.mt = [float(z["normsum"][k]) / (D + 1) for k in (0, 1)] if self.ok and "normsum" in z else None

    def mean_normal(self, side, lo, hi):
        if not self.mt or hi < lo:
            return None
        return self.mt[side] * (int(round((hi - lo) / self.tick)) + 1)

    def normal(self, side, best, lo, hi):
        """normal $ of the levels in [lo, hi] (prices) on side 0 bids / 1 asks, by their tick distance from `best`."""
        if not self.ok or best is None or hi < lo:
            return None
        if side == 0:
            d0, d1 = int(round((best - hi) / self.tick)), int(round((best - lo) / self.tick))
        else:
            d0, d1 = int(round((lo - best) / self.tick)), int(round((hi - best) / self.tick))
        d0, d1 = max(0, d0), max(0, d1)
        if d0 > self.D:
            return None
        v = float(self.n1[side, d0: min(d1, self.D) + 1].sum())
        if d1 > self.D:  # beyond 1 %: extend with the mean per tick of the last 20 % of the profile
            tail = self.n1[side, int(self.D * 0.8): self.D + 1]
            v += float(tail.mean()) * (d1 - self.D) if len(tail) else 0.0
        return v


def usd_in(side, lo, hi):
    return sum(p * q for p, q in side.items() if lo - EPS <= p <= hi + EPS)


def rr(v, n):
    return None if n is None or n <= 0 else v / n


def fmt_r(r):
    return "—" if r is None else f"×{r:.1f}" if r < 10 else f"×{r:.0f}"


def k(v):
    return f"{v / 1000:.0f}k" if v >= 9500 else f"{v / 1000:.1f}k"


def book_state(rp, P, L, tick, g):
    bb, ba = rp.best()
    s = dict(bb=bb, ba=ba)
    if bb is None or ba is None:
        return s
    hi_b = bb
    s["Zb"] = usd_in(rp.b, L + 3 * tick, hi_b) if bb >= L + 3 * tick else 0.0
    s["Zb_n"] = P.normal(0, bb, L + 3 * tick, hi_b) if bb >= L + 3 * tick else None
    s["ZL"] = usd_in(rp.b, L - 2 * tick, L + 2 * tick)
    s["ZL_n"] = P.normal(0, bb, L - 2 * tick, min(L + 2 * tick, bb))
    tk = min(g["take"], L - 4 * tick)
    s["Zu"] = usd_in(rp.b, tk, min(L - 3 * tick, bb))
    s["Zu_n"] = P.normal(0, bb, tk, min(L - 3 * tick, bb))
    s["Za"] = usd_in(rp.a, ba, ba * 1.005)
    s["Za_n"] = P.normal(1, ba, ba, ba * 1.005)
    # the biggest single ask level within 1 % of the best ask, × its normal level
    best = None
    for p, q in rp.a.items():
        if p <= ba * 1.01:
            d = int(round((p - ba) / tick))
            n = float(P.n1[1, min(d, P.D)]) if P.ok else 0.0
            r = p * q / n if n > 0 else None
            if r is not None and (best is None or r > best[0]):
                best = (r, p, p * q)
    s["Amax"] = best
    bestb = None
    for p, q in rp.b.items():
        if p >= bb * 0.99:
            d = int(round((bb - p) / tick))
            n = float(P.n1[0, min(d, P.D)]) if P.ok else 0.0
            r = p * q / n if n > 0 else None
            if r is not None and (bestb is None or r > bestb[0]):
                bestb = (r, p, p * q)
    s["Bmax"] = bestb
    # the biggest single bid level between the price and L (L + 3 ticks … the best bid), × its normal level
    wb = None
    for p, q in rp.b.items():
        if L + 3 * tick - EPS <= p <= bb:
            d = int(round((bb - p) / tick))
            n = float(P.n1[0, min(d, P.D)]) if P.ok and d <= P.D else 0.0
            r = p * q / n if n > 0 else None
            if r is not None and (wb is None or r > wb[0]):
                wb = (r, p, p * q)
    s["Wb"] = wb
    # amendment L-799: the same two walls in the picture's unit (÷ the coin's mean $ per tick within 1 %)
    if P.mt:
        lv = [(p * q, p) for p, q in rp.b.items() if L + 3 * tick - EPS <= p <= bb]
        s["Wbm"] = (max(lv)[0] / P.mt[0], max(lv)[1]) if lv and P.mt[0] > 0 else None
        la = [(p * q, p) for p, q in rp.a.items() if ba <= p <= ba * 1.01]
        s["Amm"] = (max(la)[0] / P.mt[1], max(la)[1]) if la and P.mt[1] > 0 else None
    s["Zb_m"] = P.mean_normal(0, L + 3 * tick, hi_b) if bb >= L + 3 * tick else None
    s["Zu_m"] = P.mean_normal(0, tk, min(L - 3 * tick, bb))
    s["Za_m"] = P.mean_normal(1, ba, ba * 1.005)
    for z in ("Zb", "ZL", "Zu", "Za"):
        s[z + "_r"] = rr(s[z], s.get(z + "_n"))
        if z != "ZL":
            s[z + "_rm"] = rr(s[z], s.get(z + "_m"))
    return s


def facts(meta, z, pic=False):
    """the numbers of one event + its one-line description (+ frames for the picture)."""
    t, L, tick, D = meta["t"], float(meta["L"]), meta["tick"], meta["D"]
    g = geometry(meta)
    P = Prof(z, tick, D if meta.get("n_norm", 0) >= 300 else None)
    trt, trp, trq, trbm = z["tr_t"], z["tr_px"], z["tr_qty"], z["tr_bm"].astype(bool)
    usd = trp * trq
    rp = Replay(z)
    f = dict(sym=meta["sym"], ev=meta["ev"], src=meta["src"], t=t, t_in=meta["t_in"], L=L, out=meta["out"], pnl=meta["pnl"], day=meta["day"],
             tick=tick, E=g["E"], stop_px=g["stop"], take_px=g["take"], nominal=g["nominal"])
    hit = np.where(trp <= L + 2 * tick + EPS)[0]
    A = int(trt[hit[0]]) if len(hit) else None
    f["A_s"] = None if A is None else round((A - t) / 1000, 1)
    # states at fixed moments
    marks = {"m60": t - 60_000, "m30": t - 30_000, "m10": t - 10_000, "t": t, "p10": t + 10_000, "p30": t + 30_000, "p60": t + 60_000}
    if A is not None:
        marks["A5"] = A - 5_000
        marks["A"] = A
        marks["A2"] = A + 2_000
    after = (trt >= t) & (trt <= t + WIN)
    if after.any():
        ilo = np.where(after)[0][int(np.argmin(trp[after]))]
        ihi = np.where(after)[0][int(np.argmax(trp[after]))]
        marks["lo"], marks["hi"] = int(trt[ilo]) - 1, int(trt[ihi]) - 1
        f["lo_pct"], f["hi_pct"] = 100 * (trp[ilo] / L - 1), 100 * (trp[ihi] / L - 1)
        f["lo_s"], f["hi_s"] = (trt[ilo] - t) / 1000, (trt[ihi] - t) / 1000
        f["lo_px"], f["hi_px"] = float(trp[ilo]), float(trp[ihi])
    pre = trt < t
    f["px_t_pct"] = 100 * (trp[pre][-1] / L - 1) if pre.any() else None
    frames = list(range(t - WIN, t + WIN + 1, 200)) if pic else []
    q = sorted(set(marks.values()) | set(frames))
    S, pics, fr_bb, fr_ba, fr_t = {}, [], [], [], []
    inv = {}
    for kk, v in marks.items():
        inv.setdefault(v, []).append(kk)
    for T in q:
        rp.before(T)
        if T in inv:
            st = book_state(rp, P, L, tick, g)
            for kk in inv[T]:
                S[kk] = st
        if pic and T in frames:
            bb, ba = rp.best()
            fr_t.append(T)
            fr_bb.append(bb)
            fr_ba.append(ba)
            pics.append((T, dict(rp.b), dict(rp.a)))
    for kk in ("m60", "m30", "t", "A"):
        st = S.get(kk)
        for zz in ("Zb", "ZL", "Zu", "Za"):
            f[f"{zz}_{kk}"] = None if not st or st.get(zz) is None else round(st[zz], 1)
            f[f"{zz}r_{kk}"] = None if not st or st.get(zz + "_r") is None else round(st[zz + "_r"], 3)
            f[f"{zz}rm_{kk}"] = None if not st or st.get(zz + "_rm") is None else round(st[zz + "_rm"], 3)
        am = st.get("Amax") if st else None
        f[f"Amax_bps_{kk}"] = None if not am else round(1e4 * (am[1] / g["E"] - 1), 1)
        f[f"Amax_r_{kk}"] = None if not am else round(am[0], 2)
        f[f"Amax_usd_{kk}"] = None if not am else round(am[2], 1)
        for nm, side_ref in (("Wbm", "bb"), ("Amm", None)):
            v = st.get(nm) if st else None
            f[f"{nm}_r_{kk}"] = None if not v else round(v[0], 2)
            if nm == "Wbm":
                f[f"{nm}_bps_{kk}"] = None if not v or not st.get("bb") else round(1e4 * (st["bb"] / v[1] - 1), 1)
            else:
                f[f"{nm}_bps_{kk}"] = None if not v else round(1e4 * (v[1] / g["E"] - 1), 1)
        wb = st.get("Wb") if st else None
        f[f"Wb_r_{kk}"] = None if not wb else round(wb[0], 2)
        f[f"Wb_bps_{kk}"] = None if not wb or not st.get("bb") else round(1e4 * (st["bb"] / wb[1] - 1), 1)  # bps under the best bid
        bm = st.get("Bmax") if st else None
        f[f"Bmax_bps_{kk}"] = None if not bm else round(1e4 * (bm[1] / L - 1), 1)
        f[f"Bmax_r_{kk}"] = None if not bm else round(bm[0], 2)
    # flows
    for lab, a, b in (("pre10", t - 10_000, t), ("post10", t, t + 10_000), ("pre60", t - 60_000, t)):
        m = (trt >= a) & (trt < b)
        f[f"sell_{lab}"] = round(float(usd[m & trbm].sum()), 1)
        f[f"buy_{lab}"] = round(float(usd[m & ~trbm].sum()), 1)
    # the break: bids under L just before vs just after the price reaches L
    if A is not None and "A5" in S and "A2" in S:
        u0, u1 = S["A5"].get("Zu"), S["A2"].get("Zu")
        f["Zu_A5"], f["Zu_A2"] = u0, u1
        m = (trt >= A - 5_000) & (trt < A + 2_000) & trbm & (trp < L - 2 * tick - EPS) & (trp >= g["take"] - EPS)
        f["sold_under_A"] = round(float(usd[m].sum()), 1)
        f["Zu_drop"] = None if not u0 or u1 is None else round(1 - u1 / u0, 3)
    f["desc"] = describe(f)
    extra = dict(pics=pics, fr_t=fr_t, fr_bb=fr_bb, fr_ba=fr_ba, A=A, g=g, nsum=z["normsum"] if "normsum" in z else None, norm1=P.n1) if pic else None
    return f, extra


def describe(f):
    """one line: what the book did (all from the numbers above, no outcome)."""
    p = []
    pt = f.get("px_t_pct")
    p.append(f"price {pt:+.2f} % over L at t" if pt is not None else "no trade before t")
    p.append(f"−60 s: between {fmt_r(f.get('Zbr_m60'))} · at L {fmt_r(f.get('ZLr_m60'))} ({k(f['ZL_m60'] or 0)}$) · under→take {fmt_r(f.get('Zur_m60'))}"
             f" · asks ≤50bp {fmt_r(f.get('Zar_m60'))}")
    p.append(f"t: between {fmt_r(f.get('Zbr_t'))} · at L {fmt_r(f.get('ZLr_t'))} ({k(f['ZL_t'] or 0)}$) · under {fmt_r(f.get('Zur_t'))} · asks {fmt_r(f.get('Zar_t'))}")
    a0, a1 = f.get("Za_m60"), f.get("Za_t")
    if a0 and a1:
        ch = a1 / a0 - 1
        p.append("asks stacking " + f"{ch:+.0%}" if ch >= 0.3 else "asks pulled " + f"{ch:+.0%}" if ch <= -0.3 else f"asks steady {ch:+.0%}")
    if f.get("Amax_r_t") is not None:
        p.append(f"biggest ask {fmt_r(f['Amax_r_t'])} at E{f['Amax_bps_t']:+.0f}bp")
    s, b = f.get("sell_pre10", 0), f.get("buy_pre10", 0)
    p.append(f"last 10 s sells {k(s)}$ / buys {k(b)}$")
    s2, b2 = f.get("sell_post10", 0), f.get("buy_post10", 0)
    p.append(f"next 10 s sells {k(s2)}$ / buys {k(b2)}$")
    if f.get("A_s") is not None:
        x = f"reached L at {f['A_s']:+.1f} s"
        if f.get("ZLr_A") is not None:
            x += f" (at L {fmt_r(f['ZLr_A'])})"
        if f.get("Zu_drop") is not None:
            d = f["Zu_drop"]
            x += f"; bids under L {d:+.0%} in A−5…A+2 s, sold into them {k(f.get('sold_under_A') or 0)}$" if abs(d) >= 0.01 else "; bids under L unchanged"
        p.append(x)
    else:
        p.append("never reached L")
    if f.get("lo_pct") is not None:
        p.append(f"low {f['lo_pct']:+.2f} % at {f['lo_s']:+.0f} s (bids there {fmt_r(f.get('lo_r'))})")
        p.append(f"high {f['hi_pct']:+.2f} % at {f['hi_s']:+.0f} s (asks there {fmt_r(f.get('hi_r'))})")
    return " · ".join(p)


def clean(z):
    """drop the provider's zero-price / zero-size trade rows (12 876 rows in 462 of 1 734 windows; TK-930 took them for arrivals at L)."""
    m = (z["tr_px"] > 0) & (z["tr_qty"] > 0)
    for k in ("tr_t", "tr_px", "tr_qty", "tr_bm"):
        z[k] = z[k][m]
    return z


def one(meta, pic=False):
    z = clean(dict(np.load(f"{RUN}/w/{meta['sym']}-{meta['t']}.npz")))
    return facts_full(meta, z, pic)


def facts_full(meta, z, pic):
    """facts() + the $ that stood at the low / high (needs a second replay pass to the exact moments)."""
    f, extra = facts(meta, z, pic)
    tick = meta["tick"]
    P = Prof(z, tick, meta["D"] if meta.get("n_norm", 0) >= 300 else None)
    for kk, side in (("lo", 0), ("hi", 1)):
        if f.get(f"{kk}_px") is None:
            continue
        T = int(f["t"] + f[f"{kk}_s"] * 1000) - 1
        rp = Replay(z)
        rp.before(T)
        bb, ba = rp.best()
        px = f[f"{kk}_px"]
        sd = rp.b if side == 0 else rp.a
        v = usd_in(sd, px - 2 * tick, px + 2 * tick)
        n = P.normal(side, bb if side == 0 else ba, px - 2 * tick, px + 2 * tick) if (bb and ba) else None
        f[f"{kk}_usd"], f[f"{kk}_r"] = round(v, 1), (None if not n else round(v / n, 2))
    f["desc"] = describe(f)
    return f, extra


def one_safe(meta):
    try:
        return one(meta)[0]
    except Exception as ex:  # noqa: BLE001 — counted, never silent
        return dict(sym=meta["sym"], t=meta["t"], out=meta["out"], error=f"{type(ex).__name__}: {ex}")


def picture(meta, f, extra, path, blind=None):
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.colors as mcolors
    import matplotlib.pyplot as plt

    t, L, tick = meta["t"], float(meta["L"]), meta["tick"]
    pics, g = extra["pics"], extra["g"]
    bbs = [x for x in extra["fr_bb"] if x]
    bas = [x for x in extra["fr_ba"] if x]
    lo_p = max(min(min(bbs), L, g["take"]) * 0.997, min(bbs + [L]) * 0.99)
    hi_p = min(max(max(bas), g["E"]) * 1.003, max(bas + [L]) * 1.01)
    lo_p, hi_p = max(lo_p, L * 0.97), min(hi_p, L * 1.03)
    bin_px = max(tick, L * 0.0004)
    nb = int(math.ceil((hi_p - lo_p) / bin_px)) + 1
    tpb = max(1.0, bin_px / tick)
    ns, n1 = extra["nsum"], extra["norm1"]
    nt = max(1, len(n1[0]) if n1 is not None else 1)
    lev_b = float(ns[0]) / nt if ns is not None and ns[0] > 0 else 1.0
    lev_a = float(ns[1]) / nt if ns is not None and ns[1] > 0 else 1.0
    Mb = np.full((nb, len(pics)), np.nan)
    Ma = np.full((nb, len(pics)), np.nan)
    for j, (T, b, a) in enumerate(pics):
        for side, M, lev in ((b, Mb, lev_b), (a, Ma, lev_a)):
            for p, q in side.items():
                kk = int((p - lo_p) / bin_px)
                if 0 <= kk < nb:
                    M[kk, j] = (0 if np.isnan(M[kk, j]) else M[kk, j]) + p * q / (lev * tpb)
    x0, x1 = -60, (pics[-1][0] - t) / 1000 + 0.2
    ylo, yhi = (lo_p / L - 1) * 100, (lo_p + nb * bin_px) / L * 100 - 100
    fig = plt.figure(figsize=(12, 7.6))
    ax = fig.add_axes([0.06, 0.31, 0.80, 0.63])
    ax2 = fig.add_axes([0.06, 0.07, 0.80, 0.19], sharex=ax)
    cax1, cax2 = fig.add_axes([0.875, 0.31, 0.015, 0.63]), fig.add_axes([0.93, 0.31, 0.015, 0.63])
    nrm = mcolors.LogNorm(vmin=0.25, vmax=16)
    ib = ax.imshow(np.ma.masked_invalid(Mb), origin="lower", aspect="auto", extent=(x0, x1, ylo, yhi), cmap="Blues", norm=nrm, interpolation="nearest")
    ia = ax.imshow(np.ma.masked_invalid(Ma), origin="lower", aspect="auto", extent=(x0, x1, ylo, yhi), cmap="Oranges", norm=nrm, interpolation="nearest")
    ax.axhline(0, color="black", ls="--", lw=1.2, label=f"L = {L:g}")
    ax.axhspan(-2 * tick / L * 100, 2 * tick / L * 100, color="black", alpha=0.06, lw=0)
    nomi = " (nominal)" if g["nominal"] else ""
    if blind:
        nomi = ""
    ax.axhline((g["E"] / L - 1) * 100, color="#2a7f2a", lw=1.0, ls="-.", label=f"entry{nomi}")
    tkp = (g["take"] / L - 1) * 100
    if ylo < tkp < yhi:
        ax.axhline(tkp, color="#2a7f2a", lw=1.0, ls=":", label=f"first take{nomi}")
    sp = (g["stop"] / L - 1) * 100
    if ylo < sp < yhi:
        ax.axhline(sp, color="#c0392b", lw=1.0, ls=":", label=f"stop{nomi}")
    ax.axvline(0, color="#555555", lw=0.8)
    if extra["A"] is not None:
        ax.axvline((extra["A"] - t) / 1000, color="#555555", lw=0.8, ls=":")
    z = extra
    trt = (np.array(z["tr_t"]) - t) / 1000
    trp = (np.array(z["tr_px"]) / L - 1) * 100
    usd = np.array(z["tr_usd"])
    bm = np.array(z["tr_bm"], bool)
    sz = np.clip(np.sqrt(usd) / 4, 2, 120)
    ax.scatter(trt[bm], trp[bm], s=sz[bm], c="#111111", lw=0, alpha=0.75, label="seller hits bid")
    ax.scatter(trt[~bm], trp[~bm], s=sz[~bm], c="#7a3db8", lw=0, alpha=0.75, label="buyer lifts ask")
    ax.set_xlim(x0, x1)
    ax.set_ylim(ylo, yhi)
    ax.set_ylabel("price vs L, %")
    pnl = f"{float(meta['pnl']):+.1f} $" if meta["pnl"] not in ("", None) else ""
    if blind:  # the looking copy: no coin, no date, no outcome, no event kind (touches get a nominal entry like trades)
        ax.set_title(f"event {blind} · 0 = the event time · dotted = price reaches L", fontsize=9.5)
    else:
        ax.set_title(f"{meta['sym']} · {gmt4(t)} GMT+4 · {NAMES.get(meta['out'], meta['out'])} {pnl} · 0 = "
                     + ("signal" if meta["ev"] == "trade" else "lowest trade of the touch") + " · dotted = price reaches L", fontsize=9.5)
    c1 = fig.colorbar(ib, cax=cax1)
    c1.set_label("bids $/level ÷ normal", fontsize=8)
    c2 = fig.colorbar(ia, cax=cax2)
    c2.set_label("asks $/level ÷ normal", fontsize=8)
    ax.legend(loc="upper right", fontsize=7.5, framealpha=0.85, ncol=2)
    # taker flow per second
    sec = np.floor(trt).astype(int)
    xs = np.arange(-60, 61)
    sells = np.array([usd[bm & (sec == s)].sum() for s in xs])
    buys = np.array([usd[~bm & (sec == s)].sum() for s in xs])
    ax2.bar(xs + 0.5, buys / 1000, width=1.0, color="#7a3db8", label="taker buys k$/s")
    ax2.bar(xs + 0.5, -sells / 1000, width=1.0, color="#111111", label="taker sells k$/s")
    ax2.axhline(0, color="#888888", lw=0.6)
    ax2.axvline(0, color="#555555", lw=0.8)
    ax2.set_ylabel("k$ / s")
    ax2.set_xlabel("seconds from the event")
    ax2.legend(loc="upper left", fontsize=7.5)
    for a in (ax, ax2):
        a.set_xlim(x0, x1)
    fig.savefig(path, dpi=100)
    plt.close(fig)


def pick(rows):
    """fixed rule, seed 935: every stop; wins = the 10 biggest + 40 random of the rest; 30 random small minuses; 30 random held touches."""
    rnd = random.Random(935)
    by = {o: sorted([r for r in rows if r["out"] == o], key=lambda r: (r["sym"], r["t"])) for o in OUTS}
    wins = sorted(by["win"], key=lambda r: -float(r["pnl"]))
    out = [("stop", r) for r in sorted(by["stop"], key=lambda r: float(r["pnl"]))]
    top = wins[:10]
    rest = sorted(wins[10:], key=lambda r: (r["sym"], r["t"]))
    out += [("win", r) for r in top] + [("win", r) for r in rnd.sample(rest, 40)]
    out += [("loss", r) for r in rnd.sample(by["loss"], 30)]
    out += [("touch", r) for r in rnd.sample(by["touch"], 30)]
    return out


def ok_metas(rundir):
    ms = [json.loads(x) for x in open(f"{rundir}/meta.jsonl")]
    return [m for m in ms if m["status"] == "ok" and os.path.exists(f"{rundir}/w/{m['sym']}-{m['t']}.npz")]


def main():
    global RUN, GEOM, NOMINAL
    mode, RUN, gpath, out = sys.argv[1:5]
    GEOM, NOMINAL = load_geom(gpath)
    ok = ok_metas(RUN)
    if mode == "facts":
        jobs = int(sys.argv[5]) if len(sys.argv) > 5 else 3
        with Pool(jobs) as p:
            rows = p.map(one_safe, ok, chunksize=1)
        keys = []
        for r in rows:
            keys += [x for x in r if x not in keys]
        with open(out, "w", newline="") as fo:
            w = csv.DictWriter(fo, keys)
            w.writeheader()
            w.writerows(rows)
        print(f"{len(rows)} rows, errors {sum(1 for r in rows if 'error' in r)}")
        return
    os.makedirs(f"{out}/blind", exist_ok=True)
    sel = pick(ok)
    ids = list(range(1, len(sel) + 1))
    random.Random(9351).shuffle(ids)  # blind ids for the looking stage (the key is in sample-facts.csv, opened after the descriptions)
    lines = []
    for i, (lab, m) in enumerate(sel, 1):
        f, extra = one(m, pic=True)
        zz = clean(dict(np.load(f"{RUN}/w/{m['sym']}-{m['t']}.npz")))
        extra.update(tr_t=zz["tr_t"], tr_px=zz["tr_px"], tr_usd=zz["tr_px"] * zz["tr_qty"], tr_bm=zz["tr_bm"])
        name = f"{i:03d}-{lab}-{m['sym']}-{gmt4(m['t'], '%Y%m%d-%H%M%S')}.png"
        picture(m, f, extra, f"{out}/{name}")
        bid = f"X{ids[i - 1]:03d}"
        picture(m, f, extra, f"{out}/blind/{bid}.png", blind=bid)
        f["pic"], f["blind"] = name, bid
        lines.append(f)
        print(i, name, flush=True)
    keys = []
    for r in lines:
        keys += [x for x in r if x not in keys]
    with open(f"{out}/sample-facts.csv", "w", newline="") as fo:
        w = csv.DictWriter(fo, keys)
        w.writeheader()
        w.writerows(lines)


if __name__ == "__main__":
    main()
