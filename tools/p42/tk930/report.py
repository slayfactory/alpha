#!/usr/bin/env python3
"""TK-930: features of the real L2 book around every extracted event, counts by outcome, pictures. Definitions — the prereg
(Chronicle L-791, `kb/task/TK-930/prereg.md`); all cuts fixed before the outcome join.

  python3 report.py <rundir> <outdir> [<tk927 book.jsonl>] [jobs=3]

<rundir>/meta.jsonl + <rundir>/w/<sym>-<t>.npz from extract.py. Writes <outdir>/events-book.csv, counts.md, pictures *.png.
"""
import collections
import csv
import datetime as dt
import json
import math
import os
import random
import sys
from multiprocessing import Pool

import numpy as np

WIN = 60_000
FR = 100  # frame step, ms
OUTS = ["win", "loss", "stop", "touch"]
NAMES = {"win": "win", "loss": "small minus", "stop": "stop", "touch": "held touch"}
EPS = 1e-9


class Replay:
    """the window's book: init levels (±3 % of L) + update rows in file order; state_before(T) applies rows with t < T."""

    def __init__(self, z):
        self.b = dict(zip(z["init_b_px"].tolist(), z["init_b_q"].tolist()))
        self.a = dict(zip(z["init_a_px"].tolist(), z["init_a_q"].tolist()))
        self.rows = list(zip(z["u_t"].tolist(), z["u_snap"].tolist(), z["u_u"].tolist(), z["u_bid"].tolist(), z["u_px"].tolist(), z["u_qty"].tolist()))
        self.i = 0
        self.snap_u = None

    def before(self, T):
        rows, n = self.rows, len(self.rows)
        while self.i < n and rows[self.i][0] < T:
            t, sn, u, bid, px, q = rows[self.i]
            if sn:
                if self.snap_u != u:
                    self.b, self.a, self.snap_u = {}, {}, u
            else:
                self.snap_u = None
            side = self.b if bid else self.a
            if q == 0.0:
                side.pop(px, None)
            else:
                side[px] = q
            self.i += 1

    def best(self):
        return (max(self.b) if self.b else None), (min(self.a) if self.a else None)


def good_trades(px, qty):
    """mask of real prints: CryptoHFTData carries zero-price / zero-size trade rows (12 876 in 462 of 1 734 TK-930 windows,
    TK-935 / TK-937); taken as prints they became «arrivals at L» and the «lowest trade» of 215 held touches."""
    return (np.asarray(px) > 0) & (np.asarray(qty) > 0)


def clean_trades(z):
    m = good_trades(z["tr_px"], z["tr_qty"])
    for k in ("tr_t", "tr_px", "tr_qty", "tr_bm"):
        z[k] = z[k][m]
    return z


def centre(meta, z):
    """the event moment from clean trades: trade = the signal; touch = the first lowest trade in the pivot minute [t_in, t_in + 60 s)
    (extract.py's rule; the pivot minute lies inside the kept window [t − 60 s, t + 60 s])."""
    if meta["ev"] != "touch":
        return int(meta["t"])
    trt = z["tr_t"]
    i = np.where((trt >= meta["t_in"]) & (trt < meta["t_in"] + 60_000))[0]
    return int(trt[i[int(np.argmin(z["tr_px"][i]))]]) if len(i) else int(meta["t"])


def zone(book, L, tick):
    return sum(p * q for p, q in book.b.items() if L - 2 * tick - EPS <= p <= L + 2 * tick + EPS)


def ratio5(norm5, side, d, D, v):
    if d is None:
        return None
    if d > D:
        return -1.0  # L farther than 1 % from the best price: own class
    n = norm5[side, max(0, d)]
    return v / n if n > 0 else None


def cls(r, wall=2.0, thin=0.5):
    if r is None or not math.isfinite(r):
        return "no data"
    if r == -1.0:
        return "L > 1 % away"
    return "wall" if r >= wall else "thin" if r <= thin else "normal"


def sums_1pct(rp, tick, D, norm5):
    bb, ba = rp.best()
    if bb is None or ba is None or bb >= ba:
        return None
    mid = (bb + ba) / 2
    sb = sum(p * q for p, q in rp.b.items() if p >= mid * 0.99)
    sa = sum(p * q for p, q in rp.a.items() if p <= mid * 1.01)
    v = np.zeros(D + 1)
    for p, q in rp.a.items():
        if p <= mid * 1.01:
            d = int(round((p - ba) / tick))
            if d <= D:
                v[d] += p * q
    cs = np.cumsum(np.pad(v, (2, 3)))
    w5 = (cs[5:] - cs[:-5])[: D + 1]
    nz = norm5[1, : D + 1]
    ok = nz > 0
    aw = float((w5[ok] / nz[ok]).max()) if ok.any() else None
    return dict(mid=mid, sb=sb, sa=sa, ask_win_max=aw)


def features(meta, z, bd=None, frames_for_pic=False):
    """meta["t"] = the event moment; meta["t_win"] (if set) = the centre of the kept window — frames outside [t_win − 60 s,
    t_win + 60 s] do not exist (the window's book starts at t_win − 60 s) and are skipped, marked by win_cut_s."""
    t, L, tick, D = meta["t"], float(meta["L"]), meta["tick"], meta["D"]
    tw = meta.get("t_win", t)
    W0, W1 = tw - WIN, tw + WIN
    norm5 = z["norm5"] if "norm5" in z else None
    nsum = z["normsum"] if "normsum" in z else None
    f = dict(sym=meta["sym"], ev=meta["ev"], src=meta["src"], t=t, L=L, out=meta["out"], pnl=meta["pnl"], day=meta["day"], tick=tick,
             exact=meta.get("exact"), n_norm=meta.get("n_norm"), t_win=tw, win_cut_s=round((t - tw) / 1000, 2))
    ok_norm = norm5 is not None and meta.get("n_norm", 0) >= 300 and D
    trt, trp, trq, trbm = z["tr_t"], z["tr_px"], z["tr_qty"], z["tr_bm"]
    trd = trp * trq
    hit = np.where(trp <= L + 2 * tick + EPS)[0]
    if len(hit):
        A = int(trt[hit[0]])
        f["arrival"] = "yes"
    else:
        A = int(trt[int(np.argmin(trp))]) if len(trt) else t
        f["arrival"] = "no"
    f["A_rel_s"] = round((A - t) / 1000, 2)
    rp = Replay(z)
    times = [T for T in range(t - WIN, t + WIN + 1, FR) if W0 <= T <= W1]
    special = {A: "A", t: "t"}
    if t - WIN >= W0:
        special[t - WIN] = "t60"
    if bd:
        for k in bd:
            special.setdefault(k, "bd")
    q = sorted(set(times) | set(special))
    fr_t, fr_z, fr_bb, fr_ba, pic = [], [], [], [], []
    at = {}
    bd_out = []
    for T in q:
        rp.before(T)
        bb, ba = rp.best()
        zz = zone(rp, L, tick)
        if T in special:
            lab = special[T]
            s = sums_1pct(rp, tick, D, norm5) if ok_norm else None
            at[T] = dict(bb=bb, ba=ba, z=zz, s=s)
            if bd and T in bd and s is not None:
                bd_out.append((s["sb"], bd[T][0], s["sa"], bd[T][1]))
        if T in times or T == A:
            fr_t.append(T)
            fr_z.append(zz)
            fr_bb.append(bb)
            fr_ba.append(ba)
            if frames_for_pic and (T - (t - WIN)) % 200 == 0:
                pic.append((T, dict(rp.b), dict(rp.a)))
    fr_t, fr_z = np.array(fr_t), np.array(fr_z)

    def dist(bb):
        return None if bb is None else int(round((bb - L) / tick))

    def r_at(T):
        if T not in at:
            return None  # outside the kept window
        x = at[T]
        return ratio5(norm5, 0, dist(x["bb"]), D, x["z"]) if ok_norm else None

    f["R_L"] = r_at(A)
    f["R_L_t60"] = r_at(t - WIN)
    f["R_L_sig"] = r_at(t)
    f["zone_usd_A"] = round(at[A]["z"], 1)
    f["norm_zone_A"] = None if not ok_norm or dist(at[A]["bb"]) is None or dist(at[A]["bb"]) > D else round(float(norm5[0, max(0, dist(at[A]["bb"]))]), 1)
    f["cls_A"], f["cls_t60"], f["cls_sig"] = cls(f["R_L"]), cls(f["R_L_t60"]), cls(f["R_L_sig"])
    # wall before arrival
    f["before"] = "no data"
    if ok_norm:
        pre = [(i, T) for i, T in enumerate(fr_t) if T <= A]
        best_r, best_i = -1, None
        for i, T in pre:
            d = dist(fr_bb[i])
            r = ratio5(norm5, 0, d, D, fr_z[i])
            if r is not None and r >= 0 and r > best_r:
                best_r, best_i = r, i
        f["R_peak_before"] = best_r if best_i is not None else None
        if best_i is None:
            f["before"] = "no data"
        elif best_r < 2:
            f["before"] = "no wall"
        else:
            P, Qv = fr_z[best_i], at[A]["z"]
            tp = fr_t[best_i]
            m = (trt >= tp) & (trt < A) & trbm & (trp >= L - 2 * tick - EPS) & (trp <= L + 2 * tick + EPS)
            V = float(trd[m].sum())
            f["peak_rel_s"] = round((tp - t) / 1000, 1)
            f["P_usd"], f["sold_into_before"] = round(P, 1), round(V, 1)
            f["before"] = "stayed" if Qv >= 0.5 * P else ("eaten" if V >= 0.5 * (P - Qv) else "pulled")
    # wall at arrival -> fate within 10 s; refill within 30 s
    f["at_arrival"] = "no arrival" if f["arrival"] == "no" else "no wall" if f["cls_A"] != "wall" else None
    f["refill"] = "no arrival" if f["arrival"] == "no" else None
    Qv = at[A]["z"]
    if f["arrival"] == "yes" and Qv > 0:
        m10 = (fr_t >= A) & (fr_t <= A + 10_000)
        if f["cls_A"] == "wall":
            k = np.where(m10)[0]
            j = k[int(np.argmin(fr_z[k]))]
            drop = Qv - fr_z[j]
            m = (trt >= A) & (trt <= fr_t[j]) & trbm & (trp >= L - 2 * tick - EPS) & (trp <= L + 2 * tick + EPS)
            V = float(trd[m].sum())
            f["sold_into_after"] = round(V, 1)
            f["at_arrival"] = "held" if drop < 0.5 * Qv else ("eaten" if V >= 0.5 * drop else "pulled")
        k30 = np.where((fr_t >= A) & (fr_t <= A + 30_000) & (fr_z <= 0.5 * Qv))[0]
        if not len(k30):
            f["refill"] = "not depleted"
        else:
            t0 = fr_t[k30[0]]
            back = np.where((fr_t > t0) & (fr_t <= t0 + 30_000) & (fr_z >= 0.5 * Qv))[0]
            f["refill"] = "refilled" if len(back) else "not refilled"
    elif f["arrival"] == "yes":
        f["refill"] = "empty zone"
    # sides within 1 %
    for lab, T in (("A", A), ("t", t)):
        s = at[T]["s"]
        f[f"bids1_{lab}"] = None if s is None or nsum is None else s["sb"] / nsum[0] if nsum[0] > 0 else None
        f[f"asks1_{lab}"] = None if s is None or nsum is None else s["sa"] / nsum[1] if nsum[1] > 0 else None
        f[f"askwin_{lab}"] = None if s is None else s["ask_win_max"]
    f["cls_bids1_t"] = cls(f["bids1_t"])
    f["cls_asks1_A"] = cls(f["asks1_A"])
    f["askwall_A"] = "no data" if f["askwin_A"] is None else ("ask wall" if f["askwin_A"] >= 3 else "none")
    f["bd"] = bd_out
    for k in list(f):
        if isinstance(f[k], float):
            f[k] = float(f"{f[k]:.6g}")
    extra = dict(fr_t=fr_t, fr_z=fr_z, fr_bb=fr_bb, fr_ba=fr_ba, pic=pic, A=A, nsum=nsum, norm1=z["norm1"] if "norm1" in z else None) if frames_for_pic else None
    return f, extra


RUN = None
BD = {}


def load(meta):
    """the kept window with clean trades + meta at the clean event moment (t_win = the file's centre)."""
    z = clean_trades(dict(np.load(f"{RUN}/w/{meta['sym']}-{meta['t']}.npz")))
    return z, dict(meta, t=centre(meta, z), t_win=int(meta["t"]))


def one(meta, pic=False):
    z, meta = load(meta)
    key = (meta["sym"], int(meta["t_in"]))
    bd = BD.get(key)
    bdm = None
    if bd:
        t927, snaps = bd
        bdm = {}
        for s in snaps:
            T = int(round(t927 + s[0] * 1000))
            if meta["t_win"] - WIN <= T <= meta["t_win"] + WIN and s[2] is not None and s[4] is not None:
                bdm[T] = ((s[3] or 0) + s[4], (s[1] or 0) + s[2])
    f, extra = features(meta, z, bdm, pic)
    return f, extra


def one_safe(meta):
    try:
        return one(meta)[0]
    except Exception as ex:  # noqa: BLE001 — counted in the report, never silent
        return dict(sym=meta["sym"], t=meta["t"], t_win=meta["t"], out=meta["out"], error=f"{type(ex).__name__}: {ex}")


def gmt4(t):
    return (dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%d.%m.%Y %H:%M:%S")


def picture(meta, f, extra, path):
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.colors as mcolors
    import matplotlib.pyplot as plt

    t, L, tick = meta["t"], float(meta["L"]), meta["tick"]
    pic = extra["pic"]
    lo_p = min(min(bb for bb in extra["fr_bb"] if bb), L) * 0.99
    hi_p = max(max(ba for ba in extra["fr_ba"] if ba), L) * 1.01
    lo_p, hi_p = max(lo_p, L * 0.97), min(hi_p, L * 1.03)
    bin_px = max(tick, L * 0.0005)
    nb = int(math.ceil((hi_p - lo_p) / bin_px)) + 1
    tpb = max(1.0, bin_px / tick)
    n1 = extra["norm1"]
    # the coin's normal $ per tick within 1 % (mean over distances, empty ticks included) — so a bin of k ticks compares with k × it
    ns, nt = extra["nsum"], max(1, len(n1[0]) if n1 is not None else 1)  # median Σ$ within 1 % ÷ ticks in 1 % = normal $ per tick
    lev_b = float(ns[0]) / nt if ns is not None and ns[0] > 0 else 1.0
    lev_a = float(ns[1]) / nt if ns is not None and ns[1] > 0 else 1.0
    Mb = np.full((nb, len(pic)), np.nan)
    Ma = np.full((nb, len(pic)), np.nan)
    for j, (T, b, a) in enumerate(pic):
        for side, M, lev in ((b, Mb, lev_b), (a, Ma, lev_a)):
            for p, q in side.items():
                k = int((p - lo_p) / bin_px)
                if 0 <= k < nb:
                    M[k, j] = (0 if np.isnan(M[k, j]) else M[k, j]) + p * q / (lev * tpb)
    x0, x1 = -60, (pic[-1][0] - t) / 1000 + 0.2
    ylo, yhi = (lo_p / L - 1) * 100, (lo_p + nb * bin_px) / L * 100 - 100
    fig, ax = plt.subplots(figsize=(12, 6.5))
    nrm = mcolors.LogNorm(vmin=0.25, vmax=16)
    ib = ax.imshow(np.ma.masked_invalid(Mb), origin="lower", aspect="auto", extent=(x0, x1, ylo, yhi), cmap="Blues", norm=nrm, interpolation="nearest")
    ia = ax.imshow(np.ma.masked_invalid(Ma), origin="lower", aspect="auto", extent=(x0, x1, ylo, yhi), cmap="Oranges", norm=nrm, interpolation="nearest")
    ax.axhline(0, color="black", ls="--", lw=1.2, label=f"L = {L:g}")
    ax.axhspan(-2 * tick / L * 100, 2 * tick / L * 100, color="black", alpha=0.06, lw=0)
    ax.axvline(0, color="#555555", lw=0.8)
    if f["arrival"] == "yes":
        ax.axvline(f["A_rel_s"], color="#555555", lw=0.8, ls=":")
    z = extra
    trt = (np.array(z["tr_t"]) - t) / 1000
    trp = (np.array(z["tr_px"]) / L - 1) * 100
    usd = np.array(z["tr_usd"])
    bm = np.array(z["tr_bm"], bool)
    sz = np.clip(np.sqrt(usd) / 4, 2, 120)
    ax.scatter(trt[bm], trp[bm], s=sz[bm], c="#111111", lw=0, alpha=0.75, label="trade, seller hits bid")
    ax.scatter(trt[~bm], trp[~bm], s=sz[~bm], c="#7a3db8", lw=0, alpha=0.75, label="trade, buyer lifts ask")
    ax.set_xlim(x0, x1)
    ax.set_ylim(ylo, yhi)
    ax.set_xlabel("seconds from the event (0 = signal / lowest trade of the touch; dotted = price reaches L ± 2 ticks)")
    ax.set_ylabel("price vs L, %")
    pnl = f"{float(meta['pnl']) :+.1f} $" if meta["pnl"] not in ("", None) else ""
    before = f["before"]
    ttl = (f"{meta['sym']} · {gmt4(t)} GMT+4 · {NAMES.get(meta['out'], meta['out'])} {pnl} · "
           + (f"bids at L ±2 ticks when price arrives: {f['cls_A']} ×{f['R_L']:.1f}" if f['R_L'] is not None and f['R_L'] >= 0 else f"bids at L: {f['cls_A']}")
           + f" · wall in the minute before: {before}")
    ax.set_title(ttl, fontsize=9.5)
    c1 = fig.colorbar(ib, ax=ax, pad=0.01, fraction=0.035)
    c1.set_label("bids: $ per level ÷ the coin's normal level", fontsize=8)
    c2 = fig.colorbar(ia, ax=ax, pad=0.02, fraction=0.035)
    c2.set_label("asks: $ per level ÷ normal", fontsize=8)
    ax.legend(loc="upper right", fontsize=8, framealpha=0.85)
    fig.tight_layout()
    fig.savefig(path, dpi=110)
    plt.close(fig)


def table(rows, key, cols, title):
    ev = [r for r in rows if r.get(key) is not None]
    defined = [r for r in ev if r[key] not in ("no data",)]
    n_col = collections.Counter(r[key] for r in defined)
    nd = collections.Counter(r["out"] for r in defined)
    cnt = collections.Counter((r["out"], r[key]) for r in ev)
    usd = collections.defaultdict(float)
    for r in ev:
        if r["out"] != "touch":
            usd[(r["out"], r[key])] += float(r["pnl"]) * 1.0
    L = [f"**{title}**", "", "| outcome | n with data | " + " | ".join(cols) + " | no data |", "|---|---|" + "---|" * (len(cols) + 1)]
    for o in OUTS:
        cells = []
        for c in cols:
            e = nd[o] * n_col[c] / len(defined) if defined else 0
            m = f" · {usd[(o, c)]:+.0f} $" if o != "touch" and cnt[(o, c)] else ""
            cells.append(f"{cnt[(o, c)]} (exp {e:.1f}){m}")
        L.append(f"| {NAMES[o]} | {nd[o]} | " + " | ".join(cells) + f" | {cnt[(o, 'no data')]} |")
    L.append(f"| all | {len(defined)} | " + " | ".join(str(n_col[c]) for c in cols) + f" | {len(ev) - len(defined)} |")
    return "\n".join(L) + "\n"


def main(rundir, outdir, bdpath=None, jobs=3):
    global RUN
    RUN = rundir
    os.makedirs(outdir, exist_ok=True)
    metas = [json.loads(x) for x in open(f"{rundir}/meta.jsonl")]
    st = collections.Counter((m["status"], m["out"]) for m in metas)
    if bdpath:
        for ln in open(bdpath):
            r = json.loads(ln)
            if r.get("snaps"):
                BD[(r["sym"], int(r["t_in"]))] = (int(r["t_ref"]), r["snaps"])
    ok = [m for m in metas if m["status"] == "ok" and os.path.exists(f"{rundir}/w/{m['sym']}-{m['t']}.npz")]
    if os.environ.get("PICS_ONLY"):  # re-draw the pictures from an existing events-book.csv
        rows = list(csv.DictReader(open(f"{outdir}/events-book.csv")))
        for r in rows:
            r["t"] = int(r["t"])
            r["t_win"] = int(r.get("t_win") or r["t"])
        return pictures(rows, ok, rundir, outdir)
    with Pool(jobs) as p:
        rows = p.map(one_safe, ok, chunksize=4)
    errs = [r for r in rows if "error" in r]
    rows = [r for r in rows if "error" not in r]
    keys = []
    for r in rows:
        keys += [k for k in r if k not in keys and k != "bd"]
    with open(f"{outdir}/events-book.csv", "w", newline="") as fo:
        w = csv.DictWriter(fo, keys, extrasaction="ignore")
        w.writeheader()
        w.writerows(rows)
    # bookDepth cross-check
    rb = [(a / b) for r in rows for a, b, _, _ in r["bd"] if b > 0]
    ra = [(c / d) for r in rows for _, _, c, d in r["bd"] if d > 0]
    md = ["# TK-930 counts (generated by tools/p42/tk930/report.py)", ""]
    md.append("Status of the events (t >= 28.06.2025): " + ", ".join(f"{s} {o} {n}" for (s, o), n in sorted(st.items())))
    md.append(f"Feature errors: {len(errs)} " + "; ".join(e["error"] for e in errs[:3]))
    md.append(f"bookDepth cross-check (my Σ within 1 % ÷ archive ±1 %, every 30-s snapshot inside the windows): bids n {len(rb)}, "
              f"within ±10 % {sum(1 for x in rb if 0.9 <= x <= 1.1)}, within ±25 % {sum(1 for x in rb if 0.75 <= x <= 1.25)}, p10 / p50 / p90 "
              f"{np.percentile(rb, 10):.3f} / {np.percentile(rb, 50):.3f} / {np.percentile(rb, 90):.3f}; asks n {len(ra)}, within ±10 % "
              f"{sum(1 for x in ra if 0.9 <= x <= 1.1)}, p10 / p50 / p90 {np.percentile(ra, 10):.3f} / {np.percentile(ra, 50):.3f} / {np.percentile(ra, 90):.3f}" if rb and ra else "bookDepth: none")
    md.append("")
    T = [("cls_A", ["wall", "normal", "thin", "L > 1 % away"], "Bids at L ± 2 ticks when the price reaches L (τ), vs the coin's normal at that distance"),
         ("cls_t60", ["wall", "normal", "thin", "L > 1 % away"], "Bids at L ± 2 ticks one minute before the event"),
         ("cls_sig", ["wall", "normal", "thin", "L > 1 % away"], "Bids at L ± 2 ticks at the event time t (trade = signal)"),
         ("before", ["no wall", "stayed", "eaten", "pulled"], "Wall at L in the minute before the price arrives: its fate"),
         ("at_arrival", ["no wall", "held", "eaten", "pulled", "no arrival"], "Wall at L when the price arrives: within 10 s"),
         ("refill", ["not depleted", "refilled", "not refilled", "empty zone", "no arrival"], "L-zone refill after the price arrives"),
         ("cls_asks1_A", ["wall", "normal", "thin"], "Asks within 1 % above the mid at τ vs normal"),
         ("askwall_A", ["ask wall", "none"], "Any 5-level ask window within 1 % >= 3 × its normal at τ"),
         ("cls_bids1_t", ["wall", "normal", "thin"], "Bids within 1 % below the mid at t vs normal (TK-927 band analogue)"),
         ("arrival", ["yes", "no"], "Price reaches L ± 2 ticks inside [t − 60 s, t + 60 s]")]
    for key, cols, title in T:
        md.append(table(rows, key, cols, title))
        if key in ("cls_A", "before", "at_arrival", "cls_sig"):
            md.append(table([r for r in rows if r["ev"] == "trade"], key, cols, f"{title} — trades only (expected among win / small minus / stop)"))
        for y in ("2025", "2026"):
            md.append(table([r for r in rows if r["day"].startswith(y)], key, cols, f"{title} — {y}"))
    open(f"{outdir}/counts.md", "w").write("\n".join(md))
    print("\n".join(md[:8]))
    pictures(rows, ok, rundir, outdir)


def pictures(rows, ok, rundir, outdir, only=None):
    """fixed rule, seed 930 (prereg). only = {(sym, window t)} to re-draw a subset (env PICS_KEYS="SYM:t,SYM:t")."""
    if only is None and os.environ.get("PICS_KEYS"):
        only = {(k.split(":")[0], int(k.split(":")[1])) for k in os.environ["PICS_KEYS"].split(",")}
    rnd = random.Random(930)
    by = collections.defaultdict(list)
    for r in rows:
        by[r["out"] if r["src"] != "bot" or r["ev"] != "trade" else "bot"].append(r)
    for k in by:
        by[k].sort(key=lambda r: (r["sym"], r["t_win"]))  # the window key: the picks do not move with the event moment
    pick = []
    wins = sorted(by["win"], key=lambda r: -float(r["pnl"]))
    pick += [("win", r) for r in wins[:2]] + [("win", r) for r in rnd.sample(wins[2:], max(0, min(2, len(wins) - 2)))]
    stops = sorted(by["stop"], key=lambda r: float(r["pnl"]))
    pick += [("stop", r) for r in stops[:3]] + [("stop", r) for r in rnd.sample(stops[3:], max(0, min(1, len(stops) - 3)))]
    pick += [("loss", r) for r in rnd.sample(by["loss"], min(2, len(by["loss"])))]
    pick += [("touch", r) for r in rnd.sample(by["touch"], min(4, len(by["touch"])))]
    pick += [("bot", r) for r in by["bot"]]
    old = [ln.split(",") for ln in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "tk927_examples.csv"))] if os.path.exists(
        os.path.join(os.path.dirname(os.path.abspath(__file__)), "tk927_examples.csv")) else []
    def g4(t):
        return (dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%Y%m%d-%H%M")

    idx = {(r["sym"], g4(r["t_win"])): r for r in rows}
    for o in old:
        r = idx.get((o[0].strip(), o[1].strip()))
        if r is not None and not any(r is x for _, x in pick):
            pick.append(("tk927", r))
    mm = {(m["sym"], m["t"]): m for m in ok}
    drawn = 0
    for i, (lab, r) in enumerate(pick, 1):
        m = mm[(r["sym"], r["t_win"])]
        if only is not None and (m["sym"], m["t"]) not in only:
            continue
        f, extra = one(m, pic=True)
        z, mc = load(m)
        extra.update(tr_t=z["tr_t"], tr_px=z["tr_px"], tr_usd=z["tr_px"] * z["tr_qty"], tr_bm=z["tr_bm"])
        d = (dt.datetime.fromtimestamp(m["t"] / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%Y%m%d-%H%M%S")  # file name = the window
        picture(mc, f, extra, f"{outdir}/{i:02d}-{lab}-{m['out']}-{m['sym']}-{d}.png")
        drawn += 1
    print(f"{drawn} of {len(pick)} pictures drawn")


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], a[3] if len(a) > 3 else None, int(a[4]) if len(a) > 4 else 3)
