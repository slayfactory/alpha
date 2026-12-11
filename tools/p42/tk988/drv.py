#!/usr/bin/env python3
"""TK-988 day driver (prereg `kb/task/TK-988/prereg.md`): one coin-day → triggers → jobs → entries (pricing a / b) → paths and exits → records.

Stage 1 is cheap and vectorised (zone minutes, near best from a global 100-ms grid, wall prints), the book is replayed only where it can matter:
the wall's ZL at candidate grid points (rounds of growing chunks until the first hit), a 1-s ZL history for S0 / P_run, the path rounds of a job.
Deviations from a literal «ZL at every 100 ms» (all counted / documented in the card): S0 and P_run are the max of 1-s samples (+ the queried points);
I candidates beyond the first 20 000 points of an episode are not scanned (counted).
"""
import collections
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk977"))
sys.path.insert(0, os.path.join(HERE, "..", "tk956"))
from sim import *  # noqa: E402,F401,F403
import sim  # noqa: E402
import run as r977  # noqa: E402  (tk977/run.py)

THS = (0.45, 1.0)
T_LONG, T_SHORT = 10_000, 1_000    # Amendment 2: T = 10 s as filed; T = 1 s family counted, run only if it has ≥ 1.5 × the T = 10 s first triggers at θ = 1 (critic review 4)
TS = (T_LONG, T_SHORT)
GRID_T = T_SHORT                     # the grid starts at t0 + GRID_T (the c2 gate sets T_LONG to compare the first triggers of the two grid starts)
CHUNKS = (48, 480, 4_800, 48_000, 10 ** 9)
I_MAX = 20_000
PATH_ROUNDS = (600, 3_600, 10 ** 9)


class Day:
    def __init__(self, sp, lv):
        A, meta, S = r977.store_arrays(sp)
        ko = np.argsort(A["tr_k"], kind="stable")
        A["_ko"], A["_ks"] = ko, A["tr_k"][ko]
        self.A, self.S, self.lv = A, S, lv
        self.off = S["k0"] + S["kmin"]
        g = np.arange(S["d0"], S["t_hi"], STEP, dtype=np.int64)
        q = Qb()
        b = q.add(g)
        st = q.run(A)[b]
        self.G = dict(g=g, bb=st["bb"], ba=st["ba"], okb=(st["bb"] >= 0) & (st["ba"] >= 0) & (st["bb"] < st["ba"]), cov=covered_win(g, S))
        self.g0 = int(g[0])


def wall_prints(A, c, d):
    """(t, $) of the aggressor prints that hit the wall (buys into an ask wall) at the levels c ± 2, time-sorted."""
    lo, hi = np.searchsorted(A["_ks"], c - 2, "left"), np.searchsorted(A["_ks"], c + 2, "right")
    idx = A["_ko"][lo:hi]
    idx = idx[(~A["tr_sell"][idx]) if d == 1 else A["tr_sell"][idx]]
    idx = np.sort(idx)
    return A["tr_t"][idx], A["tr_q"][idx] * A["tr_p"][idx]


def f10_at(tp, usd, g):
    cs = np.r_[0.0, np.cumsum(usd)]
    return cs[np.searchsorted(tp, g, "left")] - cs[np.searchsorted(tp, g - 10_000, "left")]


def cand_points(D, e, full=False):
    """Stage 1 for one episode → dict(zone θ flags, ML candidate points, I candidate points) or None. The grid runs from first_zone − 5 s (full=True: from
    t0 + T, the identity check of critic C2) to the end of the episode / of the covered store day — no other cut."""
    G, S, lv, A = D.G, D.S, D.lv, D.A
    px, d, c = A["px"], e["d"], e["c"]
    t_lo = e["t0"] + GRID_T   # (T = 10 s hits are the points ≥ t0 + 10 s of this grid) c2 (12.12): the first_zone − 5 s shortcut missed earlier triggers on 3 of 10 coin-days — always from t0 + T
    hi = min(e["tend"], S["t_hi"])   # Amendment 2: no 61-min span; the window (7a) is the cov flag of the trigger
    if hi <= t_lo:
        return None
    mins = np.arange(t_lo // 60000, (hi - 1) // 60000 + 1)
    Lm = lv.at(mins * 60000)
    Lp = Lm["hi"] if d == 1 else Lm["lo"]
    age = Lm["agehi"] if d == 1 else Lm["agelo"]
    with np.errstate(all="ignore"):
        xw = d * (px[c] - Lp) / Lp * 1e4
        zm = Lm["valid"] & (age >= 5) & (xw >= ZONE[0]) & (xw <= ZONE[1]) & (Lm["natr"] >= THS[0])
    out = dict(zone={th: bool((zm & (Lm["natr"] >= th)).any()) for th in THS}, t_lo=int(t_lo), hi=int(hi))
    if not zm.any():
        return out
    first = (mins[zm] * 60000 - D.g0) // STEP
    idx = (first[:, None] + np.arange(60000 // STEP)[None, :]).ravel()
    idx = idx[(idx >= 0) & (idx < len(G["g"]))]
    g = G["g"][idx]
    s = (g >= t_lo) & (g < hi)
    idx, g = idx[s], g[s]
    nat = Lm["natr"][g // 60000 - mins[0]]
    okb = G["okb"][idx]
    near = (G["ba"] if d == 1 else G["bb"])[idx]
    nc = np.clip(near, 0, len(px) - 1)
    edge = c - 2 * d
    gap = d * (edge - near)
    pn = px[nc]
    dist = np.abs(px[edge] - pn) / pn * 1e4
    ml = okb & (gap >= 1) & ((dist <= D_BPS) | (gap <= D_TICKS))
    tp, usd = wall_prints(A, c, d)
    f10 = f10_at(tp, usd, g) if len(tp) else np.zeros(len(g))
    ic = okb & (f10 >= F10_SHARE * WALL_MIN) & (d * (near - (c + 2 * d)) < 0)
    out.update(m_idx=idx[ml], m_g=g[ml], m_nat=nat[ml], m_cov=G["cov"][idx[ml]], i_idx=idx[ic], i_g=g[ic], i_nat=nat[ic], i_cov=G["cov"][idx[ic]],
               i_f10=f10[ic], i_near=near[ic], okb_any=bool(okb.any()))
    return out


def zl_rounds(A, items):
    """items: dicts with c, side, pts (sorted times), nat, cv. Fills it['zl'] progressively; it['hit'][(th, 'any'|'cov')] = index in pts or −1."""
    for it in items:
        it["zl"] = np.full(len(it["pts"]), np.nan)
        it["pos"] = 0
        it["hit"] = {(th, T): -1 for th in THS for T in TS}
    for ch in CHUNKS:
        act = [it for it in items if it["hit"][(THS[1], T_LONG)] < 0 and it["pos"] < len(it["pts"])]
        if not act:
            break
        q = Qb()
        refs = []
        for it in act:
            a, b = it["pos"], min(len(it["pts"]), it["pos"] + ch)
            refs.append((it, a, b, q.add(it["pts"][a:b], 0, 0, None, it["c"], it["side"])))
        res = q.run(A)
        for it, a, b, bi in refs:
            it["zl"][a:b] = res[bi]["zl"]
            it["pos"] = b
            z = it["zl"][:b] >= WALL_MIN
            for T in TS:
                mT = it["pts"][:b] >= it["t0"] + T
                for th in THS:
                    h = z & (it["nat"][:b] >= th) & mT
                    if h.any():
                        it["hit"][(th, T)] = int(np.argmax(h))
    return items


def hist_zl(A, items):
    """items with c, side, t_from, t_to → it['ht'], it['hz']: ZL on a 1-s grid [t_from, t_to)."""
    q = Qb()
    refs = []
    for it in items:
        t = np.arange(it["t_from"], max(it["t_to"], it["t_from"] + 1), 1000, dtype=np.int64)[:100_000]
        it["ht"] = t
        refs.append((it, q.add(t, 0, 0, None, it["c"], it["side"])))
    res = q.run(A)
    for it, b in refs:
        it["hz"] = res[b]["zl"]


def find_triggers(D, E, fun, full=False, only=None, batch=150):
    """Episodes in batches (memory: a coin-day can carry 33 000 episodes)."""
    idx = np.flatnonzero(E["P"] >= WALL_MIN) if only is None else np.asarray(only)
    out = []
    for a in range(0, len(idx), batch):
        out += _find_batch(D, E, fun, full, idx[a:a + batch])
    return out


def _find_batch(D, E, fun, full, only):
    """E: arrays of one coin-day. Returns moments (first-any and first-covered per episode / kind / θ) with S0, and the funnel counters `fun`."""
    A, S, G = D.A, D.S, D.G
    px = A["px"]
    eps = []
    for i in only:
        c = int(E["c"][i] - D.off)
        d = 1 if E["ask"][i] else -1
        if c < 6 or c + 6 >= len(px):
            fun["skip: c outside the store frame"] += 1
            continue
        e = dict(i=int(i), id=int(E["id"][i]), d=d, c=c, t0=int(E["t0"][i]), tend=INF if E["tend"][i] < 0 else int(E["tend"][i]), fz=int(E["fz"][i]),
                 dirty=bool(E["dirty"][i]), why=int(E["why"][i]), side=1 if d == 1 else 0)
        for th in THS:
            fun[(th, "episodes P ≥ 12 500 $, approached")] += 1
        cp = cand_points(D, e, full)
        if cp is None:
            fun["no grid: episode ended before the approach (t_end ≤ first_zone − 5 s or t0 + T)" if e["tend"] <= max(e["t0"] + T_MS, e["fz"] - 5000) else
                "no grid: approach at the end of the store day"] += 1
            continue
        for th in THS:
            if cp["zone"][th]:
                fun[(th, "zone minute (level, age ≥ 5, x_w, NATR)")] += 1
        e["cp"] = cp
        eps.append(e)
    # ---- ML rounds
    items = []
    for e in eps:
        cp = e["cp"]
        if "m_g" in cp and len(cp["m_g"]):
            e["ml"] = dict(c=e["c"], side=e["side"], pts=cp["m_g"], nat=cp["m_nat"], cv=cp["m_cov"], t0=e["t0"])
            items.append(e["ml"])
            for th in THS:
                if (cp["m_nat"] >= th).any():
                    fun[(th, "+ near best within D under the edge (book ok)")] += 1
    zl_rounds(A, items)
    # ---- I candidates + history (S0 / P_run)
    hitems = []
    for e in eps:
        cp = e["cp"]
        if "i_g" in cp and len(cp["i_g"]):
            n_i = len(cp["i_g"])
            if n_i > I_MAX:
                fun["I candidates beyond 20 000 (dropped)"] += n_i - I_MAX
            e["it"] = dict(c=e["c"], side=e["side"], pts=cp["i_g"][:I_MAX], nat=cp["i_nat"][:I_MAX], cv=cp["i_cov"][:I_MAX], near=cp["i_near"][:I_MAX], t0=e["t0"])
            for th in THS:
                if (cp["i_nat"][:I_MAX] >= th).any():
                    fun[(th, "I: wall hit by prints ≥ 0,5 · 12 500 $ in 10 s, price before the far edge")] += 1
        mt = [int(e["ml"]["pts"][k]) for k in e["ml"]["hit"].values() if k >= 0] if "ml" in e else []
        need = max(([int(e["it"]["pts"][-1])] if "it" in e else []) + mt) if ("it" in e or mt) else None
        if need is not None:
            e["hi"] = dict(c=e["c"], side=e["side"], t_from=max(e["t0"], S["d0"]), t_to=int(need) + 1)
            hitems.append(e["hi"])
    hist_zl(A, hitems)
    # I zl at candidate points (one round)
    iitems = [e["it"] for e in eps if "it" in e]
    if iitems:
        q = Qb()
        refs = [(it, q.add(it["pts"], 0, 0, None, it["c"], it["side"])) for it in iitems]
        res = q.run(A)
        for it, b in refs:
            it["zl"] = res[b]["zl"]
    out = []
    for e in eps:
        hi_ = e.get("hi")
        e_small = {k: v for k, v in e.items() if k in ("i", "id", "d", "c", "t0", "tend", "fz", "dirty", "why", "side")}

        def s0_of(t, z_at):
            if hi_ is None:
                return float(z_at)
            z = hi_["hz"][hi_["ht"] <= t]
            m = float(np.nanmax(z)) if len(z) and np.isfinite(z).any() else 0.0
            return max(m, float(z_at))

        def add(kind, th, T, it, k):
            out.append(dict(e=e_small, kind=kind, th=th, T=T, w="any", t=int(it["pts"][k]), idx=int((it["pts"][k] - D.g0) // STEP), cov=bool(it["cv"][k]),
                            nat=float(it["nat"][k]), S0=s0_of(it["pts"][k], it["zl"][k])))

        if "ml" in e:
            it = e["ml"]
            for T in TS:
                sfx = "" if T == T_LONG else " [T = 1 s]"
                for th in THS:
                    kc = it["hit"][(th, T)]
                    if kc >= 0:
                        add("ml", th, T, it, kc)
                        fun[(th, "+ wall ≥ 12 500 $ (a trigger exists)" + sfx)] += 1
                    if kc >= 0 and it["cv"][kc]:
                        fun[(th, "+ covered window (7a)" + sfx)] += 1
                        if not e["dirty"]:
                            fun[(th, "+ not dirty (kept, full)" + sfx)] += 1
                            if it["pts"][kc] < S["cut"]:
                                fun[(th, "+ gap-clean (primary)" + sfx)] += 1
        if "it" in e:
            it = e["it"]
            ht, hz = hi_["ht"], hi_["hz"]
            allt = np.r_[ht, it["pts"]]
            allz = np.nan_to_num(np.r_[hz, it["zl"]])
            o = np.argsort(allt, kind="stable")
            rm = np.maximum.accumulate(allz[o])
            inv = np.empty(len(o), np.int64)
            inv[o] = np.arange(len(o))
            prun = rm[inv[len(ht):]]
            ok = (prun >= WALL_MIN) & (it["zl"] >= POS) & (cp_f10(e, it) >= F10_SHARE * prun)
            for T in TS:
                for th in THS:
                    h = ok & (it["nat"] >= th) & (it["pts"] >= e["t0"] + T)
                    if h.any():
                        add("into", th, T, it, int(np.argmax(h)))
                        if it["cv"][int(np.argmax(h))]:
                            fun[(th, "I: trigger, covered window (7a)" + ("" if T == T_LONG else " [T = 1 s]"))] += 1
    return out


def cp_f10(e, it):
    """F10 of the I candidate points (recomputed from the prints, same function as stage 1)."""
    return e["cp"]["i_f10"][:len(it["pts"])]


# ---------------------------------------------------------------- jobs
def reach_time(D, d, k_from, edge=None, level=None):
    """first grid time after index k_from at which the near best is at / beyond the near edge (tick) or the price level; INF none (within 61 s)."""
    G, px = D.G, D.A["px"]
    n = min(len(G["g"]), k_from + 1 + 610)
    near = (G["ba"] if d == 1 else G["bb"])[k_from + 1:n]
    ok = G["okb"][k_from + 1:n]
    if edge is not None:
        hit = ok & (d * (near - edge) >= 0)
    else:
        hit = ok & (d * (px[np.clip(near, 0, len(px) - 1)] - level) >= 0)
    return int(G["g"][k_from + 1 + int(np.argmax(hit))]) if hit.any() else INF


def build_jobs(D, E, sym, day, moms, base):
    """Kept moments (covered, not dirty) → jobs; dedupe (episode, kind, t); th0 / th1 = the job belongs to the θ = 0.45 / θ = 1 rows. The base per θ."""
    S, lv = D.S, D.lv
    jobs, seen = [], {}
    for m in moms:
        e = m["e"]
        if not m["cov"] or e["dirty"]:   # Amendment 2 (7a): the FIRST trigger decides; failing the window = dropped, never replaced
            continue
        d, c, t = e["d"], e["c"], m["t"]
        kds = ("M", "L") if m["kind"] == "ml" else ("I",)
        if (e["id"], m["kind"], t, kds[0]) in seen:
            for kd in kds:
                jj = seen[(e["id"], m["kind"], t, kd)]
                f1, f0 = ("th1", "th0") if m["T"] == T_LONG else ("s1", "s0")
                jj[f1] = jj[f1] or m["th"] >= 1.0
                jj[f0] = jj[f0] or m["th"] < 1.0
            continue
        L = lv.at(np.array([t]))
        Lp = float((L["hi"] if d == 1 else L["lo"])[0])
        k = int(m["idx"])
        near = int((D.G["ba"] if d == 1 else D.G["bb"])[k])
        x = d * (D.A["px"][near] - Lp) / Lp * 1e4 if near >= 0 else np.nan
        for kd in kds:
            j = dict(sym=sym, day=day, ep=e["id"], d=d, c=c, side=e["side"], t_g=t, th1=bool(m["th"] >= 1.0 and m["T"] == T_LONG), th0=bool(m["th"] < 1.0 and m["T"] == T_LONG),
                     s1=bool(m["th"] >= 1.0 and m["T"] == T_SHORT), s0=bool(m["th"] < 1.0 and m["T"] == T_SHORT), wage=int(t - e["t0"]), clean=bool(t < S["cut"]),
                     L=Lp, natr=float(m["nat"]), S0=float(m["S0"]), t_end_ep=int(e["tend"]), t_cancel_ep=int(e["tend"]) if e["why"] == 1 else INF,
                     t_reach=reach_time(D, d, k, edge=c - 2 * d), band=int(band_of(np.array([x]))[0]) if np.isfinite(x) else -1, x=float(x), wall=True,
                     bd=0, entered=True, kind=kd)
            jobs.append(j)
            seen[(e["id"], m["kind"], t, kd)] = j
    for b in base:
        d, t = b["d"], b["t"]
        k = int((t - D.g0) // STEP)
        for kd in ("M", "L"):
            jobs.append(dict(sym=sym, day=day, ep=-1, d=d, c=-1, side=1 if d == 1 else 0, t_g=t, th1=b["b1"], th0=b["b045"], s1=b["b1"], s0=b["b045"], wage=-1, clean=b["clean"], L=b["L"],
                             natr=b["natr"], S0=0.0, t_end_ep=INF, t_cancel_ep=INF, t_reach=reach_time(D, d, k, level=b["L"]), band=b["band"], x=b["x"],
                             wall=False, kind=kd, bd=1, entered=b["entered"]))
    return jobs


# ---------------------------------------------------------------- entries, paths, exits
def ran_flag(lv, j):
    """«ran without us» of an unfilled limit — from the minute bars m + 1 … m + 60 after t_g (Amendment 2: the bars, not the tape — holes do not touch them)."""
    jm = j["t_g"] // 60000 - lv.m0
    if jm < 0 or jm + 61 >= lv.n:
        return False
    x = lv.h[jm + 1:jm + 61] if j["d"] == 1 else lv.l[jm + 1:jm + 61]
    x = x[np.isfinite(x)]
    if not len(x):
        return False
    return bool((x.max() >= j["L"]) if j["d"] == 1 else (x.min() <= j["L"]))


def path_round(A, js, nlo, nhi):
    """extend the 100-ms path of jobs `js` (their grid t_g + STEP·k, k = nlo + 1 … nhi) with bb, ba, zl."""
    q = Qb()
    refs = []
    for j in js:
        g = j["t_g"] + STEP * np.arange(nlo + 1, nhi + 1, dtype=np.int64)
        refs.append((j, g, q.add(g, 0, 0, None, j["c"] if j["wall"] else -1, j["side"])))
    res = q.run(A)
    for j, g, b in refs:
        p = j.setdefault("path", dict(g=np.zeros(0, np.int64), bb=np.zeros(0, np.int64), ba=np.zeros(0, np.int64), zl=np.zeros(0)))
        p["g"] = np.r_[p["g"], g]
        p["bb"] = np.r_[p["bb"], res[b]["bb"]]
        p["ba"] = np.r_[p["ba"], res[b]["ba"]]
        p["zl"] = np.r_[p["zl"], res[b]["zl"]]


def run_trades(D, trades):
    """trades: dicts with job j, tag, px, qty, taker, t_fill. Adds x['P'] / x['W'] = dict(kind, t_x, px_x, net, gross); resolves paths in rounds."""
    A, S = D.A, D.S
    for tr in trades:
        j = tr["j"]
        d = j["d"]
        N = j["natr"] / 100.0 * j["L"]
        tr["N"], tr["tgt"], tr["stop"] = N, j["L"] + d * N, tr["px"] - d * STOP_N * N
        tr["x"], tr["skip"] = {}, None
        if not d * (tr["tgt"] - tr["px"]) > 0:
            tr["skip"] = "entry beyond target"
            continue
        kT = int(tick_of(tr["tgt"], d, S))
        # Amendment 2 (7b): a hole / the end of the store day before the exit censors the trade — closed at market on the last grid time before it
        t_hole = t_hole_after(S, tr["t_fill"])
        t_cens = j["t_g"] + STEP * ((t_hole - LAT - 1 - j["t_g"]) // STEP)
        t_cap = min(tr["t_fill"] + CAP_MS, t_cens)
        tr["cens_cap"] = bool(t_cens < tr["t_fill"] + CAP_MS)
        tr["t_cap"] = t_cap
        if t_cens <= tr["t_fill"]:       # the fill itself lies at the edge of a hole / the store day: no grid time between fill and hole
            tr["skip"] = "entry at a hole"
            continue
        tr["t_tgt"] = target_scan(A["tr_t"], A["tr_k"], A["tr_sell"], tr["t_fill"], t_cap, kT, d)
        tr["pxT"] = float((kT + S["k0"] + S["kmin"]) * S["tick"])
        tr["sets"] = ["P"] + (["W"] if j["wall"] else [])
        tr["pend"] = set(tr["sets"])
        need_t = t_cap if tr["t_tgt"] < 0 else tr["t_tgt"] - LAT
        tr["need_k"] = int(max(0, -(-(need_t - j["t_g"]) // STEP) + 1))   # grid index with g ≥ need
    live = [t for t in trades if t["skip"] is None]
    done_k = collections.defaultdict(int)
    for rk in PATH_ROUNDS:
        jobs_need = {}
        for t in live:
            if t["pend"]:
                jid = id(t["j"])
                jobs_need[jid] = (t["j"], max(jobs_need.get(jid, (None, 0))[1], t["need_k"]))
        if not jobs_need:
            break
        ext = []
        for jid, (j, need) in jobs_need.items():
            have = done_k[jid]
            if have >= need:
                continue
            ext.append((j, have, min(need, have + rk if rk < 10 ** 9 else need)))
        by_to = collections.defaultdict(list)
        for j, a, b in ext:
            by_to[(a, b)].append(j)
        for (a, b), js in by_to.items():
            path_round(A, js, a, b)
            for j in js:
                done_k[id(j)] = b
        for t in live:
            if not t["pend"]:
                continue
            j, p = t["j"], t["j"].get("path")
            if p is None:
                continue
            k0 = int((t["t_fill"] - j["t_g"]) // STEP)
            if k0 < 0:
                k0 = 0
            n = len(p["g"])
            if k0 > n:      # the path round has not reached the fill yet: an empty scan, the next round continues (found on AIOUSDT 2026-02-22: np.zeros(n − k0) crashed)
                k0 = n
            for name in list(t["pend"]):
                wall = name == "W"
                ix, kind = exit_scan(p["g"][k0:n], p["bb"][k0:n], p["ba"][k0:n], p["zl"][k0:n] if wall else np.zeros(n - k0), j["d"], j["c"], j["S0"],
                                     t["stop"], t["t_cap"], j["t_cancel_ep"], wall, A["px"], REFILL)
                t_x = int(p["g"][k0 + ix]) if ix >= 0 else None
                if t_x is not None or n >= t["need_k"]:
                    if t["t_tgt"] >= 0 and (t_x is None or t["t_tgt"] < t_x + LAT):
                        t["x"][name] = dict(kind=6, t_x=int(t["t_tgt"]), px_x=t["pxT"])
                    elif t_x is not None:
                        t["x"][name] = dict(kind=7 if (kind == 5 and t["cens_cap"]) else int(kind), t_x=t_x, px_x=np.nan)
                    else:
                        t["x"][name] = dict(kind=0, t_x=None, px_x=np.nan)
                    t["pend"].discard(name)
                    if wall and t["x"][name]["kind"] != 1 and len(p["zl"]):
                        te = t["x"][name]["t_x"] if t["x"][name]["t_x"] is not None else t["t_cap"]
                        zz = p["zl"][k0:np.searchsorted(p["g"], te, "right")]
                        t["zl_cut"] = bool(len(zz) and np.isfinite(zz).any() and np.nanmin(zz) < 0.5 * j["S0"])
    # exit fills on the book (taker walk) for the non-target exits
    xq = Qb()
    xref = []
    for t in live:
        for name, rec in t["x"].items():
            if rec["kind"] in (0, 6):
                continue
            xref.append((rec, xq.add(np.array([rec["t_x"] + LAT], np.int64), -t["j"]["d"], 1, t["qty"])))
    xres = xq.run(A) if xref else []
    for rec, b in xref:
        r = xres[b]
        rec["px_x"] = float(r["avg"][0]) if len(r["avg"]) and np.isfinite(r["avg"][0]) else np.nan
        rec["flag"] = int(r["flag"][0]) if len(r["flag"]) else -1
    for t in live:
        d = t["j"]["d"]
        for name, rec in t["x"].items():
            if rec["kind"] == 0 or not np.isfinite(rec["px_x"]):
                rec["net"], rec["gross"], rec["net_stop"] = np.nan, np.nan, np.nan
                continue
            gross = d * (rec["px_x"] / t["px"] - 1) * 1e4
            rec["gross"] = gross
            fee_in = FEE_T if t["taker"] else FEE_M
            rec["net"] = gross - fee_in - (FEE_M if rec["kind"] == 6 else FEE_T)
            # the floor for a censored trade (Amendment 2): stopped at −1 N, taker out
            rec["net_stop"] = (-STOP_N * t["N"] / t["px"] * 1e4 - fee_in - FEE_T) if rec["kind"] == 7 else rec["net"]
    return trades


def process(D, jobs):
    """price → fill → trade → records (one dict per job × pricing)."""
    A, S = D.A, D.S
    price_entries(A, S, jobs)
    trades, recs = [], []
    for j in jobs:
        for tag in ("a", "b"):
            ef = entry_fill(A, S, j, tag)
            r = dict(sym=j["sym"], day=j["day"], ep=j["ep"], kind=j["kind"], d=j["d"], th0=j["th0"], th1=j["th1"], s0=j["s0"], s1=j["s1"], wage=j["wage"], entered=j["entered"], clean=j["clean"], tag=tag, t_g=j["t_g"], band=j["band"],
                     natr=j["natr"], L=j["L"], S0=j["S0"], base=j["bd"], x=j["x"], status=ef["status"], crossed=bool(ef.get("crossed", False)),
                     partial=bool(ef.get("partial", False)))
            if j["kind"] == "L" and ef["status"] == "unfilled":
                r["ran"] = ran_flag(D.lv, j)
            if j["kind"] == "I":
                zb = j["q"].get("zb", {}).get("zl", np.nan)
                r["wall_stands_b"] = bool(np.isfinite(zb) and zb >= POS)
            recs.append(r)
            if ef["status"] == "ok":
                trades.append(dict(j=j, tag=tag, px=ef["px"], qty=ef["qty"], taker=ef["taker"], t_fill=int(ef["t_fill"]), rec=r))
    run_trades(D, trades)
    for t in trades:
        r = t["rec"]
        r.update(px=t["px"], taker=t["taker"], t_fill=t["t_fill"], skip=t["skip"], zl_cut=t.get("zl_cut", False))
        for name in ("P", "W"):
            x = t.get("x", {}).get(name)
            if x:
                r.update({f"k{name}": x["kind"], f"tx{name}": x["t_x"], f"net{name}": x["net"], f"nets{name}": x["net_stop"], f"gross{name}": x["gross"], f"flag{name}": x.get("flag", 0)})
    for r in recs:
        r.pop("seen", None)
    return recs


def trig_day(sp, sym, day, E, lv):
    """Stage `trig` of one coin-day (no outcome): moments (first-any / first-covered per episode, kind, θ) with flags and the F5 forward move, the jobs, the funnel."""
    D = Day(sp, lv)
    fun = collections.Counter()
    moms = find_triggers(D, E, fun)
    base, ncand = sim.base_moments(D.A, D.S, lv)
    base_drop = dict(sim.base_moments.dropped)
    jobs = build_jobs(D, E, sym, day, moms, base)
    mom_rows = []
    for m in moms:
        e = m["e"]
        L = lv.at(np.array([m["t"]]))
        Lp = float((L["hi"] if e["d"] == 1 else L["lo"])[0])
        N = m["nat"] / 100.0 * Lp
        nr = (D.G["ba"] if e["d"] == 1 else D.G["bb"])[m["idx"]]
        P = float(D.A["px"][nr]) if nr >= 0 else np.nan
        mv, rl = lv.fwd(m["t"], e["d"], Lp, N, P) if np.isfinite(P) else (np.nan, False)
        mom_rows.append(dict(sym=sym, day=day, ep=e["id"], kind=m["kind"], th=m["th"], T=m["T"], w=m["w"], t=m["t"], cov=m["cov"], dirty=e["dirty"],
                             clean=bool(m["t"] < D.S["cut"]), fwd=mv, reach=rl, d=e["d"], t0=e["t0"], tend=e["tend"] if e["tend"] < INF else -1, why=e["why"]))
    cut = D.S["cut"]
    return dict(jobs=jobs, moments=mom_rows, funnel=dict(fun), nbase=len(base), nbase_cand=ncand, base_drop={str(k): int(v) for k, v in base_drop.items()}, cut=int(cut) if cut < INF else -1, d0=int(D.S["d0"]),
                cov_frac=float(D.G["cov"].mean()), n_ep=int((E["P"] >= WALL_MIN).sum()), n_ep_all=int(len(E["P"])))


def run_jobs(sp, lv, jobs):
    """Stage `run`: the jobs of `trig_day` → records (entries a / b, paths, exits)."""
    D = Day(sp, lv)
    return process(D, jobs)
