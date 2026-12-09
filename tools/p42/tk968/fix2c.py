#!/usr/bin/env python3
"""TK-968 critic FIX 2 (rows): why the book-row stream differs (TK-930 raw diff rows within ±3 % of L vs TK-955 net changes of the ±1,5 %
mid view per ms) and how it moves blink_bids = blink cycles ÷ book rows (30 s). Per smoke setup with equal ticks.
  python3 fix2c.py <smoke dir>   (PYTHONPATH = tk954 code, tk955 code)"""
import json
import sys
from collections import Counter

import numpy as np
import park
from window import Window

sm = sys.argv[1]
z = np.load("/data/tk954/out/park.npz")
keys = z["keys"].tolist(); kw = {k: i for i, k in enumerate(keys)}
win, tau, XA = z["win"], z["tau"], z["X"]
jb = park.NAMES.index("blink_bids")
m930 = {}
for l in open("/data/tk930/run/meta.jsonl"):
    m = json.loads(l)
    if m.get("status") == "ok":
        m930[f"{m['ev']}|{m['sym']}|{m['t_in']}"] = m
m955 = {}
for l in open("/data/tk955/win/meta.jsonl"):
    m = json.loads(l)
    m955[f"{m['ev']}|{m['sym']}|{m['t']}"] = m
info = [json.loads(l) for l in open(f"{sm}/info.jsonl")]
want = sorted({f"{r['ev']}|{r['sym']}|{r['t']}" for r in info if "err" not in r} & set(kw) & set(m930) & set(m955))
park.LIQ = park.load_liq("/data/tk931/liq", {k.split("|")[1] for k in want})
tot = Counter()
for k in want:
    ma, mb = m930[k], m955[k]
    tick = float(ma["tick"])
    if abs(float(mb["tick"]) - tick) > 1e-12:
        print(k, "tick differs — skipped (see fix2b)"); continue
    t, L = int(ma["t"]), float(ma["L"])
    zf = np.load(f"/data/tk930/run/w/{ma['sym']}-{ma['t']}.npz"); za = {q: zf[q] for q in zf.files}
    zb = Window("/data/tk955/win", mb).old_format(t)
    def rl(zz):
        return list(zip(zz["u_t"].tolist(), zz["u_bid"].tolist(), np.round(zz["u_px"] / tick).astype(np.int64).tolist(), np.round(zz["u_qty"], 6).tolist()))
    A, B = rl(za), rl(zb)
    cA, cB = Counter(A), Counter(B)
    onlyA, onlyB = cA - cB, cB - cA
    keyA = Counter((a[0], a[1], a[2]) for a in A)
    # previous qty per price in the TK-930 stream (init book first)
    cur = {(True, int(round(p / tick))): q for p, q in zip(za["init_b_px"], za["init_b_q"])}
    cur.update({(False, int(round(p / tick))): q for p, q in zip(za["init_a_px"], za["init_a_q"])})
    nochg = Counter()
    for r in A:
        kq = (r[1], r[2])
        if abs(cur.get(kq, 0.0) - r[3]) < 1e-9:
            nochg[r] += 1
        cur[kq] = r[3]
    cat = Counter()
    for r, n in onlyA.items():
        far = abs(r[2] * tick / L - 1) > 0.014
        c = "outside ±1,4 % of L" if far else "no-change row" if nochg.get(r) else "same-ms repeat of the price" if keyA[(r[0], r[1], r[2])] > 1 else "other"
        cat[c] += n
    catB = Counter()
    for r, n in onlyB.items():
        far = abs(r[2] * tick / L - 1) > 0.013
        catB["view edge (≥ 1,3 % from L)" if far else "net of a same-ms burst" if keyA.get((r[0], r[1], r[2]), 0) > 1 else "other"] += n
    for c, n in cat.items():
        tot["930 " + c] += n
    for c, n in catB.items():
        tot["955 " + c] += n
    tot["930 rows"] += len(A); tot["955 rows"] += len(B)
    # blink numerator / denominator per frame τ ∈ [t, t + 60 s)
    sel = np.flatnonzero(win == kw[k]); ta = tau[sel]
    _, (tb, Xb), _ = park.compute(zb, ma, (ma["ev"], ma["sym"], int(ma["t_in"])), t - park.WIN, t + park.WIN)
    fr = (ta >= t) & (ta < t + 60_000)
    ua, ub = np.sort(za["u_t"]), np.sort(zb["u_t"])
    r30a = np.searchsorted(ua, ta[fr], "left") - np.searchsorted(ua, ta[fr] - 30_000, "left")
    r30b = np.searchsorted(ub, ta[fr], "left") - np.searchsorted(ub, ta[fr] - 30_000, "left")
    nba = XA[sel][fr, jb] * r30a; nbb = Xb[fr, jb] * r30b
    with np.errstate(all="ignore"):
        print(f"{k} {ma['day']} rows 930 {len(A)} / 955 {len(B)} | 930-only {sum(onlyA.values())}: {dict(cat)} | 955-only {sum(onlyB.values())}: {dict(catB)}")
        print(f"   frames [t, t+60 s): rows30 median 930 {np.median(r30a):.0f} / 955 {np.median(r30b):.0f} (×{np.median(r30b / r30a):.3f}) · blink cycles 30 s median "
              f"930 {np.nanmedian(nba):.1f} / 955 {np.nanmedian(nbb):.1f} (×{np.nanmedian(nbb / nba):.3f}) · blink_bids ×{np.nanmedian(Xb[fr, jb] / XA[sel][fr, jb]):.3f}")
    if k.startswith("trade|PLAYUSDT"):
        f0 = int(np.flatnonzero(fr)[len(np.flatnonzero(fr)) // 2]); T0 = int(ta[f0])
        print(f"   EXAMPLE frame τ = t + {T0 - t} ms: rows in [τ − 30 s, τ) 930 {int(((za['u_t'] >= T0 - 30000) & (za['u_t'] < T0)).sum())} / 955 {int(((zb['u_t'] >= T0 - 30000) & (zb['u_t'] < T0)).sum())}; "
              f"blink_bids 930 {XA[sel][f0, jb]:.4f} / 955 {Xb[ta[f0] == tb][0, jb] if (ta[f0] == tb).any() else float('nan'):.4f}")
        # one 930 same-ms burst at a bid price that TK-955 nets out
        bursts = [kk for kk, n in keyA.items() if n > 1 and kk[1] and T0 - 30000 <= kk[0] < T0]
        if bursts:
            kk = bursts[len(bursts) // 2]
            print("   930 rows at", kk, [r for r in A if (r[0], r[1], r[2]) == kk], "| 955 rows:", [r for r in B if (r[0], r[1], r[2]) == kk])
print("TOTAL", dict(tot))
