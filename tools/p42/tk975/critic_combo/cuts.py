#!/usr/bin/env python3
"""Critic «level + wall» (Fable, 10.12.2026): cheap descriptive cuts of the stored 30-day-extreme rule (TK-975 fixed cell,
reviewer's bar model `critic_fable2/crit_bars.py`, var 0) — no new grid, the trades are reproduced one to one and get features.

  python3 cuts.py feat <m42|k24> <out_dir>     per-coin rows with features (2 workers)
  python3 cuts.py report <out_dir>             all tables -> stdout
  python3 cuts.py walls <out_dir>              overlap of the trades with the TK-956 wall sample (episodes.jsonl)

Known at entry (closed minutes < the touch minute m only): vol30 (std of 30 daily log returns before the entry day), rv24 (5-min realised
vol of the last 24 h), rvx = rv24 / median daily 5-min RV of the 30 days before, rng60, pre5 / pre15 / pre60 (move toward the zone),
BTC rv24 / 24-h and 60-min return in the trade direction, own-rule same-direction entries of other coins in the previous 60 min.
Hindsight (after entry): u_k = mark-to-market at the close of minute m + k (frozen at the realised gross after the exit),
b_k = distance of that close beyond the level, r_k = what a trade still earns from that close to its exit.
"""
import datetime as dt
import glob
import json
import os
import sys

import numpy as np

sys.path.insert(0, "/data/tk-975/crit3/code")
sys.path.insert(0, "/data/tk-975/code/tools/p42")
import crit_bars as CB  # noqa: E402

D = 1440
KS = (0, 1, 2, 5, 10, 15, 20, 30)
BK = (0, 1, 2, 5)
COLS = ["var", "d", "m", "kx", "kind", "g", "sp", "rk", "lq", "qe", "vol30", "rv24", "rvx", "rng60", "pre5", "pre15", "pre60", "acc5", "vb5"] + \
       [f"u{k}" for k in KS] + [f"b{k}" for k in BK] + [f"r{k}" for k in BK] + ["mae", "stopext"]
CI = {n: i for i, n in enumerate(COLS)}


def rv5(c, ok, a, b):
    """5-min realised vol (bps) from closes at a, a+5, ... <= b."""
    idx = np.arange(a, b + 1, 5)
    idx = idx[(idx >= 0) & (idx < len(c))]
    p = np.where(ok[idx] & (c[idx] > 0), c[idx], np.nan)
    r = np.diff(np.log(p))
    r = r[~np.isnan(r)]
    return float(np.sqrt((r * r).sum()) * 1e4) if len(r) >= 200 else np.nan


def feats(o, h, l, c, qv, ok, m, d, zq):
    day = m // D
    dc = []
    for k in range(day - 31, day):
        e = (k + 1) * D - 1
        if e < 0:
            dc.append(np.nan)
            continue
        seg = np.nonzero(ok[max(e - D + 1, 0):e + 1])[0]
        dc.append(c[max(e - D + 1, 0) + seg[-1]] if len(seg) else np.nan)
    r = np.diff(np.log(np.array(dc)))
    r = r[~np.isnan(r)]
    vol30 = float(r.std() * 100) if len(r) >= 25 else np.nan
    rv24 = rv5(c, ok, m - 1 - 1440, m - 1)
    dr = [rv5(c, ok, k * D - 1, (k + 1) * D - 1) for k in range(day - 30, day)]
    dr = [x for x in dr if not np.isnan(x)]
    rvx = rv24 / float(np.median(dr)) if len(dr) >= 20 and not np.isnan(rv24) and np.median(dr) > 0 else np.nan
    s = slice(max(m - 60, 0), m)
    q = ok[s]
    rng60 = float((h[s][q].max() - l[s][q].min()) / c[m - 1] * 1e4) if q.any() else np.nan
    pre = [float((zq - d * o[m - k]) / abs(zq) * 1e4) if m - k >= 0 and ok[m - k] else np.nan for k in (5, 15, 60)]
    acc5 = vb5 = np.nan
    if m - 1445 >= 0:
        w = slice(m - 1445, m)
        good = ok[w].reshape(289, 5).all(1)
        rg = (h[w].reshape(289, 5).max(1) - l[w].reshape(289, 5).min(1)) / c[w].reshape(289, 5)[:, -1]
        vv = qv[w].reshape(289, 5).sum(1)
        if good[-1] and good[:-1].sum() >= 200:
            base = np.median(rg[:-1][good[:-1]])
            acc5 = float(rg[-1] / base) if base > 0 else np.nan
            vb = vv[:-1][good[:-1]].mean()
            vb5 = float(vv[-1] / vb) if vb > 0 else np.nan
    return [vol30, rv24, rvx, rng60] + pre + [acc5, vb5]


def run_coin(args):
    src, sym, ranks, lo, hi, out = args
    dst = f"{out}/{src}-{sym}.npy"
    if os.path.exists(dst):
        return
    m0, o, h, l, c, qv, ok = (CB.load_m42 if src == "m42" else CB.load_k24)(sym)
    n = len(o)
    m_lo, m_hi = CB.aday(lo) * D - m0, (CB.aday(hi) + 1) * D - m0
    rows = []
    for d in (1, -1):
        x = h if d == 1 else -l
        lv, ag, eid = CB.levels(x, ok, 43_200, 4_320)
        evs = CB.first_touches(o, x, ok, lv, ag, eid, d, m_lo, m_hi)
        for var, cap in ((0, CB.CAP), (3, 1e9)):
            busy = -1.0
            for m, lq in evs:
                if m + CB.HOLD + 1 >= n or m < 2:
                    continue
                rk = ranks.get(CB.ym(m0 + m), 999)
                if rk > 100:
                    continue
                if not ok[m - 1:m + CB.HOLD + 1].all() or c[m + CB.HOLD] <= 0:
                    continue
                zq = lq - abs(lq) * CB.Z / 1e4
                sp = (zq - d * o[m - 1]) / abs(zq) * 1e4
                if sp > cap or m < busy:
                    continue
                qt = lq + abs(lq) * CB.TAKE / 1e4
                qe = zq + abs(zq) * CB.SLIP / 1e4
                kind, g, kx = CB.sim(o, h, l, c, m, d, qe, qt, m + 1, False)
                busy = m + CB.BUSY_MIN
                u, b, r = [], [], []
                for k in KS:
                    raw = (d * c[m + k] - qe) / abs(qe) * 1e4
                    u.append(g if kx <= m + k else raw)
                    if k in BK:
                        opened = kx > m + k
                        b.append((d * c[m + k] - lq) / abs(lq) * 1e4 if opened else np.nan)
                        r.append(g - raw if opened else np.nan)
                adv = (l if d == 1 else -h)[m + 1:kx + 1]
                mae = float((adv.min() - qe) / abs(qe) * 1e4)
                stopext = float((adv[-1] - qe) / abs(qe) * 1e4) if kind == 2 else np.nan
                rows.append([var, d, m0 + m, m0 + kx, kind, g, sp, rk, lq, qe] + feats(o, h, l, c, qv, ok, m, d, zq) + u + b + r + [mae, stopext])
    np.save(dst, np.array(rows, np.float64).reshape(-1, len(COLS)))
    print(sym, len(rows), flush=True)


def cmd_feat(src, out):
    os.makedirs(out, exist_ok=True)
    if src == "m42":
        ranks = CB.ranks_rankpit()
        lo, hi = dt.date(2025, 1, 1), dt.date(2026, 11, 24)
        have = lambda s: os.path.exists(f"/data/bars/m42/{s}.m42")  # noqa: E731
    else:
        ranks = CB.ranks_k24("/data/tk-975/crit3/out24")
        lo, hi = dt.date(2024, 1, 1), dt.date(2024, 12, 11)
        have = lambda s: True  # noqa: E731
    jobs = [(src, s, r, lo, hi, out) for s, r in sorted(ranks.items()) if min(r.values()) <= 100 and have(s)]
    import multiprocessing as mp
    with mp.Pool(2) as p:
        list(p.imap_unordered(run_coin, jobs))
    # BTC series for the regime cuts
    m0, o, h, l, c, qv, ok = (CB.load_m42 if src == "m42" else CB.load_k24)("BTCUSDT")
    np.savez_compressed(f"{out}/{src}-btc.npz", m0=m0, c=c, ok=ok)
    print("ALLDONE", flush=True)


# ---------------------------------------------------------------- report
def load(out):
    A, S, Y = [], [], []
    cut = CB.aday(dt.date(2025, 12, 13)) * D
    for src in ("k24", "m42"):
        for f in sorted(glob.glob(f"{out}/{src}-*.npy")):
            a = np.load(f)
            if len(a):
                A.append(a)
                S += [os.path.basename(f)[4:-4]] * len(a)
                Y += [2024 if src == "k24" else (2025 if mm < cut else 2026) for mm in a[:, CI["m"]]]
    return np.concatenate(A), np.array(S), np.array(Y)


def net(kind, g):
    return g - 3.5 - np.where(kind == 1, 1.4, 3.5)


def boot(day, v, B=2000, seed=975):
    ud, inv = np.unique(day, return_inverse=True)
    s, cnt = np.bincount(inv, weights=v), np.bincount(inv)
    k = np.random.default_rng(seed).integers(0, len(ud), (B, len(ud)))
    return np.quantile(s[k].sum(1) / np.maximum(cnt[k].sum(1), 1), [0.025, 0.975])


def row(label, a, q, val=None):
    n = int(q.sum())
    if n < 8:
        return f"| {label} | {n} | — | | | | | |"
    kind, g, m = a[q, CI["kind"]].astype(int), a[q, CI["g"]], a[q, CI["m"]]
    nt = net(kind, g) if val is None else val[q]
    lo, hi = boot(m // D, nt)
    st, sm = kind == 2, (kind == 3) & (nt <= 0)
    mon = np.array([CB.ym(x) for x in m])
    mp = sum(nt[mon == u].sum() > 0 for u in np.unique(mon))
    return (f"| {label} | {n} | {nt.mean():+.1f} [{lo:+.1f}; {hi:+.1f}] | {100 * (nt > 0).mean():.0f} % | {int((kind == 1).sum())} | "
            f"{int(st.sum())} · {nt[st].sum() * 0.05:+.0f} | {int(sm.sum())} · {nt[sm].sum() * 0.05:+.0f} | {mp} / {len(np.unique(mon))} |")


HDR = "| bucket | n | net bps [day-boot 95 %] | win | takes n | stops n · $ | small losses n · $ | months + |\n|---|---|---|---|---|---|---|---|"


def cut_table(P, title, a, Y, f, edges, names, known):
    P.append(f"\n### {title} — {known}\n")
    for y in (2024, 2025, 2026, 0):
        P.append(f"\n{'pooled' if y == 0 else y}\n\n{HDR}")
        qy = (Y == y) if y else np.ones(len(Y), bool)
        b = np.digitize(f, edges)
        for i, nm in enumerate(names):
            P.append(row(nm, a, qy & (b == i) & ~np.isnan(f)))


def btc_feats(out, src, m):
    z = np.load(f"{out}/{src}-btc.npz")
    m0, c, ok = int(z["m0"]), z["c"], z["ok"]
    rv, r24, r60 = [], [], []
    for mm in m.astype(np.int64):
        i = int(mm - m0)
        rv.append(rv5(c, ok, i - 1 - 1440, i - 1))
        r24.append((c[i - 1] / c[i - 1 - 1440] - 1) * 1e4 if i - 1441 >= 0 and ok[i - 1] and ok[i - 1441] else np.nan)
        r60.append((c[i - 1] / c[i - 61] - 1) * 1e4 if i - 61 >= 0 and ok[i - 1] and ok[i - 61] else np.nan)
    return np.array(rv), np.array(r24), np.array(r60)


def seq_equity(m, kx, nt, L):
    o = np.argsort(m, kind="stable")
    eq, peak, dd, free, taken, lo = 1.0, 1.0, 0.0, -1, 0, 1.0
    for i in o:
        if m[i] < free:
            continue
        taken += 1
        eq *= 1 + L * nt[i] / 1e4
        free = kx[i]
        if eq <= 0:
            return 0.0, 1.0, taken
        peak = max(peak, eq)
        dd = max(dd, 1 - eq / peak)
    return eq, dd, taken


def tick_speed(P):
    OS, SS, TAUS = [30, 50, 75, 100, 150, 200], [0, 150], [300, 900, 1800]
    j = [(o, s, t) for o in OS for s in SS for t in TAUS].index((200, 150, 1800))
    K = {k: [] for k in ("li", "d", "m60", "rank", "te", "kind", "g", "g250")}
    for f in sorted(glob.glob("/data/tk-975/v2b/ev/*.npz")):
        z = np.load(f)
        if "li" in z.files:
            for k in K:
                K[k].append(z[k])
    K = {k: np.concatenate(v) for k, v in K.items()}
    kind, g, g250 = K["kind"][:, j].astype(int), K["g"][:, j].astype(float), K["g250"][:, j].astype(float)
    base = (K["li"] == 2) & (K["rank"] <= 100) & (kind >= 1)
    day = K["te"] // 86_400_000
    P.append("\n### 2026 TICKS (stored rows, 30-day extreme, any approach speed, top-100, real prints): 60-s move before the touch — known at entry\n")
    P.append("| 60-s move toward the level, bps | side | n | net bps [day-boot 95 %] | same with a 250-ms entry | win | takes | stops |\n|---|---|---|---|---|---|---|---|")
    bi = np.digitize(K["m60"], [10, 38, 80, 150])
    for i, nm in enumerate(["≤ 10", "10–38", "38–80", "80–150", "> 150"]):
        for sn, qs in (("all", base), ("longs", base & (K["d"] == 1)), ("shorts", base & (K["d"] == -1))):
            q = qs & (bi == i)
            if q.sum() < 8:
                P.append(f"| {nm} | {sn} | {int(q.sum())} | — | | | | |")
                continue
            x, x2 = net(kind[q], g[q]), net(kind[q], g250[q])
            lo, hi = boot(day[q], x)
            P.append(f"| {nm} | {sn} | {int(q.sum())} | {x.mean():+.1f} [{lo:+.1f}; {hi:+.1f}] | {x2.mean():+.1f} | {100 * (x > 0).mean():.0f} % | "
                     f"{int((kind[q] == 1).sum())} | {int((kind[q] == 2).sum())} |")


def cmd_report(out):
    a, S, Y = load(out)
    v3 = a[:, CI["var"]] == 3
    a3, S3, Y3 = a[v3], S[v3], Y[v3]
    a, S, Y = a[~v3], S[~v3], Y[~v3]
    d, m, kx, kind, g = a[:, CI["d"]].astype(int), a[:, CI["m"]], a[:, CI["kx"]], a[:, CI["kind"]].astype(int), a[:, CI["g"]]
    nt = net(kind, g)
    P = []
    P.append("## Reconciliation with the reviewer's stored rows (var 0)\n")
    for src, yrs in (("k24", "/data/tk-975/crit3/out24"), ("m42", "/data/tk-975/crit3/out")):
        R = []
        for f in sorted(glob.glob(f"{yrs}/{src}-*.npz")):
            z = np.load(f)
            if "a" in z.files and len(z["a"]):
                R.append(z["a"])
        R = np.concatenate(R)
        for var, aa, yy in ((0, a, Y), (3, a3, Y3)):
            mine = aa[np.isin(yy, [2024] if src == "k24" else [2025, 2026])]
            Rv = R[R[:, 0] == var]
            P.append(f"- {src} var {var}: stored n {len(Rv)}, Σ gross {Rv[:, 5].sum():.1f}; mine n {len(mine)}, Σ gross {mine[:, CI['g']].sum():.1f}")
    one = np.ones(len(a), bool)
    P.append(f"\n## Base and direction\n\n{HDR}")
    for y in (2024, 2025, 2026):
        P.append(row(f"{y} all", a, Y == y))
        P.append(row(f"{y} longs", a, (Y == y) & (d == 1)))
        P.append(row(f"{y} shorts", a, (Y == y) & (d == -1)))
    P.append(row("pooled all", a, one))
    P.append(row("pooled longs", a, d == 1))
    P.append(row("pooled shorts", a, d == -1))

    q24 = Y == 2024

    def terc(f):
        return np.nanquantile(f[q24], [1 / 3, 2 / 3])

    T3 = ["low", "mid", "high"]
    P.append("\n## ACCELERATION known at entry\n")
    cut_table(P, "Speed: move toward the zone over the previous minute (bps), fixed 5 / 15 (rule cap 38)", a, Y, a[:, CI["sp"]], [5, 15],
              ["< 5", "5–15", "15–38"], "known at entry")
    cut_table(P, "Speed with NO cap (bar model understates the entry cost of fast touches): previous-minute move, fixed 38 / 80", a3, Y3,
              a3[:, CI["sp"]], [38, 80], ["≤ 38", "38–80", "> 80"], "known at entry")
    tick_speed(P)
    for nm, title in (("pre5", "Move toward the zone over the last 5 min (bps), thresholds = 2024 terciles"),
                      ("acc5", "Speed burst: range of the last 5 min / median 5-min range of the last 24 h, thresholds = 2024 terciles"),
                      ("vb5", "Volume burst: quote volume of the last 5 min / mean 5-min volume of the last 24 h, thresholds = 2024 terciles")):
        f = a[:, CI[nm]]
        e = np.nanquantile(f[Y == 2024], [1 / 3, 2 / 3])
        cut_table(P, f"{title}: {e[0]:.1f} / {e[1]:.1f}", a, Y, f, e, ["low", "mid", "high"], "known at entry")
    f = a[:, CI["acc5"]]
    cut_table(P, "Speed burst acc5, fixed 2 / 4 (the far tail)", a, Y, f, [2, 4], ["< 2", "2–4", "> 4"], "known at entry")
    P.append("\n## VOLATILITY and REGIME known at entry\n")
    for nm, title in (("vol30", "Coin 30-day volatility (daily, % per day), thresholds = 2024 terciles"),
                      ("rv24", "Coin realised vol of the last 24 h (5-min, bps), thresholds = 2024 terciles"),
                      ("rng60", "Coin range of the last 60 min (bps), thresholds = 2024 terciles"),
                      ("pre15", "Move toward the zone over the last 15 min (bps), thresholds = 2024 terciles"),
                      ("pre60", "Move toward the zone over the last 60 min (bps), thresholds = 2024 terciles")):
        f = a[:, CI[nm]]
        e = terc(f)
        cut_table(P, f"{title}: {e[0]:.1f} / {e[1]:.1f}", a, Y, f, e, T3, "known at entry")
    cut_table(P, "Coin 24-h vol vs its own 30-day norm (rvx), fixed 0,8 / 1,5", a, Y, a[:, CI["rvx"]], [0.8, 1.5],
              ["calm < 0,8", "normal", "expanded > 1,5"], "known at entry")
    brv, b24, b60 = np.zeros(len(a)), np.zeros(len(a)), np.zeros(len(a))
    for src, q in (("k24", Y == 2024), ("m42", Y != 2024)):
        brv[q], b24[q], b60[q] = btc_feats(out, src, m[q])
    e = terc(brv)
    cut_table(P, f"BTC realised vol of the last 24 h (bps), thresholds = 2024 terciles: {e[0]:.0f} / {e[1]:.0f}", a, Y, brv, e, T3,
              "known at entry")
    cut_table(P, "BTC 24-h return in the trade direction (bps), fixed −100 / +100", a, Y, d * b24, [-100, 100],
              ["BTC against < −100", "flat", "BTC with > +100"], "known at entry")
    cut_table(P, "BTC 60-min return in the trade direction (bps), fixed −30 / +30", a, Y, d * b60, [-30, 30],
              ["BTC against < −30", "flat", "BTC with > +30"], "known at entry")
    # own-rule burst count: same-direction entries of OTHER coins in the previous 60 min
    cnt = np.zeros(len(a))
    for y in (2024, 2025, 2026):
        for dd in (1, -1):
            q = np.nonzero((Y == y) & (d == dd))[0]
            ms = m[q]
            for i in q:
                cnt[i] = ((ms >= m[i] - 60) & (ms < m[i])).sum() - ((ms >= m[i] - 60) & (ms < m[i]) & (S[q] == S[i])).sum()
    cut_table(P, "Own-rule entries of other coins, same direction, previous 60 min", a, Y, cnt, [1, 3], ["0", "1–2", "≥ 3"],
              "known at entry")
    # entries of other coins in the NEXT 60 min (hindsight twin of the cut above)
    cnt2 = np.zeros(len(a))
    for y in (2024, 2025, 2026):
        for dd in (1, -1):
            q = np.nonzero((Y == y) & (d == dd))[0]
            ms = m[q]
            for i in q:
                cnt2[i] = ((ms > m[i]) & (ms <= m[i] + 60) & (S[q] != S[i])).sum()
    cut_table(P, "Own-rule entries of other coins, same direction, NEXT 60 min", a, Y, cnt2, [1, 3], ["0", "1–2", "≥ 3"], "HINDSIGHT")

    P.append("\n## Path after entry — mean mark-to-market gross bps at the close of minute m + k (exits frozen)\n")
    P.append("| set | n | " + " | ".join(f"k={k}" for k in KS) + " |\n|---|---|" + "---|" * len(KS))
    for lab, q in [(f"{y} {nm}", (Y == y) & qq) for y in (2024, 2025, 2026) for nm, qq in (("all", one), ("longs", d == 1), ("shorts", d == -1))] + \
                  [("pooled all", one), ("pooled longs", d == 1), ("pooled shorts", d == -1)]:
        P.append(f"| {lab} | {int(q.sum())} | " + " | ".join(f"{a[q, CI[f'u{k}']].mean():+.1f}" for k in KS) + " |")
    tk = kind == 1
    hold = kx - m
    P.append(f"\nTakes: n {int(tk.sum())}, minutes to the take — median {np.median(hold[tk]):.0f}, p25 {np.quantile(hold[tk], .25):.0f}, "
             f"p75 {np.quantile(hold[tk], .75):.0f}; within 5 / 10 / 15 min: {100 * (hold[tk] <= 5).mean():.0f} / "
             f"{100 * (hold[tk] <= 10).mean():.0f} / {100 * (hold[tk] <= 15).mean():.0f} %")
    st = kind == 2
    P.append(f"Stops: n {int(st.sum())}, minutes to the stop — median {np.median(hold[st]):.0f}, within 5 min {100 * (hold[st] <= 5).mean():.0f} %")

    for k in BK:
        b, r = a[:, CI[f"b{k}"]], a[:, CI[f"r{k}"]]
        # fresh entrant at that close: pays taker 3,5 in + the exit fee of the trade's exit kind
        fresh = r - 3.5 - np.where(kind == 1, 1.4, 3.5)
        P.append(f"\n### Close of minute m + {k}: distance beyond the level (bps) → FINAL net of the original trade (HINDSIGHT as a filter)"
                 f" and what a NEW entry at that close earns to the same exits (known at that close → tradable)\n")
        for y in (2024, 2025, 2026, 0):
            qy = ((Y == y) if y else one) & ~np.isnan(b)
            P.append(f"\n{'pooled' if y == 0 else y} (still open n {int(qy.sum())})\n\n| beyond the level | n | final net of the original [95 %] | "
                     f"new entry at the close: net [95 %] | win | takes | stops |\n|---|---|---|---|---|---|---|")
            bi = np.digitize(b, [-10, 0, 20, 50, 100])
            for i, nm in enumerate(["< −10 (fell back)", "−10 … 0 (in the zone)", "0 … +20", "+20 … +50", "+50 … +100", "> +100"]):
                q = qy & (bi == i)
                if q.sum() < 8:
                    P.append(f"| {nm} | {int(q.sum())} | — | — | | | |")
                    continue
                l1, h1 = boot(m[q] // D, nt[q])
                l2, h2 = boot(m[q] // D, fresh[q])
                P.append(f"| {nm} | {int(q.sum())} | {nt[q].mean():+.1f} [{l1:+.1f}; {h1:+.1f}] | {fresh[q].mean():+.1f} [{l2:+.1f}; {h2:+.1f}] | "
                         f"{100 * (fresh[q] > 0).mean():.0f} % | {int((kind[q] == 1).sum())} | {int((kind[q] == 2).sum())} |")

    P.append("\n## Leverage arithmetic (one position at a time, full equity × L, fees × L; bar fills)\n")
    P.append("| year | L | trades taken | equity × | max drawdown | same with every stop filled at the stop minute's worst print: equity × / drawdown |\n|---|---|---|---|---|---|")
    se = a[:, CI["stopext"]]
    nt_w = np.where(st, np.minimum(se, -150.0) - 7.0, nt)
    for y in (2024, 2025, 2026):
        q = Y == y
        for L in (1, 2, 3, 5, 10, 20):
            e1, d1, tk1 = seq_equity(m[q], kx[q], nt[q], L)
            e2, d2, _ = seq_equity(m[q], kx[q], nt_w[q], L)
            P.append(f"| {y} | {L} | {tk1} | ×{e1:.2f} | {100 * d1:.0f} % | ×{e2:.2f} / {100 * d2:.0f} % |")
    P.append(f"\nStop minute's worst print vs entry (bps, n {int(st.sum())}): median {np.nanmedian(se):.0f}, p10 {np.nanquantile(se[st], .1):.0f}, "
             f"p1 {np.nanquantile(se[st], .01):.0f}, worst {np.nanmin(se):.0f}; stops whose minute went beyond −200 / −300 / −400 / −650 bps: "
             + " / ".join(str(int((se[st] <= -x).sum())) for x in (200, 300, 400, 650)))
    mae = a[:, CI["mae"]]
    P.append(f"All trades, worst adverse print of the hold after the entry minute (bps): p50 {np.median(mae):.0f}, p10 {np.quantile(mae, .1):.0f}, "
             f"p1 {np.quantile(mae, .01):.0f}, worst {mae.min():.0f}")
    P.append("\n| year | mean net bps | sd per trade | Kelly L = mean / var (model: independent trades) | same at the lower edge of the mean | "
             "max open at once | worst day Σ net bps (all signals, 1 unit each) | best 10 days share of Σ |\n|---|---|---|---|---|---|---|---|")
    for y in (2024, 2025, 2026):
        q = Y == y
        x = nt[q] / 1e4
        lo, hi = boot(m[q] // D, nt[q])
        ev = sorted([(t, 1) for t in m[q]] + [(t, -1) for t in kx[q]], key=lambda z: (z[0], z[1]))
        cur = mx = 0
        for _, s in ev:
            cur += s
            mx = max(mx, cur)
        ud, inv = np.unique(m[q] // D, return_inverse=True)
        ds = np.bincount(inv, weights=nt[q])
        P.append(f"| {y} | {nt[q].mean():+.1f} | {nt[q].std():.0f} | {x.mean() / x.var():.1f} | {lo / 1e4 / x.var():.1f} | {mx} | {ds.min():+.0f} | "
                 f"{100 * np.sort(ds)[-10:].sum() / ds.sum():.0f} % |")
    np.save(f"{out}/all.npy", a)
    json.dump({"sym": S.tolist(), "year": Y.tolist()}, open(f"{out}/all.json", "w"))
    print("\n".join(P))


def cmd_walls(out):
    a, S, Y = load(out)
    v0 = a[:, CI["var"]] == 0
    a, S, Y = a[v0], S[v0], Y[v0]
    d, m, kind, g, lq = a[:, CI["d"]].astype(int), a[:, CI["m"]].astype(np.int64), a[:, CI["kind"]].astype(int), a[:, CI["g"]], np.abs(a[:, CI["lq"]]) / 1e8
    nt = net(kind, g)
    days = {}
    for ln in open("/data/tk956/walls/days.jsonl"):
        j = json.loads(ln)
        if "sym" in j:
            days[(j["sym"], j["day"])] = j
    wsyms = {k[0] for k in days}
    wd = sorted({k[1] for k in days})
    day_s = np.array([str(CB.E0 + dt.timedelta(days=int(x // D))) for x in m])
    span = (day_s >= wd[0]) & (day_s <= wd[-1])
    insym = np.array([s in wsyms for s in S])
    hit = np.array([(s, x) in days for s, x in zip(S, day_s)])
    print(f"wall sample: {len(days)} coin-days, {len(wsyms)} coins, {wd[0]} … {wd[-1]}")
    print(f"rule trades in that span: {int(span.sum())}; on coins of the wall sample: {int((span & insym).sum())}; "
          f"on a sampled coin-day: {int(hit.sum())} (with frames > 0: {sum(days[(s, x)]['frames'] > 0 for s, x in zip(S[hit], day_s[hit]))})")
    want = {}
    for i in np.nonzero(hit)[0]:
        want.setdefault(f'{{"sym": "{S[i]}", "day": "{day_s[i]}"', []).append(i)
    eps = {i: [] for i in np.nonzero(hit)[0]}
    plen = {}
    for k in want:
        plen.setdefault(len(k), set()).add(k)
    for ln in open("/data/tk956/walls/episodes.jsonl"):
        for L, ks in plen.items():
            if ln[:L] in ks:
                j = json.loads(ln)
                for i in want[ln[:L]]:
                    t0, t1 = int(m[i]) * 60_000, int(m[i] + 1) * 60_000
                    if j["ask"] != (d[i] == 1) or j["t0"] >= t1 or j["t_end"] < t0:
                        continue
                    dist = d[i] * (j["px"] - lq[i]) / lq[i] * 1e4
                    if -30 <= dist <= 30:
                        eat = j["t_eat10"] is not None and t0 <= j["t_eat10"] < t1 + 120_000
                        eps[i].append((dist, j["P"] / max(j["norm_open"], 1e-9), j["P"], eat, j["why"]))
                    break
    print("\n| trade | year | d | exit | net bps | walls on the breaking side within ±30 bps of the level during the entry minute: n | "
          "biggest ×normal | its $ | its distance to the level, bps | any eaten within 2 min |\n|---|---|---|---|---|---|---|---|---|---|")
    tab = []
    for i in sorted(eps, key=lambda z: m[z]):
        e = eps[i]
        big = max(e, key=lambda z: z[1]) if e else None
        tab.append((i, len(e), big[1] if big else 0.0, any(z[3] for z in e)))
        print(f"| {S[i]} {day_s[i]} | {Y[i]} | {d[i]:+d} | {['', 'take', 'stop', 'time'][kind[i]]} | {nt[i]:+.0f} | {len(e)} | "
              + (f"{big[1]:.1f} | {big[2]:,.0f} | {big[0]:+.0f} | {'yes' if any(z[3] for z in e) else 'no'} |" if big else "— | — | — | — |"))
    tab = np.array(tab, float)
    if len(tab):
        ii = tab[:, 0].astype(int)
        for lab, q in (("no wall ≥ 3× near the level", tab[:, 1] == 0), ("wall 3–5×", (tab[:, 2] >= 3) & (tab[:, 2] < 5)),
                       ("wall 5–10×", (tab[:, 2] >= 5) & (tab[:, 2] < 10)), ("wall ≥ 10×", tab[:, 2] >= 10),
                       ("a wall eaten within 2 min", tab[:, 3] == 1), ("wall present, none eaten", (tab[:, 1] > 0) & (tab[:, 3] == 0))):
            x = nt[ii[q]]
            print(f"- {lab}: n {int(q.sum())}" + (f", net {x.mean():+.1f} bps, takes {int((kind[ii[q]] == 1).sum())}, stops {int((kind[ii[q]] == 2).sum())}" if q.sum() else ""))


if __name__ == "__main__":
    {"feat": lambda: cmd_feat(sys.argv[2], sys.argv[3]), "report": lambda: cmd_report(sys.argv[2]), "walls": lambda: cmd_walls(sys.argv[2])}[sys.argv[1]]()
