#!/usr/bin/env python3
"""TK-1045 H-383 stage M (PS-1385 sections 5.2, 5.3, 11): the post-touch rule on the raw coin path, no engine. 18 readings: 24 h cap (3 arms H0 / H1 / H2 x k {4, 6} x S {2.5, 6} = 12) and 72 h cap (H0 / H1 / H2 x k 6 x S {2.5, 6} = 6).
Touched set (first-come setups, complete window): the first print <= fill x (1 - k x 2,5 %) lies before the first print >= fill x (1 + S) (the far part's own stop) inside the cap.
Arms after the touch: H1 first 1-h close >= SMA20 (UTC bars incl. the current), H2 trail 1,5R (3,75 % of the fill) above the running low, H3 the touch itself, H0 the cap; every arm is cut by the stop (first print >= fill x (1 + S)).
Exit fill = the first EXIT-SIDE print (ev_tape flag B = True, checked 120 / 120 against the engine in g0b45) >= decision + 4 ms; statistic = post-touch P&L of the half lot (50 %) in % of the deposit,
(touch price - exit price) / fill x 50 - 0,5 x 4,5 bps (taker 3,5 + slip 1 on the exit leg), pp a month by year with L.MONTHS (5 / 11); paired H1 - H2 / H3 / H0 with a 90 % 7-day-block interval (q 5, 95; days of the touch).
Nulls: N3t (400 draws; the hold time of each touched setup drawn from H1's own hold-time distribution by a permutation, cut at its own cap; gate), N3 (400 draws; SMA period 5..60, bar offset 0..59 min, k 6 readings only; info).
Labels: the stage-M ladder of section 11. Reads ticks through ev_tape.Store (days <= 13.11.2026; windows whose cap passes 14.11 are excluded).

  srv: PYTHONPATH=/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python stage_m.py <out dir>
"""
import json
import os
import sys

import numpy as np

import common45 as K
import lib as L

A = L.A
ARMS = ("H0", "H1", "H2", "H3")
COST = 0.5 * 0.045                         # % of the deposit: exit leg of the half lot, taker 3,5 + slip 1 bps
READ = [(24, k, S) for k in (4, 6) for S in (2.5, 6.0)] + [(72, 6, S) for S in (2.5, 6.0)]
DRAWS = 400
MON = {"2025": 5.0, "2026": 10.4}


def load(pool, hor, ks):
    """per first-come row with a complete window and a +kR touch for some k in `ks`: compact records (memory: the raw path of a hot coin is GBs, 72 h of 300 setups did not fit 40 GB on the first try).
    Kept: the minute closes of [fill - 64 h, cap] (bars of any offset / period are read from them), the exit-side prints (B = True) from the first touch on, the stop times, the touch records."""
    out = []
    cap = hor * K.HOUR
    for i, r in enumerate(pool):
        if not r["fc"]:
            continue
        a, e = r["ent"], r["ent_px"]
        if a + cap > K.T.LAST_MS:
            continue
        st = K.STORES[r["per"]]
        t, p, _v, b, okd = st.span(r["sym"], a - 64 * K.HOUR, a + cap)
        if not (len(okd) and all(okd.get(d, False) for d in range(a // K.DAY, (a + cap - 1) // K.DAY + 1))):
            continue
        i0 = int(np.searchsorted(t, a, "left"))
        i1 = int(np.searchsorted(t, a + cap, "right"))
        rec = dict(i=i, a=a, e=e, per=r["per"], mo=r["mo"], sym=r["sym"], cap=cap, ts={}, k={})
        for S in (2.5, 6.0):
            j = K.first_ge(t, p, e * (1 + S / 100), i0)
            rec["ts"][S] = int(t[j]) if 0 <= j < i1 else None
        for k in ks:
            res = K.post_touch(t[:i1], p[:i1], a, e, k, cap)
            if res is not None:
                rec["k"][k] = dict(tt=res["touch_ms"], tp=res["touch_px"], h1=res["h1_ms"], h2=int(t[res["h2_i"]]) if res["h2_i"] >= 0 else None)
        if not rec["k"]:
            continue
        t_first = min(x["tt"] for x in rec["k"].values())
        j = int(np.searchsorted(t[:i1], t_first, "left"))
        sel = b[j:i1].astype(bool)
        rec["tB"], rec["pB"] = t[j:i1][sel].copy(), p[j:i1][sel].copy()
        rec["m0"] = (a - 64 * K.HOUR) // K.MIN
        rec["mc"] = K.minute_closes_from_ticks(t[:i1], p[:i1], rec["m0"], (a + cap) // K.MIN - rec["m0"] + 1)
        out.append(rec)
    return out


def fill_px(rec, dec):
    """price of the exit at decision `dec`: the first exit-side (B = True) print >= dec + 4 ms; the last exit-side print of the window when none."""
    ix = int(np.searchsorted(rec["tB"], dec + K.LAT, "left"))
    return int(rec["pB"][ix]) if ix < len(rec["tB"]) else int(rec["pB"][-1])


def arm_decisions(rec, k, S):
    """decision ms per arm (stop-cut), or None when the touch is not in the set."""
    x = rec["k"].get(k)
    if x is None:
        return None
    ts = rec["ts"][S]
    if ts is not None and ts <= x["tt"]:
        return None
    end = rec["a"] + rec["cap"]
    d = {"H0": end, "H1": x["h1"] if x["h1"] is not None else end, "H2": x["h2"] if x["h2"] is not None else end, "H3": x["tt"]}
    if ts is not None:
        d = {a: min(v, ts) for a, v in d.items()}
    return d


def pnl(rec, k, dec):
    x = rec["k"][k]
    return 50.0 * (x["tp"] - fill_px(rec, dec)) / rec["e"] - COST


def day_series(per, ms_list, vals):
    d0 = K.T.ms_of("2025-08-01") if per == "2025" else K.T.ms_of("2026-01-01")
    n = 153 if per == "2025" else 317
    a = np.zeros(n)
    for m, v in zip(ms_list, vals):
        i = (m - d0) // K.DAY
        if 0 <= i < n:
            a[i] += v
    return a


def ci_pp(diffs, touches, per, seed):
    d = day_series(per, touches, diffs)
    lo, hi = A.boot_ci(d, np.random.default_rng(seed), 7, 4000, (5, 95))
    return lo / L.MONTHS[per], hi / L.MONTHS[per]


def n3t_draws(recs, k, S, rng):
    """N3t: Σ over the set of the post-touch P&L when the hold time is a permutation of H1's own hold times (cut at the cap and by the stop); returns {per: [pp a month per draw]}."""
    dec = [arm_decisions(r, k, S) for r in recs]
    hold = np.array([d["H1"] - r["k"][k]["tt"] for r, d in zip(recs, dec)])
    out = {p: [] for p in L.PER}
    for _ in range(DRAWS):
        perm = rng.permutation(len(recs))
        s = {p: 0.0 for p in L.PER}
        for j, (r, d) in enumerate(zip(recs, dec)):
            end = r["a"] + r["cap"]
            t = min(r["k"][k]["tt"] + int(hold[perm[j]]), end)
            if r["ts"][S] is not None:
                t = min(t, r["ts"][S])
            s[r["per"]] += pnl(r, k, t)
        for p in L.PER:
            out[p].append(s[p] / L.MONTHS[p])
    return out


def bars_close(rec, bounds):
    """last print before each boundary bounds[1:] (a multiple of one minute) = the close of the minute before it, from the record's minute closes; 0 before the first print / outside the window."""
    mi = bounds[1:] // K.MIN - 1 - rec["m0"]
    ok = (mi >= 0) & (mi < len(rec["mc"]))
    return np.where(ok, rec["mc"][np.clip(mi, 0, len(rec["mc"]) - 1)], 0)


def h1_dec(r, k, per_len, off):
    """decision ms of the hold rule with SMA period `per_len` over 1-h bars aligned at `off` ms (first bar close >= SMA incl. the current bar, from the touch bar on), else the cap; (20, 0) = H1."""
    x = r["k"][k]
    end = r["a"] + r["cap"]
    j_t = (x["tt"] - off) // K.HOUR
    j_last = (end - off) // K.HOUR - 1
    j0 = j_t - per_len + 1
    nb = j_last - j0 + 1
    if nb < per_len:
        return end
    bounds = off + (j0 + np.arange(nb + 1, dtype=np.int64)) * K.HOUR
    cl = bars_close(r, bounds)
    cs = np.r_[0, np.cumsum(cl)]
    cp = np.r_[0, np.cumsum(cl > 0)]
    i = np.arange(per_len - 1, nb)
    sma = (cs[i + 1] - cs[i + 1 - per_len]) / per_len
    ok = (cp[i + 1] - cp[i + 1 - per_len]) == per_len
    hit = ok & (cl[i] >= sma)
    return int(bounds[i + 1][np.argmax(hit)]) if hit.any() else end


def n3_draws(recs, k, S, rng):
    """N3 (info): the hold rule with SMA period p in 5..60 and bar offset o in 0..59 min on the same touched set; returns {per: [pp a month per draw]}."""
    out = {p: [] for p in L.PER}
    for _ in range(DRAWS):
        per_len = int(rng.integers(5, 61))
        off = int(rng.integers(0, 60)) * K.MIN
        s = {p: 0.0 for p in L.PER}
        for r in recs:
            dec = h1_dec(r, k, per_len, off)
            if r["ts"][S] is not None:
                dec = min(dec, r["ts"][S])
            s[r["per"]] += pnl(r, k, dec)
        for p in L.PER:
            out[p].append(s[p] / L.MONTHS[p])
    return out


def reading(recs, hor, k, S, rng):
    sel = [(r, arm_decisions(r, k, S)) for r in recs]
    sel = [(r, d) for r, d in sel if d is not None]
    res = dict(hor=hor, k=k, S=S, n={p: sum(1 for r, _ in sel if r["per"] == p) for p in L.PER}, arms={}, pair={}, null={})
    P = {a: np.array([pnl(r, k, d[a]) for r, d in sel]) for a in ARMS}
    per_of = np.array([r["per"] for r, _ in sel])
    touches = [r["k"][k]["tt"] for r, _ in sel]
    for a in ARMS:
        res["arms"][a] = {p: dict(pp=float(P[a][per_of == p].sum() / L.MONTHS[p]), n=int((per_of == p).sum())) for p in L.PER}
    for a in ("H2", "H3", "H0"):
        dif = P["H1"] - P[a]
        res["pair"][f"H1-{a}"] = {}
        for p in L.PER:
            m = per_of == p
            lo, hi = ci_pp(dif[m], [t for t, mm in zip(touches, m) if mm], p, 1045 + k * 10 + int(S))
            res["pair"][f"H1-{a}"][p] = dict(d=float(dif[m].sum() / L.MONTHS[p]), lo=lo, hi=hi)
        mo = {}
        for (r, _), v in zip(sel, dif):
            mo[r["mo"]] = mo.get(r["mo"], 0.0) + v
        co = {}
        for (r, _), v in zip(sel, dif):
            co[r["sym"]] = co.get(r["sym"], 0.0) + v
        tot = float(dif.sum())
        rg = np.random.default_rng(4545 + k)
        dr = [L._draws(day_series(p, [t for t, mm in zip(touches, per_of == p) if mm], dif[per_of == p]), rg) for p in L.PER]
        g = (dr[0] + dr[1]) / 16.0
        res["pair"][f"H1-{a}"]["pooled"] = dict(d=tot / 16.0, lo=float(np.percentile(g, 5)), hi=float(np.percentile(g, 95)), wo_best_month=(tot - max(mo.values())) / 16.0,
                                                 wo_best_coin=(tot - max(co.values())) / 16.0, months_pos=sum(1 for v in mo.values() if v >= 0), n_months=len(mo))
    chk = sum(1 for r, d in sel if h1_dec(r, k, 20, 0) == (r["k"][k]["h1"] if r["k"][k]["h1"] is not None else r["a"] + r["cap"]))
    res["h1_dec_check"] = [chk, len(sel)]
    t3 = n3t_draws([r for r, _ in sel], k, S, rng)
    res["null"]["N3t"] = {p: _band(t3[p]) for p in L.PER}
    if k == 6:
        t3b = n3_draws([r for r, _ in sel], k, S, rng)
        res["null"]["N3"] = {p: _band(t3b[p]) for p in L.PER}
    return res


def _band(x):
    x = np.asarray(x)
    return dict(p5=float(np.percentile(x, 5)), p50=float(np.percentile(x, 50)), p95=float(np.percentile(x, 95)), n=len(x))


def label(r):
    P = r["pair"]["H1-H2"]
    nt = r["null"].get("N3t", {})
    n = r["n"]
    rate = {p: n[p] * 12.0 / MON[p] for p in L.PER}
    pooled_rate = (n["2025"] + n["2026"]) * 12.0 / 15.46
    if pooled_rate < 20 or any(rate[p] < 20 for p in L.PER):
        return 1, "мало сделок", f"touched setups {n['2025']} · {n['2026']} (rate {rate['2025']:.0f} · {rate['2026']:.0f}, pooled {pooled_rate:.0f} a year)"
    h1 = {p: r["arms"]["H1"][p]["pp"] for p in L.PER}
    pos = all(P[p]["d"] > 0 for p in L.PER)
    above95 = all(h1[p] > nt[p]["p95"] for p in L.PER)
    ci1 = any(P[p]["lo"] > 0 for p in L.PER)
    rob = P["pooled"]["wo_best_month"] > 0 and P["pooled"]["wo_best_coin"] > 0
    if pos and above95 and ci1 and rob:
        return 2, "works at this definition", "H1 - H2 > 0 and H1 > N3t p95 in both years, CI > 0 in one year, holds without the best month and coin"
    if pos and ((h1["2025"] > nt["2025"]["p95"] and h1["2026"] > nt["2026"]["p50"]) or (h1["2026"] > nt["2026"]["p95"] and h1["2025"] > nt["2025"]["p50"])):
        return 4, "candidate", "H1 - H2 > 0 in both years, H1 > N3t p95 in one year and > p50 in the other"
    if all(P[p]["d"] < 0 for p in L.PER) and P["pooled"]["hi"] < 0:
        return 5, "no money at this definition", "H1 - H2 < 0 in both years, pooled upper bound below 0"
    if all(nt[p]["p5"] <= h1[p] <= nt[p]["p95"] for p in L.PER):
        return 5, "no money at this definition", "H1 inside the N3t p5-p95 band in both years"
    if any(P[p]["lo"] <= 0 <= P[p]["hi"] for p in L.PER) and (P["2025"]["d"] > 0) == (P["2026"]["d"] > 0):
        return 6, "unclear", "the intervals contain 0"
    return 6, "unclear (year split)", "one year above, one below"


def main(out):
    os.makedirs(out, exist_ok=True)
    pool = K.pool()
    rng = np.random.default_rng(1045383)
    results = []
    for hor in (24, 72):
        recs = load(pool, hor, (4, 6) if hor == 24 else (6,))
        print(f"horizon {hor} h: complete first-come windows {len(recs)}", flush=True)
        for (h, k, S) in READ:
            if h != hor:
                continue
            r = reading(recs, h, k, S, rng)
            n, txt, why = label(r)
            r["label"] = dict(n=n, text=txt + " (seen only)", why=why)
            results.append(r)
            print(f"{h} h k{k} S{S}: touched {r['n']}  H1-H2 {r['pair']['H1-H2']['2025']['d']:+.2f} / {r['pair']['H1-H2']['2026']['d']:+.2f}  -> {txt}", flush=True)
    json.dump(dict(readings=results), open(f"{out}/stage_m.json", "w"), indent=1, default=float)


if __name__ == "__main__":
    main(sys.argv[1])
