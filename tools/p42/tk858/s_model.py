#!/usr/bin/env python3
"""TK-858 phase 4 (prereg PS-1154): MODEL of the shortlist S1–S8 on top of flat 3 % per lot, 429 trades, tick store (srv).

  python3 s_model.py -> /data/p42-tk858/s/s_model.md, s_trades.csv, s_summary.json

Definitions — PS-1154 «Implementation». Money lev 3, % of the 500 $ margin. Reading: per-trade Δ vs flat 3 % summed by entry day,
paired circular block bootstrap by days (10 000, block ceil(n^(1/3)), seed 858), Holm over the 10 cells; limits of PS-1154.
"""
import csv
import datetime as dt
import glob
import io
import json
import math
import os
import sys
import zipfile

import numpy as np

sys.path.insert(0, "/data/p42-tk858/code")
sys.path.insert(0, "/data/p42-tk816/code")
import lib858 as L  # noqa: E402
import tape as TP  # noqa: E402

TP.ZIP_DIRS = TP.ZIP_DIRS + ["/data/p42-tk803/w-2026-12-02/n2/tree/aggtrades"]
OUT = "/data/p42-tk858/s"
CAP = 0.03
MIN = 60000
FEE = L.fee


def sim(tr, stop_sched=None, force=None, reentry=None):
    """stop_sched {lot: [(ms, px)]} piecewise structure stop (min with the 3 % cap); force {lot: ms} market exit at the first trade ≥ ms;
    reentry {"mult", "win", "max_age"}: one lot-1 re-entry after a lot-1 STOP. Returns (net $ lev 1, info)."""
    t, p = tr.t, tr.p
    net, info = 0.0, {"stop": False, "forced": False, "re": False, "lots": []}
    out0 = None
    for k in sorted(tr.ent):
        ems, epx, q, typ = tr.ent[k]
        if k == 1 and out0 is not None and out0 < ems:
            continue
        info["lots"].append(k)
        net -= FEE(typ, q)
        cap = epx * (1 + CAP)
        i0 = int(np.searchsorted(t, ems, "right"))
        ss = np.full(len(t) - i0, np.inf)
        for a_ms, px in (stop_sched or {}).get(k, []):
            ss[np.searchsorted(t[i0:], a_ms, "left"):] = px
        st = np.maximum(np.minimum(ss, cap), epx + 1)
        hit = np.nonzero(p[i0:] >= st)[0]
        h = i0 + int(hit[0]) if len(hit) else None
        fk = (force or {}).get(k)
        hf = int(np.searchsorted(t, fk, "left")) if fk is not None else None
        if hf is not None and hf >= len(t):
            hf = None
        forced = hf is not None and (h is None or hf < h)
        if forced:
            h = max(hf, i0)
        exits = [f for f in tr.exits if f[3] == k]
        rem, cutp, cut_ms = q, None, None
        if h is not None:
            hms = int(t[h])
            before = [f for f in exits if f[0] < hms]
            left = q - sum(f[5] / 1e6 for f in before)
            if left > 1e-9:
                for f in before:
                    net += f[5] / 1e6 * (1 - f[4] / epx) - FEE(f[2], f[5] / 1e6)
                net += left * (1 - p[h] / epx) - FEE("stop", left)
                info["forced" if forced else "stop"] = True
                cut_ms = hms
                if k == 0:
                    out0 = hms
                # re-entry (lot 1 only, after a stop, not after a forced exit)
                if reentry and k == 0 and not forced and (hms - ems) <= reentry["max_age"]:
                    later = [f for f in exits if f[0] >= hms]
                    if later:
                        rp = epx * reentry["mult"]
                        j = np.nonzero(p[h + 1:] <= rp)[0]
                        if len(j):
                            r = h + 1 + int(j[0])
                            rms = int(t[r])
                            if rms - hms <= reentry["win"] and rms < later[-1][0]:
                                info["re"] = True
                                net -= FEE("limit", left)
                                cap2 = rp * (1 + CAP)
                                c = np.nonzero(p[r:] >= cap2)[0]
                                c2 = r + int(c[0]) if len(c) else None
                                c2ms = int(t[c2]) if c2 is not None else None
                                rem2 = left
                                for f in later:
                                    if f[0] <= rms or (c2ms is not None and f[0] >= c2ms):
                                        continue
                                    qq = min(f[5] / 1e6, rem2)
                                    net += qq * (1 - f[4] / rp) - FEE(f[2], qq)
                                    rem2 -= qq
                                if c2 is not None and rem2 > 1e-9:
                                    net += rem2 * (1 - p[c2] / rp) - FEE("stop", rem2)
                                elif rem2 > 1e-9:          # base exits after the re-entry had less size than the remainder: close at the last base fill price
                                    lf = later[-1]
                                    net += rem2 * (1 - lf[4] / rp) - FEE(lf[2], rem2)
                continue
        for f in exits:
            net += f[5] / 1e6 * (1 - f[4] / epx) - FEE(f[2], f[5] / 1e6)
        if k == 0:
            out0 = max((f[0] for f in exits), default=None)
    return net, info


# ---------------------------------------------------------------- rules
def s3_sched(tr, T):
    return {0: [(tr.ent[0][0] + T * MIN, tr.e1 * 1.02)]}


def s4_sched(tr):
    """band of >= 10 consecutive 1m closes >= e1*1.01 within 0.4 % of e1, from entry + 20 min; armed at the 10th close; trigger > max close."""
    e1 = tr.e1
    m0 = (tr.ent[0][0] + 20 * MIN) // MIN
    m1 = tr.last_ms // MIN
    out, run = [], []
    armed = False
    for m in range(m0, m1 + 1):
        i = np.searchsorted(tr.bmin, m)
        if i >= len(tr.bmin) or tr.bmin[i] != m:
            continue
        c = int(tr.bars[i, 4])
        if c >= e1 * 1.01 and (not run or max(run + [c]) - min(run + [c]) <= 0.004 * e1):
            run.append(c)
        else:
            run = [c] if c >= e1 * 1.01 else []
            if armed:
                out.append(((m + 1) * MIN, np.inf))
                armed = False
        if len(run) >= 10:
            out.append(((m + 1) * MIN, max(run) + 1))
            armed = True
    sch = out
    return {0: sch, 1: sch}


def s5_force(tr):
    """running max M at tM; at tM + 15 min with no new max: min over [tM, tM+15] > M − 0.4 (M − e1) and last trade >= e1 * 1.015 -> close all."""
    t, p = tr.t, tr.p
    e1 = tr.e1
    i0 = int(np.searchsorted(t, tr.ent[0][0], "left"))
    tt, pp = t[i0:], p[i0:]
    if not len(pp):
        return None
    rm = np.maximum.accumulate(pp)
    newmax = np.r_[True, rm[1:] > rm[:-1]]
    idx = np.nonzero(newmax)[0]
    for n, j in enumerate(idx):
        M = rm[j]
        if M < e1 * 1.015:
            continue
        tchk = tt[j] + 15 * MIN
        nxt = idx[n + 1] if n + 1 < len(idx) else len(tt)
        if nxt < len(tt) and tt[nxt] <= tchk:
            continue                                        # a new max came before the 15 min
        k = int(np.searchsorted(tt, tchk, "left"))
        if k >= len(tt):
            return None
        if pp[j:k].min() > M - 0.4 * (M - e1) and pp[k - 1] >= e1 * 1.015:
            return int(tchk)
    return None


def s6_feat(tr):
    a = tr.ent[0][0]
    T, P, Q, _ = TP.Tape(tr.sym, keep=2).span(a - 360 * MIN, a - 1)
    if not len(T):
        return None
    m = T // MIN
    um, i0 = np.unique(m, return_index=True)
    cl = P[np.r_[i0[1:], len(P)] - 1]
    below = np.nonzero(cl <= tr.L)[0]
    st_m = um[below[-1]] + 1 if len(below) else um[0]
    ks = np.searchsorted(T, st_m * MIN)
    ext = (P[ks:].max() / tr.L - 1) * 100 if ks < len(P) else 0.0
    mins = (a - st_m * MIN) / MIN
    v = Q * P / 1e8
    vr = (v[ks:].sum() / max(mins, 1)) / (v.sum() / 360)
    return ext, mins, vr


def s7_feat(tr):
    d = tr.ent[0][0] // 86_400_000
    x = TP.Tape(tr.sym, keep=1).day(d)
    if x is None:
        return None
    return (tr.e1 / x[1][0] - 1) * 100


def oi_series(sym, a, b):
    out = []
    for f in sorted(glob.glob(f"/data/p42-tk858/oi/{sym}/{sym}-metrics-*.zip")):
        d = f[-14:-4]
        dm = int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
        if dm + 86_400_000 < a or dm > b:
            continue
        try:
            with zipfile.ZipFile(f) as z, z.open(z.namelist()[0]) as fh:
                for row in csv.DictReader(io.TextIOWrapper(fh)):
                    ts = int(dt.datetime.fromisoformat(row["create_time"]).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
                    out.append((ts, float(row["sum_open_interest"])))
        except (zipfile.BadZipFile, KeyError, ValueError):
            continue
    out.sort()
    return out


def s8_force(tr):
    a = tr.ent[0][0]
    s = oi_series(tr.sym, a - 86_400_000, tr.last_ms)
    if not s:
        return None, False
    ts = np.array([x[0] for x in s])
    oi = np.array([x[1] for x in s])
    j0 = np.searchsorted(ts, a, "right") - 1
    if j0 < 0:
        return None, True
    for j in range(j0 + 1, len(ts)):
        if ts[j] > tr.last_ms:
            break
        k = int(np.searchsorted(tr.t, ts[j], "right")) - 1
        if k < 0:
            continue
        if oi[j] / oi[j0] - 1 >= 0.02 and tr.p[k] >= tr.e1 * 1.015:
            return int(ts[j]), True
    return None, True


# ---------------------------------------------------------------- reading
DAYS = [dt.date(2026, 1, 1) + dt.timedelta(days=i) for i in range((dt.date(2026, 11, 24) - dt.date(2026, 1, 1)).days + 1)]
POS = {d: i for i, d in enumerate(DAYS)}


def boot(dd, nb=10000, seed=858):
    n = len(dd)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    nblk = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(nb, nblk))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    return dd[idx.reshape(nb, -1)[:, :n]].sum(1)


def main():
    os.makedirs(OUT, exist_ok=True)
    T = L.load()
    base = {}
    feats6, feats7, oi_has = {}, {}, {}
    res = {c: {} for c in ["S1a", "S1b", "S2", "S3a", "S3b", "S4", "S5", "S6", "S7", "S8"]}
    for tr in T:
        b, bi = sim(tr)
        base[tr.i] = (b, bi)
        res["S1a"][tr.i] = sim(tr, reentry={"mult": 1.01, "win": 60 * MIN, "max_age": 10 ** 15})
        res["S1b"][tr.i] = sim(tr, reentry={"mult": 1.0, "win": 60 * MIN, "max_age": 10 ** 15})
        res["S2"][tr.i] = sim(tr, reentry={"mult": 1.01, "win": 60 * MIN, "max_age": 15 * MIN})
        res["S3a"][tr.i] = sim(tr, stop_sched=s3_sched(tr, 20))
        res["S3b"][tr.i] = sim(tr, stop_sched=s3_sched(tr, 30))
        res["S4"][tr.i] = sim(tr, stop_sched=s4_sched(tr))
        f5 = s5_force(tr)
        res["S5"][tr.i] = sim(tr, force={0: f5, 1: f5} if f5 else None)
        f8, has = s8_force(tr)
        oi_has[tr.i] = has
        res["S8"][tr.i] = sim(tr, force={0: f8} if f8 else None)
        feats6[tr.i] = s6_feat(tr)
        feats7[tr.i] = s7_feat(tr)
    # S6: composite, tercile fixed on A
    TT = {tr.i: tr for tr in T}
    A6 = [i for i in feats6 if TT[i].per == "A" and feats6[i] is not None]
    cols = [np.array([feats6[i][c] for i in A6]) for c in range(3)]

    def rank(i):
        f = feats6[i]
        return np.mean([np.searchsorted(np.sort(cols[c]), f[c], "right") / len(cols[c]) for c in range(3)])
    comp = {i: rank(i) for i in feats6 if feats6[i] is not None}
    cut = np.quantile([comp[i] for i in A6], 2 / 3)
    for tr in T:
        skip6 = tr.i in comp and comp[tr.i] >= cut
        skip7 = feats7[tr.i] is not None and feats7[tr.i] >= 15
        res["S6"][tr.i] = ((0.0, {"stop": False, "forced": False, "re": False, "lots": [], "skip": True}) if skip6 else base[tr.i])
        res["S7"][tr.i] = ((0.0, {"stop": False, "forced": False, "re": False, "lots": [], "skip": True}) if skip7 else base[tr.i])
    # reading
    names = list(res)
    rows, summ = [], {}
    dd = {}
    bsum = {"A": 0.0, "B": 0.0, "F": 0.0}
    for tr in T:
        bsum[tr.per] += base[tr.i][0] * 3
    for c in names:
        per = {"A": 0.0, "B": 0.0, "F": 0.0}
        dser = np.zeros(len(DAYS))
        days = {}
        stops = []
        wc_n, wc_usd, a_sav, sk_n, sk_sum, sk_win = 0, 0.0, 0.0, 0, 0.0, 0
        sk_stop = 0
        worst = 0.0
        for tr in T:
            v, inf = res[c][tr.i]
            b = base[tr.i][0]
            dv = (v - b) * 3
            per[tr.per] += dv
            if tr.per != "F":
                dser[POS[tr.day]] += dv
                days[tr.day] = days.get(tr.day, 0.0) + v
                worst = min(worst, v * 3 / 5)
                if inf.get("stop") or (inf.get("forced") and v < 0):
                    stops.append((tr.exit_ms, v * 3))
                if b > 0 and v < b - 1e-9:
                    wc_n += 1
                    wc_usd += dv
                if tr.kind == "stop":
                    a_sav += dv
                if inf.get("skip"):
                    sk_n += 1
                    sk_sum += b * 3
                    sk_win += int(b > 0)
                    sk_stop += int(base[tr.i][1]["stop"])
        stops.sort()
        sl = [x[1] for x in stops]
        w3 = min((sum(sl[k:k + 3]) for k in range(len(sl) - 2)), default=0.0) / 5
        ddv, rh = L.daily_dd(days)
        bs = boot(dser)
        p2 = float(min(1.0, 2 * min((bs <= 0).mean(), (bs >= 0).mean())))
        summ[c] = dict(dA=per["A"], dB=per["B"], dAB=per["A"] + per["B"], dF=per["F"], p2=p2, bs=bs, worst=worst, w3=w3, wc_n=wc_n, wc_usd=wc_usd,
                       a_sav=a_sav, dd=ddv, rh=rh, stops=len(sl), sk_n=sk_n, sk_sum=sk_sum, sk_win=sk_win, sk_stop=sk_stop,
                       n_re=sum(1 for tr in T if res[c][tr.i][1].get("re")), n_forced=sum(1 for tr in T if res[c][tr.i][1].get("forced")))
    order = sorted(names, key=lambda c: summ[c]["p2"])
    for r, c in enumerate(order):
        al = 0.05 / (len(names) - r)
        s = summ[c]
        lo, hi = np.quantile(s["bs"], [al / 2, 1 - al / 2])
        s.update(holm_a=al, lo=float(lo), hi=float(hi))
        filt = c in ("S6", "S7")
        ok = (s["dAB"] >= 50 and lo > 0 and s["dA"] >= 0 and s["dB"] >= 0 and s["worst"] >= -9.2 and s["w3"] >= -18.4 and s["dd"] <= 88.6
              and (filt or (s["wc_n"] <= 7 and -s["wc_usd"] <= 0.5 * max(s["a_sav"], 0))))
        if filt:
            ok = ok and s["sk_sum"] < 0 and s["sk_win"] <= 2 * max(s["sk_stop"], 0)
        s["pass"] = bool(ok)
        s["lookahead_check"] = bool(c in ("S3a", "S3b", "S4", "S5", "S8") and s["dAB"] > 150)
    md = [f"Baseline flat 3 % (MODEL): A {bsum['A']:+.2f} · B {bsum['B']:+.2f} · A+B {bsum['A'] + bsum['B']:+.2f} · F {bsum['F']:+.2f} $ lev 3. "
          f"S6 cut (A 66,7 % of the composite) = {cut:.3f}; S8 trades with OI data: {sum(oi_has.values())} / {len(T)}.", "",
          "| cell | Δ A $ | Δ B $ | Δ A+B $ | Holm α | paired CI at Holm α $ | p | Δ F $ | worst trade % | worst 3 stops % | stops n | winners cut n / $ | Δ on a (18 stops) $ | drawdown $ | re-high d | re-entries / forced exits | skipped n / Σ $ / winners / base stops | pass |",
          "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c in names:
        s = summ[c]
        md.append(f"| {c} | {s['dA']:+.2f} | {s['dB']:+.2f} | {s['dAB']:+.2f} | {s['holm_a']:.4f} | [{s['lo']:+.2f}; {s['hi']:+.2f}] | {s['p2']:.3f} | {s['dF']:+.2f} | {s['worst']:+.1f} | {s['w3']:+.1f} | {s['stops']} | "
                  f"{s['wc_n']} / {s['wc_usd']:+.2f} | {s['a_sav']:+.2f} | {s['dd']:.2f} | {s['rh']} | {s['n_re']} / {s['n_forced']} | {s['sk_n']} / {s['sk_sum']:+.2f} / {s['sk_win']} / {s['sk_stop']} | "
                  f"{'**PASS**' if s['pass'] else 'no'}{' (look-ahead check)' if s['lookahead_check'] else ''} |")
    open(f"{OUT}/s_model.md", "w").write("\n".join(md) + "\n")
    json.dump({c: {k: v for k, v in s.items() if k != "bs"} for c, s in summ.items()}, open(f"{OUT}/s_summary.json", "w"), indent=1, default=float)
    with open(f"{OUT}/s_trades.csv", "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["i", "sym", "per", "kind", "flat3_usd3"] + names)
        for tr in T:
            w.writerow([tr.i, tr.sym, tr.per, tr.kind, round(base[tr.i][0] * 3, 3)] + [round(res[c][tr.i][0] * 3, 3) for c in names])
    print("\n".join(md))


if __name__ == "__main__":
    main()
