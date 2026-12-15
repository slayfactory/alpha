#!/usr/bin/env python3
"""TK-1107 wave 2B: the wins and small-minus readers on the path table P-PATH (stored files only, no engine, no tick re-decode).

Rows: W-18 (state at +60 / +180 s) · W-07 (trail on the held far part) · W-14 (climax candle) · W-15 (absorbed low / dying sell tape) ·
W-11 (counts of touched trades only) · SM-18 (burst / spike in the 200 ms after the return trigger) · SM-19 (compression classes) · R1 (through-print count).

One reader process: `work()` reads each `path/<id>.npz` once and returns the per-trade numbers of every row; `tables()` (w2b_tables.py) builds the md tables from the per-trade csv.
Usage (srv):  python -I w2b_read.py <out dir> [--jobs 4] [--limit N]      -> <out>/w2b_pertrade.csv
Model (label «модель», seen data, not pre-registered): short, price path from the 1-s arrays of the path table; position = deposit, no leverage; money in % of the deposit.
 far part = the A-pre sleeve of the plan (p10k4: far take at -10 % from e8, far stop at +6 %, pre-empted at the next entry of the first-come list, else the 24-h cap), weight FP of the deposit
 (calibrated on the stored p10k4 line: 135 takes +503 $ on 500 $ -> 0.745 % per take at 10 % -> FP = 0.0745). Exit-side rows (SM-18, R1) use position = deposit (the plan's D6 scale, an upper edge).
"""
import argparse
import os
import sys
import time
from multiprocessing import Pool

import numpy as np
import pandas as pd

P = "/data/tk1107/path/out"
FP = 0.0745  # far-part weight of the deposit (stored p10k4 line: 503 $ / 135 takes / 500 $ / 0.10)
FPW = FP * 0.01  # pp of the deposit per bp of the far part
STOP_UP, TAKE_DN = 1.06, 0.90
W07_D = (100, 200, 400)
W14_M = (2, 3, 4, 6, 8)
W14_V = (0, 3, 5)  # 0 = move alone (the price-alone twin)
W15_N = (10, 30)
W15_IMP = (300, 500, 700)  # bps of the 1-min candle fall (open to low); 700 = the plan's ≥ 7 % knife, 300 / 500 added after the look (7 % is rare)
SM18_K = (2, 4, 8)
SM18_W = (1000, 5000, 30000)
R1_E = (0, 2, 5, 10, 25, 50)  # bps above the last print at the signal (p0): a resting sell limit above the market
R1_W = (1000, 5000, 30000, 60000)
R_BPS = 250.0


def bar_exit(z, tf, t_touch_ms, t_end_ms, mode):
    """first closed bar (tf s) whose end is >= the touch and <= the end of the held window; 'hh' = close above the previous bar's high, 'sma' = close above SMA20 of the closes. Returns the close or None."""
    t0 = int(z[f"b{tf}_t0"])
    c = z[f"b{tf}_c"]
    h = z[f"b{tf}_h"]
    ok = z[f"b{tf}_ok"]
    w = tf * 1000
    j0 = max(int(np.ceil((t_touch_ms - t0) / w)) - 1, 1)
    jmax = min(len(c) - 1, int((t_end_ms - t0) // w) - 1)
    for j in range(j0, jmax + 1):
        if not ok[j]:
            continue
        if mode == "hh":
            hit = c[j] > h[j - 1]
        else:
            w20 = c[max(0, j - 19): j + 1]
            hit = c[j] > w20.sum() / len(w20)  # SMA20 of the closes
        if hit:
            return float(c[j])
    return None


def work(arg):
    r, nxt, only = arg
    z = np.load(f"{P}/path/{r['id']}.npz")
    o = {"id": r["id"]}
    e8 = float(z["e8"])
    L8 = float(z["L8"])
    ent = int(z["ent"])
    ext = int(z["ext"])
    n_s = int(z["n_s"])
    sl, sh, slo = z["s_last"], z["s_hi"], z["s_lo"]
    ssv, sbv, scnt = z["s_sv"].astype(np.float64), z["s_bv"].astype(np.float64), z["s_cnt"]

    def gb(p):
        return (e8 - p) / e8 * 1e4  # bps our way (short)

    if only == "r1":
        r1_block(z, o, e8, ent, int(r["sig"]), sl, sh, slo)
        return o
    life_s = (ext - ent) / 1000.0
    Tend = n_s if nxt is None else int(min(n_s, max(1, (nxt - ent) // 1000)))
    o["Tend"] = Tend
    hi, lo = sh[:Tend], slo[:Tend]
    sp, tp = e8 * STOP_UP, e8 * TAKE_DN
    ks_ = np.flatnonzero(hi >= sp)
    kt_ = np.flatnonzero(lo <= tp)
    BIG = 10 ** 9
    ks = int(ks_[0]) if len(ks_) else BIG
    kt = int(kt_[0]) if len(kt_) else BIG
    if kt < ks:
        out, k_end, g_base = "take", kt, 1000.0
    elif ks < BIG:
        out, k_end, g_base = "stop", ks, -600.0
    else:
        out = "cap" if (nxt is None or (nxt - ent) // 1000 >= 86400) else "pre"
        k_end, g_base = Tend - 1, gb(float(sl[Tend - 1]))
    o["far_out"], o["far_end_s"], o["far_g"] = out, k_end + 1, g_base
    far_end_ms = ent + (k_end + 1) * 1000

    # ---------------- W-07: trail on the far part after the +10 % touch ----------------
    if out == "take":
        lo2 = slo[kt + 1:Tend].astype(float)
        hi2 = sh[kt + 1:Tend].astype(float)
        o["w07_touch"] = 1
        end_g = gb(float(sl[Tend - 1]))
        if len(lo2):
            cm = np.minimum.accumulate(lo2)
            o["w07_extra_bps"] = max(0.0, gb(cm[-1]) - 1000.0)  # how much further the low went after the touch (until the end of the held window)
            g_or = gb(cm[-1])
            mprev = np.r_[tp, np.minimum(tp, cm[:-1])]
            for d in W07_D:
                thr = mprev * (1 + d / 1e4)
                tr = np.flatnonzero(hi2 >= thr)
                gx = gb(thr[tr[0]]) if len(tr) else end_g
                o[f"w07__T{d}__d"] = FPW * (gx - 1000)
            sx = np.flatnonzero(hi2 >= sp)
            gh = -600.0 if len(sx) else end_g
            o["w07__hold__d"] = FPW * (gh - 1000)
        else:
            g_or = 1000.0
            o["w07_extra_bps"] = 0.0
            for d in W07_D:
                o[f"w07__T{d}__d"] = 0.0
            o["w07__hold__d"] = 0.0
        o["w07__oracle__d"] = FPW * (g_or - 1000)
        t_touch = ent + (kt + 1) * 1000
        t_end = ent + Tend * 1000
        for tf, mode, nm in ((300, "hh", "B5m"), (1800, "hh", "B30m"), (3600, "hh", "B1h"), (3600, "sma", "S1h")):
            px = bar_exit(z, tf, t_touch, t_end, mode)
            gx = gb(px) if px is not None else end_g
            o[f"w07__{nm}__d"] = FPW * (gx - 1000)
            o[f"w07__{nm}__fired"] = 1 if px is not None else 0
    else:
        o["w07_touch"] = 0

    # ---------------- W-14: climax candle on the far part ----------------
    t0b = int(z["b60_t0"])
    bo, bh, bl, bc = z["b60_o"].astype(float), z["b60_h"].astype(float), z["b60_l"].astype(float), z["b60_c"].astype(float)
    bvol = (z["b60_bv"].astype(np.float64) + z["b60_sv"].astype(np.float64))
    batr = z["b60_atr"]
    bok = z["b60_ok"]
    nb = len(bc)
    js = np.arange(16, nb)
    endj = t0b + (js + 1) * 60000
    cs = np.cumsum(bvol)
    volref = (cs[js - 1] - cs[js - 15]) / 14.0
    fall = bo[js] - bc[js]
    atrp = batr[js - 1]
    base_ok = bok[js] & np.isfinite(atrp) & (endj <= ent + Tend * 1000) & (volref > 0)
    for m in W14_M:
        for v in W14_V:
            cond = base_ok & (fall >= m * atrp) & (bvol[js] >= v * volref)
            key = f"w14__m{m}v{v}"
            idx = np.flatnonzero(cond)
            if not len(idx):
                continue
            jj = int(js[idx[0]])
            endms = int(t0b + (jj + 1) * 60000)
            o[key + "__ev"] = 1  # a climax candle exists before the end of the held window
            o[key + "__life"] = 1 if endms <= ext else 0
            if endms <= far_end_ms:
                px = float(bc[jj])
                s0 = int(np.ceil((endms - ent) / 1000))
                seg = slo[s0:k_end + 1]
                g_or = gb(float(seg.min())) if len(seg) else gb(px)
                o[key + "__d"] = FPW / 3.0 * (gb(px) - g_base)
                o[key + "__oracle__d"] = FPW / 3.0 * (g_or - g_base)
                nl = bl[jj + 1: jj + 61]
                nh = bh[jj + 1: jj + 61]
                o[key + "__cont"] = int(len(nl) > 0 and nl.min() <= px * 0.99)
                o[key + "__bounce"] = int(len(nh) > 0 and nh.max() >= px * 1.01)
                o[key + "__f"] = 1

    # ---------------- W-15: 1-min impulse, absorbed low / dying sell tape ----------------
    fallb = (bo[js] - bl[js]) / bo[js] * 1e4
    css = np.cumsum(ssv[:Tend])
    for imp in W15_IMP:
        impj = [int(j) for j, f_, e_ in zip(js, fallb, endj) if f_ >= imp and bok[j] and e_ <= ent + Tend * 1000]
        o[f"w15_imp{imp}"] = 1 if impj else 0
        for j in impj:
            a0 = max(0, int(np.ceil((t0b + j * 60000 - ent) / 1000)))
            a1 = min(Tend, int((t0b + (j + 1) * 60000 - ent) // 1000) + 1)
            thr = bo[j] * (1 - imp / 1e4)
            hit = np.flatnonzero(slo[a0:a1] <= thr)
            if not len(hit):
                continue
            t0s = a0 + int(hit[0])
            if t0s > k_end:
                continue
            o[f"w15_impf{imp}"] = 1
            seg = slo[t0s:Tend]
            cmn = np.minimum.accumulate(seg)
            newlow = np.r_[True, cmn[1:] < cmn[:-1]]
            ix = np.arange(len(seg))
            last = np.maximum.accumulate(np.where(newlow, ix, 0))
            for N in W15_N:
                if t0s - N < 0 or len(seg) <= N:
                    continue
                ref = css[t0s] - css[t0s - N]
                w = np.full(len(seg), np.nan)
                w[N:] = css[t0s + N: t0s + len(seg)] - css[t0s: t0s + len(seg) - N]
                stall = (ix - last) >= N
                for nm, cond in (
                    (f"stall{N}", stall),
                    (f"abs{N}", stall & (w >= 0.5 * ref)),
                    (f"die{N}", (ix >= N) & (w < 0.25 * ref)),
                ):
                    c2 = np.flatnonzero(cond & (ix >= N))
                    if not len(c2):
                        continue
                    t = t0s + int(c2[0])
                    key = f"w15__i{imp}__{nm}"
                    o[key + "__ev"] = 1
                    o[key + "__life"] = 1 if t < life_s else 0
                    if t <= k_end:
                        px = float(sl[t])
                        g_or = gb(float(slo[t:k_end + 1].min()))
                        o[key + "__d"] = FPW * (gb(px) - g_base)
                        o[key + "__oracle__d"] = FPW * (g_or - g_base)
                        nl, nh = slo[t + 1: min(Tend, t + 3601)], sh[t + 1: min(Tend, t + 3601)]
                        o[key + "__cont"] = int(len(nl) > 0 and nl.min() <= px * 0.98)
                        o[key + "__bounce"] = int(len(nh) > 0 and nh.max() >= px * 1.02)
                        o[key + "__f"] = 1
            break

    # ---------------- W-18: the state at +60 / +180 s ----------------
    for T in (60, 180):
        if Tend >= T:
            o[f"w18_prog{T}"] = gb(float(sl[T - 1]))
            sv_, bv_ = ssv[T - 30:T].sum(), sbv[T - 30:T].sum()
            o[f"w18_sell{T}"] = sv_ / (sv_ + bv_) if (sv_ + bv_) > 0 else np.nan
            o[f"w18_rate{T}"] = float(scnt[T - 30:T].sum()) / max(1.0, float(scnt[:30].sum()))

    # ---------------- W-11: counts of the touched trades only (no outcome) ----------------
    vol_s = sbv[:Tend] + ssv[:Tend]
    cvs = np.cumsum(vol_s)
    for tag, mult in (("r1", 1.0), ("r3", 3.0)):
        thr = e8 * (1 - mult * R_BPS / 1e4)
        k1_ = np.flatnonzero(lo <= thr)
        if not len(k1_):
            continue
        k1 = int(k1_[0])
        o[f"w11_{tag}"] = 1
        o[f"w11_{tag}_inlife"] = 1 if k1 < life_s else 0
        l2, h2 = slo[k1:Tend].astype(float), sh[k1:Tend].astype(float)
        cm = np.minimum.accumulate(l2)
        mprev = np.r_[thr, np.minimum(thr, cm[:-1])]
        for nm, bps in (("b20", 0.2 * R_BPS), ("b40", 0.4 * R_BPS)):
            bb = np.flatnonzero(h2 >= mprev * (1 + bps / 1e4))
            if not len(bb):
                continue
            kb = int(bb[0])  # second of the bounce trigger (relative to k1)
            o[f"w11_{tag}_{nm}"] = 1
            o[f"w11_{tag}_{nm}_inlife"] = 1 if (k1 + kb) < life_s else 0
            low_val = mprev[kb]
            # swing low second: last second at or before kb with the running low
            kl = int(np.flatnonzero(cm[:kb + 1] <= low_val + 1e-9)[0]) if kb < len(cm) else kb
            # resume = a new low below the pre-bounce low; bounce high = max high from the bounce start until the resume
            rs = np.flatnonzero(l2[kb:] < low_val)
            end_b = kb + int(rs[0]) if len(rs) else len(h2)
            bhigh = h2[kl:end_b + 1].max() if end_b >= kl else h2[kb]
            lh = bhigh < e8
            o[f"w11_{tag}_{nm}_lh"] = 1 if lh else 0
            sec0 = k1
            leg_rate = (cvs[k1] / max(1, k1 + 1))
            bn = max(1, end_b - kl)
            b_rate = (cvs[min(Tend - 1, k1 + end_b)] - cvs[k1 + kl]) / bn if k1 + kl < Tend else np.nan
            o[f"w11_{tag}_{nm}_lowvol"] = 1 if (lh and np.isfinite(b_rate) and b_rate < 0.5 * leg_rate) else 0

    # ---------------- SM-18: tape in the 200 ms after the return trigger (rt exits only) ----------------
    if r["kind"] == "rt":
        tt, tp_, tv, tb = z["tx_t"], z["tx_p"].astype(float), z["tx_v"].astype(float), z["tx_b"]
        trig = ext - 4
        tb_t, tb_p = tt[tb], tp_[tb]  # buyer-initiated prints: the price a short pays to cover (the ask side)

        def px_at(ms):
            i = int(np.searchsorted(tt, ms, side="right")) - 1
            return float(tp_[i]) if i >= 0 else np.nan

        def pb_at(ms):
            i = int(np.searchsorted(tb_t, ms, side="right")) - 1
            return float(tb_p[i]) if i >= 0 else np.nan

        p_ext, p_trig = px_at(ext), px_at(trig)
        pb_ext = pb_at(ext)
        m1 = (tt > trig) & (tt <= trig + 200)
        o["sm18_n"] = int(m1.sum())
        o["sm18_vol"] = float(tv[m1].sum())
        o["sm18_buyvol"] = float(tv[m1 & tb].sum())
        mb = m1 & tb
        o["sm18_up200"] = 1 if (mb.any() and tp_[mb].max() > pb_at(trig)) else 0  # a buyer print above the trigger's buyer print inside the window
        o["sm18_trig_vs_L_bps"] = (p_trig - L8) / L8 * 1e4
        if np.isfinite(p_ext) and p_ext > 0:
            # last-print version (biased: a sell print at the bid is lower than the buy print at the ask = spread bounce)
            o["sm18_gain_read"] = (p_ext - px_at(ext + 204)) / p_ext * 1e4
            for W in SM18_W:
                o[f"sm18_gain_{W}"] = (p_ext - px_at(ext + W)) / p_ext * 1e4
        if np.isfinite(pb_ext) and pb_ext > 0:
            # buyer-print version: the exit price is the last buyer print at or before the exit ms and the later one the last buyer print at or before the later ms
            o["sm18_bgain_read"] = (pb_ext - pb_at(ext + 204)) / pb_ext * 1e4
            for W in SM18_W:
                o[f"sm18_bgain_{W}"] = (pb_ext - pb_at(ext + W)) / pb_ext * 1e4
            pb204 = pb_at(ext + 204)  # the first moment the 200 ms read can act: both groups are compared from this price
            for W in SM18_W:
                o[f"sm18_cgain_{W}"] = (pb204 - pb_at(ext + W)) / pb204 * 1e4
    # ---------------- SM-19: compression of the base before the break (bars before the entry bar only) ----------------
    tr30 = z["b1800_tr"][:15].astype(float)
    h30, l30 = z["b1800_h"][:15].astype(float), z["b1800_l"][:15].astype(float)
    o["sm19_cra"] = (tr30[11:15].sum() / 4.0) / (tr30.sum() / 15.0) if tr30.sum() > 0 else np.nan
    o["sm19_rng8"] = (h30[7:15].max() - l30[7:15].min()) / e8 * 1e4
    atr14 = float(z["b1800_atr"][14])
    o["sm19_rng8_atr"] = (h30[7:15].max() - l30[7:15].min()) / atr14 if np.isfinite(atr14) and atr14 > 0 else np.nan
    o["sm19_rng15h"] = (z["b3600_h"][:15].max() - z["b3600_l"][:15].min()) / e8 * 1e4
    r1_block(z, o, e8, ent, int(r["sig"]), sl, sh, slo)
    return o


def r1_block(z, o, e8, ent, sig, sl, sh, slo):
    """R1: resting sell limit at E = p0 + s bps; p0 = the last print AT OR BEFORE THE SIGNAL ms (not the entry ms: the 4 ms between `sig` and `ent` hold prints the signal did not see);
    the order is live from `ent` = sig + 4 ms; a fill = a buyer-initiated print with t > ent at price >= E (touch) or > E (through). E is also put on the tick grid (rounded up / nearest / down: forms gc / gn / gf) for the strict tick-grid forms."""
    BIG = 10 ** 9
    tt, pp, bb = z["te_t"], z["te_p"].astype(float), z["te_b"]
    mk = tt > ent
    isig = int(np.searchsorted(tt, sig, side="right")) - 1
    fallback = isig < 0
    p0 = float(z["p0"]) if fallback else float(pp[isig])  # fallback (no print in the 2 s before the signal): the stored p0 (last print at or before the entry)
    o["r1_p0_fallback"] = 1 if fallback else 0
    o["r1_p0_vs_e8_bps"] = (p0 - e8) / e8 * 1e4
    o["r1_p0_ent_vs_sig_bps"] = (float(z["p0"]) - p0) / p0 * 1e4  # how far the entry-cut p0 of the first version sat from the signal-cut one
    allp = np.unique(np.concatenate([sl[:86400], sh[:86400], slo[:86400]]))
    tick = int(np.gcd.reduce(allp[allp > 0].astype(np.int64)))
    o["r1_tick_e8"] = tick
    for dE in R1_E:
        E = p0 * (1 + dE / 1e4)
        o[f"r1__E{dE}__gain"] = (E - e8) / e8 * 1e4
        forms = [("buy", mk & bb & (pp >= E)), ("thru", mk & bb & (pp > E)), ("any", mk & (pp >= E))]
        for rn, fn in (("c", np.ceil), ("n", np.round), ("f", np.floor)):  # E put on the tick grid: rounded up / to the nearest tick / down
            Et = float(fn(E / tick) * tick)
            o[f"r1__E{dE}__g{rn}gain"] = (Et - e8) / e8 * 1e4
            forms += [(f"g{rn}buy", mk & bb & (pp >= Et)), (f"g{rn}thru", mk & bb & (pp > Et))]
        for form, cond in forms:
            ix = np.flatnonzero(cond)
            t_fill = (int(tt[ix[0]]) - ent) if len(ix) else BIG
            o[f"r1__E{dE}__{form}__tfill"] = t_fill if len(ix) else np.nan
            for W in R1_W:
                o[f"r1__E{dE}__{form}__W{W}"] = 1 if t_fill <= W else 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--only", default="", help="r1 = recompute only the R1 columns and merge them into --base")
    ap.add_argument("--base", default="", help="existing w2b_pertrade.csv to merge the --only columns into")
    a = ap.parse_args()
    t0 = time.time()
    tr = pd.read_csv(f"{P}/trades.csv")
    pt = pd.read_csv(f"{P}/path_trades.csv", usecols=["id", "life_ms", "mfe_life_bps", "mfe_24h_bps", "mae_24h_bps", "mae_life_bps", "ent_vs_L_bps"])
    tr = tr.merge(pt, on="id", how="left").sort_values("ent").reset_index(drop=True)
    nxt = tr["ent"].shift(-1)
    jobs = [(tr.iloc[i].to_dict(), None if pd.isna(nxt.iloc[i]) else int(nxt.iloc[i]), a.only) for i in range(len(tr))]
    if a.limit:
        jobs = jobs[: a.limit]
    with Pool(a.jobs) as p:
        res = p.map(work, jobs, chunksize=8)
    df = pd.DataFrame(res)
    if a.only:
        base = pd.read_csv(a.base)
        base = base[[c for c in base.columns if not c.startswith("r1")]]
        df = base.merge(df, on="id", how="inner")
    else:
        df = tr.merge(df, on="id", how="inner")
    os.makedirs(a.out, exist_ok=True)
    df.to_csv(f"{a.out}/w2b_pertrade.csv", index=False, float_format="%.6g")
    print(f"trades {len(df)} cols {df.shape[1]} wall {time.time() - t0:.1f}s", file=sys.stderr)


if __name__ == "__main__":
    main()
