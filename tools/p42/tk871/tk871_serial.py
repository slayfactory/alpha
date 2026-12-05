#!/usr/bin/env python3
"""TK-871 part B (H13): are losses / stops serially dependent on a coin?  + static cooldown cells.  srv: /data/tk592/venv/bin/python tk871_serial.py <in csv> <out dir>

Input = kb/task/TK-866/trades_table.csv (436 trades of «База 2,5 % · плечо 5», lev 5, usd = page money). Event "loss" = usd <= 0 (non-stop losses + stops), "stop" = stop exits only.
Per coin the trades are ordered by entry; a pair = two consecutive trades of the same coin; "causal" = the earlier trade exited before the later one entered (usable by a rule).
Tests: within-coin permutation (outcomes shuffled inside each coin, per-coin counts kept, 10 000 perms): count of E-E pairs, E-E-E triples, E-E-E-E quads, total runs;
       gap buckets (exit -> next entry < 1 d / 1-3 d / > 3 d): count of E-E pairs per bucket vs the same permutation null;
       global shuffle (all 436 outcomes across coins) for the coin-character part.
Cooldown cells: N in {1,2,3} consecutive events on the coin (the Nth closes at te) -> the coin is blocked for P in {1, 3, 7 d, permanent}; trades entering inside the block are removed; the counter resets when the block starts;
       a removed trade never counts. Event-driven (exit events update the state, an entry checks it). Static: freed slots are NOT modelled.
"""
from __future__ import annotations

import csv
import datetime as dt
import math
import os
import sys

import numpy as np
import pandas as pd

GMT4 = 4 * 3_600_000
DAY = 86_400_000
NPERM = 10_000
SEED = 871
LEV_MARGIN = 500.0


def gmt4(ms):
    return dt.datetime.fromtimestamp((ms + GMT4) / 1000, dt.timezone.utc).strftime("%d.%m %H:%M")


def day_idx(ms):
    return (ms + GMT4) // DAY


def load(path):
    d = pd.read_csv(path, usecols=["i", "sym", "entry_ms", "exit_ms", "usd", "kind3", "period", "kind"])
    d = d.sort_values(["sym", "entry_ms"]).reset_index(drop=True)
    d["loss"] = (d["usd"] <= 0).astype(int)
    d["stop"] = (d["kind3"] == "stop").astype(int)
    assert ((d["kind3"] == "win") == (d["usd"] > 0)).all()
    return d


def coin_groups(d):
    return [g.index.to_numpy() for _, g in d.groupby("sym", sort=False)]


def stats_of(arrs, causal, gapb, ev_name):
    """arrs: list over coins of 0/1 arrays in entry order; causal/gapb: list over coins of arrays over pairs. -> dict of counts."""
    c = dict(pairs=0, ee2=0, e_first=0, ee3=0, e2first=0, ee4=0, e3first=0, runs=0, cpairs=0, cee2=0, ce_first=0)
    for b in range(3):
        c[f"gp{b}"] = 0
        c[f"gee{b}"] = 0
        c[f"gef{b}"] = 0
    for a, ca, gb in zip(arrs, causal, gapb):
        n = len(a)
        c["runs"] += 1 + int((a[1:] != a[:-1]).sum()) if n else 0
        if n >= 2:
            f, s = a[:-1], a[1:]
            c["pairs"] += n - 1
            c["e_first"] += int(f.sum())
            c["ee2"] += int((f & s).sum())
            m = ca
            c["cpairs"] += int(m.sum())
            c["ce_first"] += int((f & m).sum())
            c["cee2"] += int((f & s & m).sum())
            for b in range(3):
                mb = gb == b
                c[f"gp{b}"] += int(mb.sum())
                c[f"gef{b}"] += int((f & mb).sum())
                c[f"gee{b}"] += int((f & s & mb).sum())
        if n >= 3:
            x, y, z = a[:-2], a[1:-1], a[2:]
            c["e2first"] += int((x & y).sum())
            c["ee3"] += int((x & y & z).sum())
        if n >= 4:
            x, y, z, w = a[:-3], a[1:-2], a[2:-1], a[3:]
            c["e3first"] += int((x & y & z).sum())
            c["ee4"] += int((x & y & z & w).sum())
    return c


def perm_null(arrs, causal, gapb, rng, nperm, ev_name):
    """within-coin permutation: list of count dicts (as arrays)."""
    keys = None
    res = []
    for _ in range(nperm):
        sh = [rng.permutation(a) for a in arrs]
        c = stats_of(sh, causal, gapb, ev_name)
        if keys is None:
            keys = list(c)
        res.append([c[k] for k in keys])
    return keys, np.array(res)


def perm_null_fast(arrs, causal, gapb, rng, nperm):
    """vectorised within-coin permutation, only the statistics used: ee2, ee3, ee4, runs, cee2, gee0..2 (counts per perm)."""
    out = {k: np.zeros(nperm, dtype=np.int64) for k in ["ee2", "ee3", "ee4", "runs", "cee2", "gee0", "gee1", "gee2"]}
    by_n = {}
    for i, a in enumerate(arrs):
        by_n.setdefault(len(a), []).append(i)
    for n, idx in by_n.items():
        A = np.stack([arrs[i] for i in idx])                     # m x n
        m = len(idx)
        U = rng.random((nperm, m, n))
        P = np.argsort(U, axis=2)
        S = np.take_along_axis(np.broadcast_to(A, (nperm, m, n)), P, axis=2)   # nperm x m x n
        out["runs"] += (1 + (S[:, :, 1:] != S[:, :, :-1]).sum(axis=2)).sum(axis=1)
        if n >= 2:
            ee = S[:, :, :-1] & S[:, :, 1:]                      # nperm x m x (n-1)
            out["ee2"] += ee.sum(axis=(1, 2))
            C = np.stack([causal[i] for i in idx])               # m x (n-1)
            out["cee2"] += (ee & C[None]).sum(axis=(1, 2))
            G = np.stack([gapb[i] for i in idx])
            for b in range(3):
                out[f"gee{b}"] += (ee & (G == b)[None]).sum(axis=(1, 2))
        if n >= 3:
            out["ee3"] += (S[:, :, :-2] & S[:, :, 1:-1] & S[:, :, 2:]).sum(axis=(1, 2))
        if n >= 4:
            out["ee4"] += (S[:, :, :-3] & S[:, :, 1:-2] & S[:, :, 2:-1] & S[:, :, 3:]).sum(axis=(1, 2))
    return out


def global_null(d, ev, rng, nperm, groups):
    """all outcomes shuffled across the 436 trades, coin trade counts and timestamps kept: E-E pair count on the same coin."""
    n = len(d)
    ev_arr = d[ev].to_numpy()
    pos = [g for g in groups if len(g) >= 2]
    res = np.zeros(nperm, dtype=np.int64)
    flat = np.concatenate([g for g in pos]) if pos else np.array([], int)
    for k in range(nperm):
        sh = rng.permutation(ev_arr)
        t = 0
        for g in pos:
            a = sh[g]
            t += int((a[:-1] & a[1:]).sum())
        res[k] = t
    return res


def pvalue_ge(obs, null):
    return (1 + int((null >= obs).sum())) / (len(null) + 1)


def run_dependence(d, out):
    rng = np.random.default_rng(SEED)
    groups = coin_groups(d)
    arr_gaps = {}
    lines = []
    md = []
    rows = []
    for ev in ("loss", "stop"):
        arrs = [d[ev].to_numpy()[g].astype(bool) for g in groups]
        causal, gapb, gapd = [], [], []
        for g in groups:
            if len(g) >= 2:
                ex = d["exit_ms"].to_numpy()[g][:-1]
                en = d["entry_ms"].to_numpy()[g][1:]
                gap = (en - ex) / DAY
                causal.append(gap >= 0)
                gapb.append(np.where(gap < 1, 0, np.where(gap < 3, 1, 2)))
                gapd.append(gap)
            else:
                causal.append(np.array([], bool))
                gapb.append(np.array([], int))
                gapd.append(np.array([]))
        obs = stats_of(arrs, causal, gapb, ev)
        null = perm_null_fast(arrs, causal, gapb, rng, NPERM)
        base_all = d[ev].mean()
        # base rate of the "next" element of a pair (the comparable denominator)
        nxt, prv = [], []
        for a in arrs:
            if len(a) >= 2:
                nxt += list(a[1:])
                prv += list(a[:-1])
        nxt, prv = np.array(nxt), np.array(prv)
        p_next = nxt.mean()
        p_after_e = nxt[prv].mean() if prv.any() else float("nan")
        p_after_ne = nxt[~prv].mean() if (~prv).any() else float("nan")
        rows.append((ev, "all pairs", obs["pairs"], obs["e_first"], obs["ee2"], p_next, p_after_e, p_after_ne,
                     float(null["ee2"].mean()), pvalue_ge(obs["ee2"], null["ee2"])))
        # causal pairs only
        cn, cp = [], []
        for a, c in zip(arrs, causal):
            if len(a) >= 2:
                cn += list(a[1:][c]); cp += list(a[:-1][c])
        cn, cp = np.array(cn), np.array(cp)
        rows.append((ev, "causal pairs (prev exited before next entry)", obs["cpairs"], obs["ce_first"], obs["cee2"], cn.mean(), cn[cp].mean() if cp.any() else float("nan"),
                     cn[~cp].mean() if (~cp).any() else float("nan"), float(null["cee2"].mean()), pvalue_ge(obs["cee2"], null["cee2"])))
        # N = 2, 3: P(E | previous 2 / 3 were E)
        n2f, n2e = obs["e2first"], obs["ee3"]
        n3f, n3e = obs["e3first"], obs["ee4"]
        # base rate for triples' next element: share of E among positions >= 2
        t3 = np.array([x for a in arrs if len(a) >= 3 for x in a[2:]])
        t4 = np.array([x for a in arrs if len(a) >= 4 for x in a[3:]])
        rows.append((ev, "after N=2 in a row", int(len(t3)), n2f, n2e, float(t3.mean()) if len(t3) else float("nan"), n2e / n2f if n2f else float("nan"), float("nan"),
                     float(null["ee3"].mean()), pvalue_ge(n2e, null["ee3"])))
        rows.append((ev, "after N=3 in a row", int(len(t4)), n3f, n3e, float(t4.mean()) if len(t4) else float("nan"), n3e / n3f if n3f else float("nan"), float("nan"),
                     float(null["ee4"].mean()), pvalue_ge(n3e, null["ee4"])))
        # runs
        rows.append((ev, "runs (total over coins; fewer = clustered)", len(arrs), obs["runs"], obs["runs"], float("nan"), float("nan"), float("nan"), float(null["runs"].mean()),
                     (1 + int((null["runs"] <= obs["runs"]).sum())) / (NPERM + 1)))
        # gap buckets
        for b, nm in enumerate(["gap < 1 d (incl. overlap)", "gap 1-3 d", "gap > 3 d"]):
            gp, gef, gee = obs[f"gp{b}"], obs[f"gef{b}"], obs[f"gee{b}"]
            nb, pb = [], []
            for a, gb in zip(arrs, gapb):
                if len(a) >= 2:
                    m = gb == b
                    nb += list(a[1:][m]); pb += list(a[:-1][m])
            nb, pb = np.array(nb, bool), np.array(pb, bool)
            rows.append((ev, nm, gp, gef, gee, float(nb.mean()) if len(nb) else float("nan"), float(nb[pb].mean()) if pb.any() else float("nan"),
                         float(nb[~pb].mean()) if (~pb).any() else float("nan"), float(null[f"gee{b}"].mean()), pvalue_ge(gee, null[f"gee{b}"])))
        # global shuffle (coin character + serial)
        gnull = global_null(d, ev, rng, 2000, groups)
        gobs = obs["ee2"]
        rows.append((ev, "global shuffle (coin character incl.)", obs["pairs"], obs["e_first"], gobs, float("nan"), float("nan"), float("nan"), float(gnull.mean()),
                     (1 + int((gnull >= gobs).sum())) / (len(gnull) + 1)))
    cols = ["event", "test", "n_pairs(or coins/positions)", "n_prev_E", "n_E_E(obs)", "P(E) next", "P(E|prev E)", "P(E|prev not E)", "null mean E-E", "p (one-sided, >=)"]
    df = pd.DataFrame(rows, columns=cols)
    df.to_csv(f"{out}/serial_tests.csv", index=False)
    return df


def streak_len(a):
    best = cur = 0
    for v in a:
        cur = cur + 1 if v else 0
        best = max(best, cur)
    return best


def coin_table(d, out):
    rows = []
    for sym, g in d.groupby("sym", sort=False):
        g = g.sort_values("entry_ms")
        rows.append(dict(coin=sym, n=len(g), wins=int((g["usd"] > 0).sum()), losses=int(((g["usd"] <= 0) & (g["stop"] == 0)).sum()), stops=int(g["stop"].sum()),
                         sum_usd=float(g["usd"].sum()), A1=int((g["period"] == "A1").sum()), A2=int((g["period"] == "A2").sum()),
                         longest_loss_streak=streak_len(g["loss"].to_numpy()), longest_stop_streak=streak_len(g["stop"].to_numpy()),
                         first=gmt4(g["entry_ms"].iloc[0]), last=gmt4(g["entry_ms"].iloc[-1])))
    df = pd.DataFrame(rows).sort_values("sum_usd")
    df.to_csv(f"{out}/coins_serial.csv", index=False)
    return df


def simulate(d, ev, N, P_ms):
    """-> boolean array removed (aligned to d), by an event-driven pass over entries / exits sorted by time."""
    ev_arr = d[ev].to_numpy()
    ent, ext = d["entry_ms"].to_numpy(), d["exit_ms"].to_numpy()
    sym = d["sym"].to_numpy()
    events = []
    for i in range(len(d)):
        events.append((ent[i], 1, i))        # entry
        events.append((ext[i], 0, i))        # exit (before an entry at the same ms)
    events.sort()
    removed = np.zeros(len(d), bool)
    streak, blocked = {}, {}
    for t, kind, i in events:
        s = sym[i]
        if kind == 1:
            if t < blocked.get(s, -1):
                removed[i] = True
        else:
            if removed[i]:
                continue
            if ev_arr[i]:
                streak[s] = streak.get(s, 0) + 1
                if streak[s] >= N:
                    blocked[s] = t + P_ms if P_ms is not None else 1 << 62
                    streak[s] = 0
            else:
                streak[s] = 0
    return removed


def metrics(daily):
    x = np.asarray(daily, float)
    sd = x.std(ddof=1)
    sh = float(x.mean() / sd * math.sqrt(365)) if sd > 0 else 0.0
    cum = np.cumsum(x)
    eq = np.concatenate([[0.0], cum])
    dd = float(np.max(np.maximum.accumulate(eq) - eq))
    peak, since, longest = -1e18, 0, 0
    for v in cum:
        if v > peak:
            peak, since = v, 0
        else:
            since += 1
        longest = max(longest, since)
    return sh, dd, longest


def daily_series(d, mask_keep, d0):
    n = int(day_idx(d["exit_ms"].max())) - d0 + 1
    x = np.zeros(n)
    sel = d[mask_keep]
    for e, u in zip(sel["exit_ms"].to_numpy(), sel["usd"].to_numpy()):
        x[int(day_idx(e)) - d0] += u
    return x


def cooldown(d, out):
    d0 = int(day_idx(dt.datetime(2026, 1, 1, tzinfo=dt.timezone.utc).timestamp() * 1000 - GMT4 + GMT4))
    base_keep = np.ones(len(d), bool)
    bsh, bdd, blong = metrics(daily_series(d, base_keep, d0))
    rows = []
    removed_sets = {}
    for ev in ("loss", "stop"):
        for N in (1, 2, 3):
            for P_nm, P_ms in (("1d", DAY), ("3d", 3 * DAY), ("7d", 7 * DAY), ("perm", None)):
                rem = simulate(d, ev, N, P_ms)
                r = d[rem]
                sh, dd, lg = metrics(daily_series(d, ~rem, d0))
                a1 = r[r["period"] == "A1"]["usd"]
                a2 = r[r["period"] == "A2"]["usd"]
                f = r[r["period"] == "F"]["usd"]
                gain = -r["usd"]
                best = float(gain.max()) if len(r) else 0.0
                rows.append(dict(event=ev, N=N, pause=P_nm, removed=len(r), rem_wins=int((r["usd"] > 0).sum()), rem_losses=int(((r["usd"] <= 0) & (r["stop"] == 0)).sum()), rem_stops=int(r["stop"].sum()),
                                 rem_sum=float(r["usd"].sum()), delta=float(-r["usd"].sum()), dA1=float(-a1.sum()), dA2=float(-a2.sum()), dF=float(-f.sum()),
                                 nA1=len(a1), nA2=len(a2), delta_wo_best=float(-r["usd"].sum()) - best, sum_new=float(d["usd"].sum() - r["usd"].sum()),
                                 sharpe=sh, dd=dd, longest_rehigh=lg, base_sharpe=bsh, base_dd=bdd, base_rehigh=blong))
                removed_sets[(ev, N, P_nm)] = r
    df = pd.DataFrame(rows)
    df.to_csv(f"{out}/cooldown_cells.csv", index=False)
    return df, removed_sets


def coin_level(d, out):
    """coin character: Σ_coins C(k_c, 2) of E events on the same coin (any distance) vs a global shuffle of the labels (coin trade counts kept) + next-trade money by the previous outcome."""
    rng = np.random.default_rng(SEED + 1)
    groups = coin_groups(d)
    rows = []
    for ev in ("loss", "stop"):
        a = d[ev].to_numpy().astype(bool)

        def stat(x):
            return sum(int(x[g].sum()) * (int(x[g].sum()) - 1) // 2 for g in groups)
        obs = stat(a)
        null = np.array([stat(rng.permutation(a)) for _ in range(5000)])
        k = np.array([int(a[g].sum()) for g in groups])
        rows.append(dict(event=ev, coins=len(groups), coins_with_ge2_E=int((k >= 2).sum()), coins_with_ge3_E=int((k >= 3).sum()), pairs_same_coin=obs, null_mean=float(null.mean()),
                         p_ge=(1 + int((null >= obs).sum())) / (len(null) + 1), p_le=(1 + int((null <= obs).sum())) / (len(null) + 1)))
    pd.DataFrame(rows).to_csv(f"{out}/coin_level.csv", index=False)
    # next trade money by the previous outcome on the same coin
    nm = []
    for g in groups:
        if len(g) < 2:
            continue
        for i in range(len(g) - 1):
            p, q = d.iloc[g[i]], d.iloc[g[i + 1]]
            nm.append(dict(prev="stop" if p["stop"] else ("loss" if p["usd"] <= 0 else "win"), next_usd=q["usd"], next_win=int(q["usd"] > 0), next_stop=int(q["stop"]), period=q["period"],
                           causal=int(q["entry_ms"] >= p["exit_ms"])))
    nd = pd.DataFrame(nm)
    res = []
    for pv in ("win", "loss", "stop", "any"):
        for per in ("all", "A1", "A2"):
            x = nd[(nd["prev"] == pv) if pv != "any" else slice(None)]
            x = x[(x["period"] == per) if per != "all" else slice(None)] if False else x
            if per != "all":
                x = x[x["period"] == per]
            res.append(dict(prev=pv, period=per, n=len(x), win_rate=float(x["next_win"].mean()) if len(x) else float("nan"), sum_usd=float(x["next_usd"].sum()), mean_usd=float(x["next_usd"].mean()) if len(x) else float("nan"),
                            stops=int(x["next_stop"].sum())))
    pd.DataFrame(res).to_csv(f"{out}/next_trade_money.csv", index=False)
    return pd.DataFrame(rows), pd.DataFrame(res)


def main(path, out):
    os.makedirs(out, exist_ok=True)
    d = load(path)
    print("trades", len(d), "coins", d["sym"].nunique(), "sum", d["usd"].sum())
    ct = coin_table(d, out)
    print(ct.head(5).to_string())
    dep = run_dependence(d, out)
    pd.set_option("display.width", 250)
    pd.set_option("display.max_columns", 30)
    print(dep.to_string())
    cl, nmn = coin_level(d, out)
    print(cl.to_string())
    print(nmn.to_string())
    cd, rs = cooldown(d, out)
    print(cd[["event", "N", "pause", "removed", "rem_wins", "rem_losses", "rem_stops", "delta", "dA1", "dA2", "dF", "delta_wo_best", "sharpe", "dd", "longest_rehigh"]].to_string())
    print("base", cd[["base_sharpe", "base_dd", "base_rehigh"]].iloc[0].to_dict())
    # removed trades of every cell with Δ > 0 and any with positive in both halves
    keep = cd[(cd["delta"] > 0)]
    with open(f"{out}/cooldown_removed.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["event", "N", "pause", "coin", "entry_gmt4", "usd", "kind", "period"])
        for _, r in cd.iterrows():
            rem = rs[(r["event"], int(r["N"]), r["pause"])]
            for _, t in rem.iterrows():
                w.writerow([r["event"], int(r["N"]), r["pause"], t["sym"], gmt4(int(t["entry_ms"])), f"{t['usd']:.1f}", t["kind3"], t["period"]])
    print("done")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
