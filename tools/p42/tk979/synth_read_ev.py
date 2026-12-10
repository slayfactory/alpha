#!/usr/bin/env python3
"""TK-979 amendment 3, reader gate: synthetic event-pass records read by read_ev.py (the SAME code as the real read).

  synth_read_ev.py            prints PASS / FAIL lines; exit code 1 on any FAIL

(a) a planted episode (one coin, T2 on for 15 min, +X bps trades, noise elsewhere) read back with the M1 family p < 0,05 and the exact Σ; 50 coins with one planted episode each
    → the cell reads «кандидат»; a world without a plant → no «кандидат».
(b) 200 no-effect plants whose trigger is ON at burst-dense, volatile times (heteroskedastic outcomes, hot clusters by chance): KS of the M2 shift-null p against uniform > 0,05.
(c) a planted race edge read by M7: «above the pool»; no edge with a large n → «not above»; a small n → «проверка слепа»; M3 attribution sentences by rule.
(d) reviews 9 / 10: T3 uses only trades with exit < t0 − 4 ms whose race cell resolved < t0 − 4 ms (boundary cases, brute force, gate counters, not a no-op), the lost-share table from
    the kind −1 / −2 / −3 records (> 1 % flagged), the bound row = a plain loop on the records, E3 / E4 taker fee in (X1), «лид» labels with the adjusted p and the three without-the-best
    sums (X4), the pool sentence and the shift-p note in the md; plus the pieces: episodes (C1), one position per coin (M6), shift offsets ≥ 6 h, a count-neutral statistic.
(x3) review 10 X3: `synth_read_ev.py x3:<tau>:<n>:<strat 0|1>` = n hetero no-effect plants (zero true book edge, calibrated) through the WHOLE gate; prints the share with adjusted p < 0,05
    and the share reading «кандидат»; the default null (STRAT False) must read ≤ 5 % at tau 20 and 35 (the NATR-tercile-matched shift, STRAT True, is measured beside it: no gain). `b:<tau>:<strat>` = part (b) at that tau.
"""
import os
import sys
import tempfile
import time

import numpy as np
from scipy import stats

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import read_ev as RE  # noqa: E402

MIN = 60_000
fails = []


def check(name, cond, info=""):
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  {info}"), flush=True)
    if not cond:
        fails.append(name)


def make_by():
    rng = np.random.default_rng(5)
    BY = {}
    for k, (bi, bo) in {"e2": (2.0, 1.0), "e1": (2.5, 1.2), "e0": (3.0, 1.5)}.items():
        for s in (1, 2):
            arr = np.zeros((2001, 2))
            arr[:, 0] = bi + rng.normal(0, 0.3, 2001)
            arr[:, 1] = bo + rng.normal(0, 0.2, 2001)
            arr[0] = (bi, bo)
            BY[f"e{k[1]}_s{s}"] = arr
            BY[f"n_e{k[1]}_s{s}"] = np.array([500, 50, 400, 40])
    return BY


# ---------------------------------------------------------------- the world

def race_latent(rng, n, tu_mean):
    """3 × 3 race from independent exponential hitting scales: +a N at a·Tu, −b N at b·Td, horizon 2 (units of the scale)."""
    tu, td = rng.exponential(tu_mean, n), rng.exponential(1.0, n)
    out = np.zeros((n, 9), np.int8)
    for i, a in enumerate(RE.RA):
        for j, b in enumerate(RE.RA):
            u, d = a * tu, b * td
            out[:, 3 * i + j] = np.where((u < d) & (u < 2.0), 1, np.where((d < u) & (d < 2.0), 0, -1))
    return out


def kinds1(g):
    return np.where(g > 40, 1, np.where(g < -15, 2, 5))


def kinds2(rng, g):
    flow = rng.choice([3, 4, 5], size=len(g), p=[0.4, 0.4, 0.2])
    return np.where(g < -15, 2, flow)


class World:
    def __init__(self, seed, ncoin=30, k_cl=25, mean_size=6.0, plants=(), t2_mode="none", t2_noise=0.0, hetero=False, tau=0.0, base_mean=-2.0, base_sd=35.0,
                 tu_burst=1.0, tu_burst_on=None, tu_pool=1.0, tu_pool_on=None, pool_per_cs=40, p_pool_on=0.3, p_k1=0.0, p_short=0.0, p_noentry=0.0, plant_t1=0.0, linear=False, with_half=True, lost=None, const=None,
                 qlast_sd=30.0):
        rng = np.random.default_rng(seed)
        self.seed = seed
        self.syms = [f"C{i:03d}USDT" for i in range(ncoin)]
        self.plants, self.ncoin = plants, ncoin
        # ---- bursts (clusters in time)
        coin, d, t0, size, clid, cleff = [], [], [], [], [], []
        gcl = 0
        for c in range(ncoin):
            for dd in (1, -1):
                starts = np.sort(rng.uniform(RE.P0, RE.P1 - 3 * 3_600_000, rng.poisson(k_cl)))
                for st in starts:
                    sz = 1 + rng.poisson(mean_size - 1)
                    tt = st + np.cumsum(np.r_[0.0, rng.exponential(4 * MIN, sz - 1)])
                    coin += [c] * sz
                    d += [dd] * sz
                    t0 += list(tt)
                    size += [sz] * sz
                    clid += [gcl] * sz
                    cleff += [rng.normal()] * sz
                    gcl += 1
        coin, d, t0 = np.array(coin, np.int64), np.array(d, np.int64), np.round(np.array(t0)).astype(np.int64)
        size, cleff = np.array(size, np.float64), np.array(cleff)
        # planted windows: drop the noise bursts of that coin · side around it
        keep = np.ones(len(coin), bool)
        for (pc, pd, pst, pn, pX) in plants:
            keep &= ~((coin == pc) & (d == pd) & (t0 > pst - 25 * MIN) & (t0 < pst + 40 * MIN))
        coin, d, t0, size, cleff = coin[keep], d[keep], t0[keep], size[keep], cleff[keep]
        o = np.lexsort((t0, d, coin))
        coin, d, t0, size, cleff = coin[o], d[o], t0[o], size[o], cleff[o]
        t0 = t0 + (np.arange(len(t0)) % 7)                      # distinct ms
        n = len(coin)
        # density (bursts of the same coin · side in the previous 15 min) — the «burst-dense» feature
        cs = coin * 2 + (d > 0)
        dens = np.zeros(n)
        for u in np.unique(cs):
            ix = np.flatnonzero(cs == u)
            tt = t0[ix]
            dens[ix] = np.arange(len(ix)) - np.searchsorted(tt, tt - 15 * MIN, "left")
        t1 = rng.normal(0.3, 1.0, n)
        if t2_mode == "dense":
            t2 = np.where(dens >= 3, 6.0, rng.uniform(0.5, 3.0, n))
        elif t2_mode == "noise":
            t2 = np.where(rng.random(n) < t2_noise, 6.0, rng.uniform(0.5, 3.0, n))
        else:
            t2 = rng.uniform(0.5, 3.0, n)
        sc = base_sd * (0.6 + 0.2 * np.minimum(size, 10)) if hetero else np.full(n, base_sd)
        g1 = base_mean + tau * sc / base_sd * cleff + sc * rng.normal(size=n)
        if const is not None:
            g1 = np.full(n, const)
        planted = np.zeros(n, bool)
        # planted bursts appended
        pl = []
        for (pc, pd, pst, pn, pX) in plants:
            for k in range(pn):
                pl.append((pc, pd, int(pst + k * 70_000), pX))
        if pl:
            pcoin, pdd, ptt, pX = (np.array(x) for x in zip(*pl))
            coin, d, t0 = np.r_[coin, pcoin], np.r_[d, pdd], np.r_[t0, ptt.astype(np.int64)]
            t1 = np.r_[t1, np.full(len(pl), plant_t1)]
            t2 = np.r_[t2, np.full(len(pl), 7.0)]
            g1 = np.r_[g1, pX.astype(np.float64)]
            sc = np.r_[sc, np.full(len(pl), 1.0)]
            planted = np.r_[planted, np.ones(len(pl), bool)]
            n = len(coin)
        o = np.lexsort((t0, d, coin))
        coin, d, t0, t1, t2, g1, sc, planted = (x[o] for x in (coin, d, t0, t1, t2, g1, sc, planted))
        self.n_bursts = n
        self.coin, self.d, self.t0, self.t2, self.planted = coin, d, t0, t2, planted
        recs = []
        on = t2 >= 5
        seed = self.seed
        tu = np.where(on, tu_burst_on if tu_burst_on is not None else tu_burst, tu_burst)
        race = np.zeros((n, 9), np.int8)
        for tm in np.unique(tu):
            m = tu == tm
            race[m] = race_latent(rng, int(m.sum()), tm)
        g2 = 0.7 * g1 + 0.5 * sc * rng.normal(size=n)
        g2 = np.where(planted, g1 - 10.0, g2)
        # hetero worlds: NATR tracks the volatility scale of the burst (review 10 X3: the proxy of the volatility-matched shift); else independent noise
        natr = 100.0 * sc / base_sd * np.exp(rng.normal(0, 0.25, n)) if hetero else rng.uniform(100, 300, n)
        k1_flag = rng.random(n) < p_k1
        qlb = rng.normal(0, qlast_sd, n)                                  # the last print of the span, bps from the entry (event level)
        rt_ev = np.where(race >= 0, rng.integers(200, 600_000, (n, 9)), -1).astype(np.int32)
        decay = {4: 0.0, 50: 5.0, 250: 12.0}
        for lat in (4, 50, 250):
            for row in (1, 2):
                g = (g1 if row == 1 else g2) - decay[lat]
                kind = kinds1(g) if row == 1 else kinds2(rng, g)
                if linear:
                    kind = np.full(n, 4)                                         # every trade a stall exit: net = gross − fees, linear in g
                if row == 2:
                    kind = np.where(planted, 3, kind)
                if row == 1:
                    kind = np.where(planted, 1, kind)
                kk = np.where(k1_flag & (lat == 4), -1, kind)
                sh_f, ne_f = np.random.default_rng(seed * 7 + lat).random(n), np.random.default_rng(seed * 11 + lat).random(n)   # the same events lost in both rows
                kk = np.where(~planted & (sh_f < p_short), -2, np.where(~planted & (ne_f > 1 - p_noentry), -3, kk))
                recs.append(self._rec(rng, 1, 2, lat, row, coin, d, t0, natr, t1, t2, g, kk, race, lat, qlb, rt_ev, planted))
        if with_half:
            # half-trigger events: each noise burst 2 s earlier + filled 25 %
            idx = np.flatnonzero(~planted)
            filled = rng.random(len(idx)) < 0.25
            gh = g1[idx] + rng.normal(0, 10, len(idx))
            for row in (3, 4):
                kind = np.where(filled, (np.full(len(gh), 4) if linear else (kinds1(gh) if row == 3 else kinds2(rng, gh))), -4)
                r = self._rec(rng, 1, 1, 4, row, coin[idx], d[idx], t0[idx] - 2000, natr[idx], t1[idx], t2[idx], gh, kind, race[idx], 4, qlb[idx], rt_ev[idx])
                r["filled"] = filled.astype(np.float64)
                recs.append(r)
        # pool moments (no burst): taker 4 ms, outcomes without the plant
        pc_, pd_, pt_ = [], [], []
        for c in range(ncoin):
            for dd in (1, -1):
                k = pool_per_cs
                pc_ += [c] * k
                pd_ += [dd] * k
                pt_ += list(np.sort(rng.uniform(RE.P0, RE.P1 - 3_600_000, k)).astype(np.int64))
        pc_, pd_, pt_ = np.array(pc_, np.int64), np.array(pd_, np.int64), np.array(pt_, np.int64)
        npool = len(pc_)
        pt1 = rng.normal(0.3, 1.0, npool)
        pt2 = np.where(rng.random(npool) < p_pool_on, 6.0, rng.uniform(0.5, 3.0, npool))
        praw = base_mean + base_sd * rng.normal(size=npool) if const is None else np.full(npool, const)
        ptu = np.where(pt2 >= 5, tu_pool_on if tu_pool_on is not None else tu_pool, tu_pool)
        prace = np.zeros((npool, 9), np.int8)
        for tm in np.unique(ptu):
            m = ptu == tm
            prace[m] = race_latent(rng, int(m.sum()), tm)
        pg2 = 0.7 * praw + 0.5 * base_sd * rng.normal(size=npool)
        pn = rng.uniform(100, 300, npool)
        pqlb = rng.normal(0, qlast_sd, npool)
        prt = np.where(prace >= 0, rng.integers(200, 600_000, (npool, 9)), -1).astype(np.int32)
        prng_sh, prng_ne = rng.random(npool), rng.random(npool)
        for row in (1, 2):
            g = praw if row == 1 else pg2
            kind = kinds1(g) if row == 1 else kinds2(rng, g)
            if linear:
                kind = np.full(npool, 4)
            kind = np.where(prng_sh < p_short, -2, np.where(prng_ne > 1 - p_noentry, -3, kind))
            recs.append(self._rec(rng, 2, -1, 4, row, pc_, pd_, pt_, pn, pt1, pt2, g, kind, prace, 4, pqlb, prt))
        self.A = {k: np.concatenate([r[k] for r in recs]) for k in recs[0]}
        self.lost = lost or {}

    @staticmethod
    def _rec(rng, src, xi, lat, row, coin, d, t0, natr, t1, t2, g, kind, race, lat_ms, qlb=None, rt_ev=None, planted=None):
        """One record per event × row in the ev.py format of b5f56ce2c: entry price qe = 1000 (q-space), the last print q_last = 1000 · (1 + qlb / 1e4) at t_last, race_t (ms from the fill),
        kinds −1 no exit print, −2 short, −3 noentry, −4 unfilled (race −2, race_t −1; −3 has no entry)."""
        n = len(coin)
        kind = kind.astype(np.float64)
        ok = kind > 0
        lost = kind <= -2
        dur = np.where(kind == 5, 1_800_000.0, rng.uniform(5_000, 120_000, n))
        if planted is not None:
            dur = np.where(planted, 10_000.0, dur)
        t_e = np.where(kind == -3, np.nan, (t0 + lat_ms).astype(np.float64))
        race = np.where(lost[:, None], -2, race).astype(np.int8)
        rt = np.where(race >= 0, rt_ev if rt_ev is not None else 1000, -1).astype(np.int32)
        qlb = np.zeros(n) if qlb is None else qlb
        t_last = np.where(ok, t_e + dur + rng.uniform(0, 5_000, n), np.where(kind == -3, t0 + rng.uniform(1_000, 1_800, n), t_e + rng.uniform(1_000, 60_000, n)))
        r = dict(src=np.full(n, src, np.float64), xi=np.full(n, xi, np.float64), d=d.astype(np.float64), row=np.full(n, row, np.float64), lat=np.full(n, lat_ms, np.float64),
                 t0=t0.astype(np.float64), natr=natr, t1=t1, t2=t2, t_e=t_e, qe=np.where(np.isfinite(t_e), 1000.0, np.nan), slip=rng.uniform(0, 12, n),
                 filled=np.where(kind == -4, 0.0, 1.0),
                 take_fb=(rng.random(n) < 0.1).astype(np.float64), kind=kind, t_exit=np.where(ok, t_e + dur, np.nan), gross=np.where(ok, g, np.nan),
                 mpp_x=np.where(ok, np.maximum(g, 0) + np.abs(rng.normal(0, 12, n)), np.nan), mpp_c=np.where(ok, np.maximum(g, 0) + np.abs(rng.normal(0, 25, n)), np.nan),
                 adv_x=np.where(ok, -np.abs(rng.normal(0, 8, n)), np.nan), adv_c=np.where(ok, -np.abs(rng.normal(0, 8, n)), np.nan),
                 tmpp_x=rng.uniform(100, 5000, n), burst_x=rng.uniform(1.0, 4.0, n), t_last=t_last, q_last=1000.0 * (1 + qlb / 1e4),
                 race=race, race_t=rt, dprev=np.full((n, 2), 1e12), coin=coin.astype(np.int32))
        return r

    def fresh(self):
        return np.ones(len(self.A["src"]), bool)


def analyze_world(w, B=400, seed=7, ctx=False):
    return RE.analyze(w.A, w.syms, make_by(), w.fresh(), B=B, seed=seed, ctx=ctx, lost=w.lost)


# ---------------------------------------------------------------- (a) planted episode(s)

def part_a():
    X = 120.0
    start = RE.P0 + 40 * 86_400_000
    w = World(11, ncoin=30, plants=((0, 1, start, 12, X),))
    R = analyze_world(w, B=1000)
    c1 = R["cells"][(("F", 4), 0, 2)]
    c2 = R["cells"][(("F", 4), 1, 2)]
    want1 = 12 * (X - RE.TAKER - RE.MAKER) * RE.POS / 1e4
    want2 = 12 * ((X - 10) - 2 * RE.TAKER) * RE.POS / 1e4
    check("a1 planted episode: E1 × T2 in-episode Σ = the planted Σ", abs(c1["p"]["usd"] - want1) < 1e-6 and c1["p"]["n"] == 12, f"{c1['p'].get('usd')} vs {want1}")
    check("a1 planted episode: E2 × T2 in-episode Σ = the planted Σ", abs(c2["p"]["usd"] - want2) < 1e-6 and c2["p"]["n"] == 12, f"{c2['p'].get('usd')} vs {want2}")
    check("a1 planted episode: ONE episode, one coin", c1["n_ep"] == 1 and c1["n_coin"] == 1, f"{c1['n_ep']} {c1['n_coin']}")
    f = R["fam"]
    check(f"a1 family p < 0,05 (M1 min-p over the 12 cells; family p {f['p']:.4f}, best cell {f['best'][1:]}, own p {f['p_min']:.4f})", f["p"] < 0.05 and f["best"][2] == 2 and f["best"][1] in (0, 1))
    check("a1 the K8 label: one episode on one coin reads «не измерено»", c1["verdict"].startswith("не измерено"), c1["verdict"])
    check("a1 the book Σ = print Σ minus the biases (taker entry b_in 2,0 + take is a maker exit: no b_out)",
          abs(c1["b"]["usd"] - (want1 - 12 * 2.0 * RE.POS / 1e4)) < 1e-6, f"{c1['b'].get('usd')}")
    # many planted episodes → «кандидат»
    rng = np.random.default_rng(3)
    plants = tuple((c, 1 if c % 2 == 0 else -1, int(RE.P0 + rng.uniform(5, 150) * 86_400_000), 12, X) for c in range(40))
    w = World(12, ncoin=45, plants=plants)
    R = analyze_world(w, B=1000)
    c1, c2 = R["cells"][(("F", 4), 0, 2)], R["cells"][(("F", 4), 1, 2)]
    check(f"a3 40 planted episodes on 40 coins: E1 × T2 reads «кандидат» (reading: {c1['verdict']}; episodes {c1['n_ep']}, adjusted p {c1['null']['padj']:.4f})",
          c1["verdict"] == "кандидат" and c1["n_ep"] == 40 and c1["n_coin"] == 40, c1["verdict"])
    check(f"a3 E2 × T2 reads «кандидат» (reading: {c2['verdict']})", c2["verdict"] == "кандидат", c2["verdict"])
    c13 = R["cells"][(("F", 4), 0, 1)]
    check(f"a3 T1 (no plant in it) does not read a candidate or a lead (reading: {c13['verdict']})", not c13["verdict"].startswith(("кандидат", "лид")), c13["verdict"])
    ce = R["cells"][(("H", 4), 0, 2)]
    check(f"a3 E3 / E4 are never above «лид» (reading E3 × T2: {ce['verdict']})", not ce["verdict"].startswith("кандидат"), ce["verdict"])
    check(f"a3 the idea line names the candidates: {R['idea']['label'][:80]}", R["idea"]["label"].startswith("кандидат"), R["idea"]["label"])
    # latency decides «гонка»: the plant dies at 50 ms
    plants2 = tuple((c, 1 if c % 2 == 0 else -1, int(RE.P0 + rng.uniform(5, 150) * 86_400_000), 12, X) for c in range(40))
    w = World(13, ncoin=45, plants=plants2)
    A = w.A
    sel = (A["src"] == 1) & (A["xi"] == 2) & (A["lat"] != 4) & np.isin(A["row"], (1, 2))
    pl = np.zeros(len(A["src"]), bool)
    # kill the planted edge at 50 / 250 ms: rewrite gross of the planted bursts there
    for (pc, pd, pst, pn, pX) in plants2:
        pl |= (A["coin"] == pc) & (A["d"] == pd) & (A["t0"] >= pst) & (A["t0"] < pst + pn * 70_000 + 1000)
    m = sel & pl
    A["gross"][m] = -5.0
    R = analyze_world(w, B=1000)
    c1 = R["cells"][(("F", 4), 0, 2)]
    check(f"a4 edge only at 4 ms reads «кандидат (гонка)» (reading: {c1['verdict']})", c1["verdict"] == "кандидат (гонка)", c1["verdict"])
    # no plant
    w = World(14, ncoin=45)
    R = analyze_world(w, B=1000)
    bad = [k for k, c in R["cells"].items() if c.get("verdict", "").startswith("кандидат")]
    check(f"a0 a world without a plant: no «кандидат» (family p {R['fam']['p']:.3f}; idea: {R['idea']['label'][:70]})", not bad, str(bad))


# ---------------------------------------------------------------- (b) no-effect plants, trigger at burst-dense volatile times

def part_b(n_plants=200, tau=8.0, strat=None):
    ps, ps_b = [], []
    t_ = time.time()
    for k in range(n_plants):
        w = World(1000 + k, ncoin=10, k_cl=20, mean_size=7.0, t2_mode="dense", hetero=True, tau=tau, with_half=False, pool_per_cs=2)
        r = RE.shift_p_single(w.A, w.syms, w.fresh(), 0, 2, B=1000, seed=k, strat=strat)
        ps.append(r["p"])
    ps = np.array(ps)
    ks = stats.kstest(ps, "uniform")
    print(f"     b: tau {tau:g}, strat {RE.STRAT if strat is None else strat}: {n_plants} plants, share p < 0,05 = {np.mean(ps < 0.05):.3f}, share p < 0,25 = {np.mean(ps < 0.25):.3f}, mean p {ps.mean():.3f}, {time.time() - t_:.0f} s", flush=True)
    check(f"b M2 no-effect plants (tau {tau:g}, strat {RE.STRAT if strat is None else strat}) with the trigger at burst-dense, volatile times: KS of the shift p vs uniform p = {ks.pvalue:.3f} (n {n_plants}) > 0,05", ks.pvalue > 0.05)
    # the same with homoskedastic outcomes (control)
    ps0 = []
    for k in range(n_plants):
        w = World(5000 + k, ncoin=10, k_cl=20, mean_size=7.0, t2_mode="dense", hetero=False, tau=0.0, with_half=False, pool_per_cs=2)
        ps0.append(RE.shift_p_single(w.A, w.syms, w.fresh(), 0, 2, B=1000, seed=k, strat=strat)["p"])
    ks0 = stats.kstest(np.array(ps0), "uniform")
    check(f"b0 control (homoskedastic, no hot clusters): KS p = {ks0.pvalue:.3f} > 0,05; share p < 0,05 = {np.mean(np.array(ps0) < 0.05):.3f}", ks0.pvalue > 0.05)


# ---------------------------------------------------------------- (x3) critic review 10 X3: hetero plants at tau 20 / 35 through the WHOLE gate

HETERO = dict(ncoin=10, k_cl=20, mean_size=7.0, t2_mode="dense", hetero=True, with_half=True, pool_per_cs=4)


def zero_edge_base(tau, n_w=6):
    """base_mean (bps) for which the mean BOOK net per E1 × T2 trade (all T2-on trades, no one-position) is ≈ 0 in the hetero world of this tau: the true edge of the plants is zero
    on the book model, so a «кандидат» can only come from the noise the gate has to stop. Bisection on a pilot of n_w worlds."""
    by_ = make_by()
    lo, hi = -10.0, 45.0

    def mean_net(b):
        v = []
        for k in range(n_w):
            w = World(900 + k, tau=tau, base_mean=b, **HETERO)
            G = RE.Grp(w.A, 1, 2, 4, (1, 2), w.fresh(), by_, True)
            G.sel = G.fresh & (G.t0 >= RE.P0) & (G.t0 < RE.P1)
            m = G.sel & G.labels()[2] & G.R[0]["tr"]
            v.append(G.R[0]["netb"][m])
        return float(np.concatenate(v).mean())
    for _ in range(9):
        mid = (lo + hi) / 2
        if mean_net(mid) > 0:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2, mean_net((lo + hi) / 2)


def part_x3(tau, n_plants=200, strat=False, base=None, seed0=0, linear=False):
    """Hetero no-effect plants (zero true book edge, the cluster effect scaled by the burst's volatility, NATR tracking it): per plant the whole `analyze` (12 cells, M1 family, bootstraps,
    verdicts). Prints the share with adjusted p < 0,05 and the share reading «кандидат»; passes when both ≤ 5 %."""
    RE.STRAT = strat
    t_ = time.time()
    HETERO["linear"] = linear
    b0, m0 = ((10.0, 0.0) if linear else zero_edge_base(tau)) if base is None else (base, float("nan"))      # linear: net book = g − 10 bps exactly
    pa1, pa2, pany, pown, cand, nk8, ks = [], [], [], [], [], [], []
    for k in range(n_plants):
        w = World(20_000 + 1000 * int(tau) + seed0 + k, tau=tau, base_mean=b0, **HETERO)
        R = RE.analyze(w.A, w.syms, make_by(), w.fresh(), B=1000, seed=k, ctx=False, fast=True)
        c1, c2 = R["cells"][(("F", 4), 0, 2)], R["cells"][(("F", 4), 1, 2)]
        pa1.append(c1["null"]["padj"])
        pa2.append(c2["null"]["padj"])
        pown.append(c1["null"]["p"])
        pany.append(min(R["cells"][nm]["null"]["padj"] for nm in R["cells"] if nm[0][1] == 4 and "null" in R["cells"][nm] and R["cells"][nm]["null"]["padj"] == R["cells"][nm]["null"]["padj"]))
        cand.append(any(c.get("verdict", "").startswith("кандидат") for c in R["cells"].values()))
        nk8.append(c1["n_ep"] >= RE.MIN_EP and c1["n_coin"] >= RE.MIN_COINS)
    pa1, pa2, pany, pown, cand = (np.array(x) for x in (pa1, pa2, pany, pown, cand))
    ksp = stats.kstest(pown, "uniform").pvalue
    s1, s2, s3, s4 = float(np.mean(pa1 < 0.05)), float(np.mean(pa2 < 0.05)), float(np.mean(pany < 0.05)), float(np.mean(cand))
    print(f"     x3 tau {tau:g}, strat {strat}, {'linear (stall exits: net = gross − fees)' if linear else 'threshold exits (take / stop / cap)'}: zero-edge base_mean {b0:.1f} bps (pilot mean book net {m0:+.2f} bps/trade); {n_plants} plants (K8 met in {np.mean(nk8):.2f}); "
          f"share adjusted p < 0,05: E1 × T2 {s1:.3f}, E2 × T2 {s2:.3f}, any of the 12 cells {s3:.3f}; share «кандидат» through the whole gate {s4:.3f}; own (unadjusted) E1 × T2 p < 0,05 in {np.mean(pown < 0.05):.3f}, KS vs uniform p = {ksp:.3f}; {time.time() - t_:.0f} s", flush=True)
    check(f"x3 tau {tau:g} (strat {strat}, {'linear' if linear else 'threshold'}): hetero no-effect plants — adjusted p < 0,05 in {100 * s1:.1f} % (E1 × T2) / {100 * s3:.1f} % (any cell) and «кандидат» in {100 * s4:.1f} % of {n_plants} (E1 × T2 and «кандидат» ≤ 5 %)",
          s1 <= 0.05 and s4 <= 0.05)
    return dict(tau=tau, strat=strat, base=b0, share_adj_e1=s1, share_adj_e2=s2, share_adj_any=s3, share_cand=s4, ks=ksp)


# ---------------------------------------------------------------- (c) race edge M7 / M3

def part_c():
    big = dict(ncoin=40, k_cl=30, mean_size=6.0, pool_per_cs=120, with_half=False)
    w = World(21, tu_burst=0.7, tu_pool=1.0, **big)
    R = analyze_world(w, B=200)
    r = R["race"][("F", 0)]["vs_pool"]
    check(f"c1 planted race edge (burst Tu 0,7 vs pool 1,0 ≈ +9 of 100): M7 «above the pool» ({RE.race_txt(r)[:110]})", r["cls"] == "above" and r["lo"] > 0, str(r))
    w = World(22, tu_burst=1.0, tu_pool=1.0, **big)
    R = analyze_world(w, B=200)
    r = R["race"][("F", 0)]["vs_pool"]
    check(f"c2 no race edge, large n: M7 «not above the pool» with half-width ≤ 5 ({RE.race_txt(r)[:110]})", r["cls"] == "not above" and r["hw"] <= RE.HALF_W, str(r))
    w = World(23, ncoin=6, k_cl=3, mean_size=3.0, pool_per_cs=4, with_half=False, base_mean=-60.0)
    R = analyze_world(w, B=200)
    r = R["race"][("F", 0)]["vs_pool"]
    lab = R["idea"]["label"]
    check(f"c3 small n, every cell ≤ 0: M7 «проверка слепа» (half-width {r['hw']:.1f}) → the idea cannot be written «не работает» (idea: {lab[:75]})",
          r["cls"] == "проверка слепа" and lab.startswith("не ясно · проверка слепа"), f"{r} {lab}")
    # M3: edge carried by T (a crowd) in both bursts and pool → «T, not the wall»
    w = World(124, tu_burst=1.0, tu_burst_on=0.7, tu_pool=1.0, tu_pool_on=0.7, t2_mode="noise", t2_noise=0.3, **big)
    R = analyze_world(w, B=200)
    s = RE.attribution(R["race"][("F", 2)])
    check(f"c4 M3: a T-driven edge (bursts and pool alike) → «T (a run / a crowd)», not the wall ({s[:95]})", "«T (a run / a crowd)», not the wall" in s, s)
    # the burst adds on top of T → say so; and no T edge at the pool → "not T alone"
    w = World(25, tu_burst=1.0, tu_burst_on=0.7, tu_pool=1.0, tu_pool_on=1.0, t2_mode="noise", t2_noise=0.3, **big)
    R = analyze_world(w, B=200)
    s = RE.attribution(R["race"][("F", 2)])
    check(f"c5 M3: the edge only at T-on bursts, none at T-on pool moments → «not T alone» ({s[:95]})", s.startswith("M3: no race edge at T-on pool moments"), s)
    # K9: cells ≤ 0 with the race edge above the pool → «выходы плохие»
    w = World(26, tu_burst=0.6, tu_pool=1.0, base_mean=-30.0, **big)
    R = analyze_world(w, B=200)
    lab = R["idea"]["label"]
    check(f'c6 K9: every cell ≤ 0 on both fill models while the race table is above the pool → «выходы плохие, не "идеи нет"» ({lab[:70]})', lab.startswith("не ясно") and "выходы плохие" in lab and R["idea"]["v3"].startswith("не решено"), lab)
    w = World(27, tu_burst=1.0, tu_pool=1.0, base_mean=-30.0, **big)
    R = analyze_world(w, B=200)
    lab = R["idea"]["label"]
    check(f"c7 every cell ≤ 0 and the race not above the pool → «не работает» + the K7 line ({lab[:70]})", lab.startswith("не работает") and "coin-relative X" in lab and "absolute X* = 12 500" in lab, lab)


# ---------------------------------------------------------------- (d) pieces and review 9

def part_d():
    # --- T3 gate (reviews 9 / 10): exit < t0 − 4 ms, ≥ t0 − 60 min, last 3 of the same coin · side, ≥ 2 PAID (race cell resolved < t0 − 4 ms)
    cs0 = 7
    tx = np.array([100_000, 200_000, 300_000, 400_000], np.int64) + 10 ** 9
    rc = np.array([1, 1, 0, 0], np.int64)
    key = cs0 * RE.T3_KEY + tx
    H = dict(key=key, tx=tx, rc=rc, res=tx - 1000)                       # every cell resolved 1 s before its exit
    other = dict(key=np.r_[key, 8 * RE.T3_KEY + tx[0]], tx=np.r_[tx, tx[0]], rc=np.r_[rc, 1], res=np.r_[tx - 1000, tx[0] - 1000])
    g = {}
    q = lambda t0, H_=H, c=cs0: int(RE.t3_query(H_, np.array([c]), np.array([t0], np.int64), g)[0])  # noqa: E731
    check("d1 T3: a trade that exits exactly at t0 − 4 ms is NOT finished (strict <)", q(tx[3] + 4) == int(rc[[0, 1, 2]].sum()), f"{q(tx[3] + 4)}")
    check("d1 T3: a trade that exits at t0 − 5 ms is finished", q(tx[3] + 5) == int(rc[[1, 2, 3]].sum()), f"{q(tx[3] + 5)}")
    check("d1 T3: a trade that exits after t0 is never used", q(tx[2] - 1) == -1, f"{q(tx[2] - 1)}")
    check("d1 T3: fewer than 3 finished trades → −1 (off)", q(tx[1] + 100) == -1)
    check("d1 T3: a trade older than 60 min is not used (window start after trade 1 leaves 2 trades → off)", q(tx[1] + RE.T3_WIN + 1) == -1, f"{q(tx[1] + RE.T3_WIN + 1)}")
    check("d1 T3: another coin · side's trades are not used", q(tx[3] + 5, other, 8) == -1)
    # review 10 X2: «paid» needs the race cell resolved < t0 − 4 ms
    Hl = dict(H)
    Hl["res"] = np.array([tx[0] - 1000, tx[3] + 100, tx[2] - 1000, tx[3] - 1000], np.int64)       # trade 1 (paid) resolves 100 ms AFTER trade 3's exit
    g3 = {}
    ql = lambda t0: int(RE.t3_query(Hl, np.array([cs0]), np.array([t0], np.int64), g3)[0])  # noqa: E731
    la, lb = ql(tx[3] + 5), q(tx[3] + 5)
    check("d1b T3 X2: a paid trade whose race cell resolves after t0 − 4 ms is NOT paid (count 0 where the exit-only rule gives 1)", la == 0 and lb == 1, f"{la} {lb}")
    r1 = int(Hl["res"][1])
    ba, bb = ql(r1 + 4), ql(r1 + 5)
    check("d1b T3 X2 boundary: resolved at t0 − 4 ms is not known (not paid); resolved at t0 − 5 ms is paid", ba == 0 and bb == 1, f"{ba} {bb}")
    check("d1b T3 X2: the late-resolved trades are counted in the gate line, no violation", g3["late"] == 2 and g3["violations"] == 0, str(g3))
    rng = np.random.default_rng(2)
    ncs, nt = 20, 20000
    cs_h = rng.integers(0, ncs, nt)
    tx_h = np.sort(rng.integers(10 ** 12, 10 ** 12 + 10 * 3_600_000, nt))
    order = np.argsort(cs_h * RE.T3_KEY + tx_h, kind="stable")
    rc_h = rng.integers(0, 2, nt)
    res_h = np.where(rng.random(nt) < 0.15, -1, tx_h + rng.integers(-60_000, 600_000, nt))               # cells resolve before or well after the exit; some never
    Hr = dict(key=(cs_h * RE.T3_KEY + tx_h)[order], tx=tx_h[order], rc=rc_h[order], res=res_h[order])
    qcs = rng.integers(0, ncs, 3000)
    qt = rng.integers(10 ** 12, 10 ** 12 + 10 * 3_600_000, 3000)
    g2 = {}
    got = RE.t3_query(Hr, qcs, qt, g2)
    nchk, nbad = RE.t3_brute(Hr, qcs, qt, n=3000)
    check(f"d1 T3: vectorised = brute force on {nchk} random queries; {g2['with_history']} with history, {g2['used']} trades used, {g2['violations']} with exit ≥ t0 − 4 ms or a paid cell resolved late; "
          f"{g2['late']} late-resolved read as not paid", nbad == 0 and g2["violations"] == 0 and g2["with_history"] > 100 and g2["late"] > 100, f"bad {nbad} viol {g2}")
    # the late-resolved rule changes the answer (it is not a no-op): the same history with res = exit gives a different T3 on part of the queries
    Hn = dict(Hr)
    Hn["res"] = np.where(Hr["rc"] == 1, Hr["tx"], -1)
    got_n = RE.t3_query(Hn, qcs, qt)
    check(f"d1b T3 X2 is not a no-op: {int((got != got_n).sum())} of {len(got)} queries change when the cell resolution time is ignored", int((got != got_n).sum()) > 50)
    # --- episodes (C1)
    class GG:
        pass
    G = GG()
    G.n = 6
    G.cs = np.zeros(6, np.int64)
    G.t0 = np.array([0, 5, 12, 40, 44, 50], np.int64) * MIN
    lab = np.array([1, 1, 1, 1, 0, 1], bool)
    ep, ne = RE.eps_of(G, np.arange(6), lab)
    check("d2 episodes (C1): chain with gaps ≤ 15 min, a T-off burst and a 28-min gap break it", list(ep) == [0, 0, 0, 1, -1, 2] and ne == 3, f"{list(ep)} {ne}")
    G.cs = np.array([0, 0, 0, 0, 1, 1], np.int64)
    ep, ne = RE.eps_of(G, np.arange(6), np.ones(6, bool))
    check("d2 episodes: a new coin · side opens a new episode", list(ep) == [0, 0, 0, 1, 2, 2], f"{list(ep)}")
    # --- one position per coin (M6) vs a plain loop
    rng = np.random.default_rng(4)
    n = 600
    coin = rng.integers(0, 12, n)
    te = rng.integers(0, 3_000_000, n).astype(np.float64)
    tx_ = te + rng.integers(1000, 300_000, n)
    ix = np.arange(n)
    taken, skipped = RE.one_position(coin, te, tx_, ix)
    want_t, want_s = [], []
    for c in range(12):
        last = -1.0
        for i in sorted(np.flatnonzero(coin == c), key=lambda i: (te[i], i)):
            if te[i] >= last:
                want_t.append(i)
                last = tx_[i]
            else:
                want_s.append(i)
    check(f"d3 one position per coin = a plain loop ({len(taken)} taken, {len(skipped)} skipped)", sorted(taken) == sorted(want_t) and sorted(skipped) == sorted(want_s))
    # --- shift offsets move every label ≥ 6 h; the statistic is count-neutral
    w = World(31, ncoin=6, k_cl=20, with_half=False, pool_per_cs=2)
    Gf = RE.Grp(w.A, 1, 2, 4, (1, 2), w.fresh(), None, True)
    Gf.sel = np.ones(Gf.n, bool)
    nl = RE.Null(Gf, Gf.sel)
    OFF = nl.offsets(np.random.default_rng(1).random((300, 6 * 6)))
    bad = checked = 0
    fb_ok = []
    for c in range(len(nl.st)):
        if nl.ln[c] < 2:
            continue
        tc = Gf.t0[nl.ix][nl.st[c]:nl.st[c] + nl.ln[c]]
        mg = RE.min_gaps(tc.astype(np.float64))
        if (mg[1:] >= RE.SHIFT_MIN).any():
            for o in np.unique(OFF[:, c]):
                checked += 1
                bad += int(np.min(np.abs(np.roll(tc, -int(o)) - tc)) < RE.SHIFT_MIN)
        else:
            fb_ok.append(int(OFF[0, c]) == int(np.argmax(mg[1:])) + 1)
    check(f"d4 coin · sides with no offset moving every label ≥ 6 h use the largest-move fallback ({len(fb_ok)} such)", all(fb_ok))
    check(f"d4 shift offsets: every chosen offset moves every label ≥ 6 h of clock ({checked} offsets checked)", bad == 0 and checked > 20, f"bad {bad}")
    wc = World(32, ncoin=8, k_cl=15, with_half=False, pool_per_cs=2, t2_mode="noise", t2_noise=0.3, const=10.0)
    r = RE.shift_p_single(wc.A, wc.syms, wc.fresh(), 0, 2, B=300, seed=1)
    ws = World(34, ncoin=4, k_cl=1, mean_size=8.0, with_half=False, pool_per_cs=2)
    Gs = RE.Grp(ws.A, 1, 2, 4, (1, 2), ws.fresh(), None, True)
    Gs.sel = np.ones(Gs.n, bool)
    nls = RE.Null(Gs, Gs.sel)
    offs = nls.offsets(np.random.default_rng(2).random((50, 6 * 4)))
    fbs = []
    for c in range(len(nls.st)):
        if nls.ln[c] >= 2:
            mg = RE.min_gaps(Gs.t0[nls.ix][nls.st[c]:nls.st[c] + nls.ln[c]].astype(np.float64))
            if (mg[1:] < RE.SHIFT_MIN).all():
                fbs.append((offs[:, c] == int(np.argmax(mg[1:])) + 1).all())
    check(f"d4b a sequence shorter than 12 clock hours cannot be shifted ≥ 6 h → the largest-move offset ({sum(fbs)} of {len(fbs)} coin · sides; null reports {nls.n_fallback} fallbacks)",
          len(fbs) > 0 and all(fbs) and nls.n_fallback == len(fbs))
    check(f"d5 the statistic is count-neutral: constant outcomes → S ≡ 0 in the real data and in every draw (max |S| {np.abs(r['draws']).max():.1e}, real {r['S']:.1e})",
          np.abs(r["draws"]).max() < 1e-9 and abs(r["S"]) < 1e-9)
    # --- lost table (records), bound rows, pool sentence, md
    w = World(33, ncoin=12, k_cl=15, p_k1=0.03, p_short=0.02, p_noentry=0.01, lost={"2:outzone": 400})
    R = analyze_world(w, B=200, ctx=True)
    rows, pre = R["lost_rows"], R["lost_pre"]
    r4 = [x for x in rows if x["key"] == ("F", 4) and x["row"] == "E1"][0]
    r50 = [x for x in rows if x["key"] == ("F", 50) and x["row"] == "E1"][0]
    A = w.A
    m4 = (A["src"] == 1) & (A["xi"] == 2) & (A["lat"] == 4) & (A["row"] == 1)
    want4 = float(((A["kind"][m4] <= -1) & (A["kind"][m4] >= -3)).mean())
    check(f"d6 lost share from the records: E1 4 ms (kind −1 / −2 / −3) = {100 * r4['share']:.2f} % = the records' count {100 * want4:.2f} %, flagged > 1 %; 50 ms (−2 / −3) = {100 * r50['share']:.2f} % flagged",
          abs(r4["share"] - want4) < 1e-12 and r4["flag"] and r50["flag"] and r4["cnt"][-1] > 0 and r4["cnt"][-2] > 0 and r4["cnt"][-3] > 0 and pre.get("2:outzone") == 400, str((r4, r50)))
    h = [x for x in rows if x["key"] == ("H", 4) and x["row"] == "E3"][0]
    check(f"d6 E3 / E4 unfilled (kind −4) is shown apart, not in the lost share ({h['cnt'][-4]} unfilled, share {100 * h['share']:.2f} %)", h["cnt"][-4] > 0 and abs(h["share"] - h["cnt"][-2] / h["n_all"]) < 1e-12)
    w0 = World(35, ncoin=10, k_cl=10)
    R0 = analyze_world(w0, B=100)
    check("d6 no lost kind, no kind −1 → no flagged row, no bound table", not any(x["flag"] for x in R0["lost_rows"]) and not R0["bound"])
    # exact bound row vs a plain loop (one position per coin, entry at / after the previous exit)
    by = make_by()["e2_s1"][0]

    def brute(A, row, bound):
        m = (A["src"] == 1) & (A["xi"] == 2) & (A["lat"] == 4) & (A["row"] == row) & (A["t0"] >= RE.P0) & (A["t0"] < RE.P1)
        ix = np.flatnonzero(m)
        kd, gr, tx_ = A["kind"][ix].copy(), A["gross"][ix].copy(), A["t_exit"][ix].copy()
        n_cl = 0
        if bound:
            cl = np.isin(kd, (-1, -2)) & np.isfinite(A["qe"][ix]) & np.isfinite(A["q_last"][ix])
            gr = np.where(cl, (A["q_last"][ix] - A["qe"][ix]) / np.abs(A["qe"][ix]) * 1e4, gr)
            tx_ = np.where(cl, A["t_last"][ix], tx_)
            kd = np.where(cl, 6, kd)
        tr = kd > 0
        net = np.where(tr, gr - RE.TAKER - np.where(kd == 1, RE.MAKER, RE.TAKER), np.nan)
        netb = net - by[0] - np.where(kd >= 2, by[1], 0.0)
        o = [i for i in sorted(np.flatnonzero(tr), key=lambda i: (A["coin"][ix][i], A["t_e"][ix][i], A["d"][ix][i], A["t0"][ix][i], i))]
        last_c, last_x, up, ub, nt, ncl = -1, -1.0, 0.0, 0.0, 0, 0
        for i in o:
            c = A["coin"][ix][i]
            if c != last_c:
                last_c, last_x = c, -1.0
            if A["t_e"][ix][i] >= last_x:
                up += net[i] * RE.POS / 1e4
                ub += netb[i] * RE.POS / 1e4
                nt += 1
                ncl += int(kd[i] == 6)
                last_x = tx_[i]
        return up, ub, nt, ncl
    fresh_ok = True
    for row in (1, 2):
        up0, ub0, nt0, _ = brute(A, row, False)
        upb, ubb, ntb, nclb = brute(A, row, True)
        C0, Cb = R["cells"][(("F", 4), row - 1, 0)], R["bound"][(("F", 4), row - 1, 0)]
        ok = (abs(C0["p"]["usd"] - up0) < 1e-6 and C0["p"]["n"] == nt0 and abs(C0["b"]["usd"] - ub0) < 1e-6 and abs(Cb["p"]["usd"] - upb) < 1e-6 and Cb["p"]["n"] == ntb
              and abs(Cb["b"]["usd"] - ubb) < 1e-6 and Cb["n_closed_taken"] == nclb)
        fresh_ok &= ok
        check(f"d6b bound row E{row} × T0 4 ms = a plain loop on the records (original Σ {C0['p']['usd']:.1f} / n {nt0}; bound Σ {Cb['p']['usd']:.1f} / n {ntb}, {nclb} closed at q_last)", ok,
              f"{C0['p'].get('usd')} {up0} {Cb['p'].get('usd')} {upb} {Cb['p'].get('n')} {ntb} {Cb['n_closed_taken']} {nclb}")
    Gb = R["GF"][4].bound_row(0)
    kdb = Gb["kind"]
    cl = kdb == RE.K_CLOSED
    q_ok = np.allclose(Gb["gross"][cl], (Gb["q_last"][cl] - Gb["qe"][cl]) / 1000.0 * 1e4)
    nb = int((R["GF"][4].R[0]["kind"] == RE.K_NOENTRY).sum())
    check(f"d6b bound row: {int(cl.sum())} kind −1 / −2 trades closed at q_last with a taker exit; {nb} noentry (−3) records counted only, never closed",
          cl.sum() > 0 and q_ok and (kdb[R["GF"][4].R[0]["kind"] == RE.K_NOENTRY] == RE.K_NOENTRY).all() and np.isnan(Gb["net"][kdb == RE.K_NOENTRY]).all())
    # X1: E3 / E4 pay the TAKER fee in; E3 / E4 carry no entry bias, E1 / E2 do
    Gh = R["GH"]
    rr = Gh.R[0]
    trh = rr["tr"]
    want_h = rr["gross"][trh] - RE.TAKER - np.where(rr["kind"][trh] == 1, RE.MAKER, RE.TAKER)
    wantb = want_h - np.where(rr["kind"][trh] >= 2, Gh.by["b_out"], 0.0)
    check(f"d11 X1: E3 net = gross − TAKER 3,5 in − exit fee ({int(trh.sum())} trades); book = net − the exit bias only (no entry bias)", trh.sum() > 50 and np.allclose(rr["net"][trh], want_h) and np.allclose(rr["netb"][trh], wantb))
    # X4: a «лид» prints its adjusted p and the three without-the-best sums
    rng = np.random.default_rng(8)
    plants = tuple((c, 1 if c % 2 == 0 else -1, int(RE.P0 + rng.uniform(5, 150) * 86_400_000), 12, 120.0) for c in range(40))
    wl = World(41, ncoin=45, plants=plants, plant_t1=2.5, base_mean=8.0)
    Rl = analyze_world(wl, B=300)
    leads = [(k, c["verdict"]) for k, c in Rl["cells"].items() if c.get("verdict", "").startswith("лид")]
    okl = bool(leads) and all("adj. shift p" in v and "without the best episode / coin / day: print" in v and ", book " in v for _, v in leads)
    check(f"d12 X4: every «лид» label prints its adjusted p and the three without-the-best sums, print and book ({len(leads)} leads; e.g. {leads[0][1][:150] if leads else 'none'})", okl)
    check("d12 X4: the idea line lists the leads with the same numbers", "лид:" in Rl["idea"]["label"] and "without the best episode / coin / day" in Rl["idea"]["label"] or Rl["idea"]["label"].startswith("кандидат"),
          Rl["idea"]["label"][:200])
    with tempfile.TemporaryDirectory() as td:
        dst = os.path.join(td, "x.md")
        RE.render(R, dst, "synthetic")
        txt = open(dst).read()
        files = sorted(os.listdir(td))
    check("d7 the md carries «pool rows E1 / E2: the stop is behind the decision print, not behind a wall» beside the pool base",
          txt.count("pool rows E1 / E2: the stop is behind the decision print, not behind a wall") >= 2)
    check("d8 the md carries the lost-event section with the bound rows, the T3 gate line, the K7 line, «из 100 сигналов», the 16 cells, the latency and the race sections",
          all(s in txt for s in ("## 0b. Lost events", "T3 gate (reviews 9 / 10)", "K7:", "из 100 сигналов", "E4 × T3", "## 4. Latency table", "## 5. Race table", "Bound rows (kind −1 / −2")) and "0 with exit ≥ t0 − 4 ms" in txt)
    check("d8b the md says beside the shift p that the day-bootstrap bound carries the variance", txt.count("the day-bootstrap bound carries the variance") >= 3)
    check(f"d9 csv beside the md: {files}", {"x-cells.csv", "x-coin.csv", "x-coinmonth.csv", "x-episodes.csv", "x.md"} <= set(files))
    tg = R["t3_gate"]
    check(f"d10 the T3 gate over the whole world: {tg}", tg["violations"] == 0 and tg["brute_mismatch"] == 0 and tg["with_history"] > 0)


if __name__ == "__main__":
    t_ = time.time()
    which = sys.argv[1:] or ["a", "b", "c", "d"]
    bx = [w for w in which if w.startswith("b:")]                # b:<tau>:<strat 0|1>
    which = [w for w in which if not w.startswith("b:")]
    x3 = [w for w in which if w.startswith("x3:")]          # x3:<tau>:<n>:<strat 0|1>[:<linear 0|1>[:<seed0>]]
    which = [w for w in which if not w.startswith("x3:")]
    if "d" in which:
        part_d()
    if "a" in which:
        part_a()
    if "c" in which:
        part_c()
    if "b" in which:
        part_b()
    for spec in bx:
        f_ = spec.split(":")
        part_b(200, float(f_[1]), bool(int(f_[2])))
    for spec in x3:
        f_ = spec.split(":")
        part_x3(float(f_[1]), int(f_[2]), bool(int(f_[3])), linear=bool(int(f_[4])) if len(f_) > 4 else False, seed0=int(f_[5]) if len(f_) > 5 else 0)
    print(f"{'ALL PASS' if not fails else 'FAILS: ' + '; '.join(fails)}  ({time.time() - t_:.0f} s)")
    sys.exit(1 if fails else 0)
