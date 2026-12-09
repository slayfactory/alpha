#!/usr/bin/env python3
"""TK-976 handoff 10.12 report: size-aware tape fills (stamp.py fill) — rows by size × stop × latency at Bybit VIP 3 (taker 3,5 + 3,5 bps),
monthly lines with stops and small losers as separate lines. Development rows (after the first read), receiver by PRED (A2), entry taker T − 2 s.

  python3 fillrep.py <table.npz> <pred.npz> <fill_dir> <out.md>

net bps = payment · held share + move (exit VWAP vs entry VWAP) − 7. «stops» = stop exits with net < 0; «small» = other losers.
Sizes: «print» = the first print only (old size-free model, $ on 1 500); 1 500 / 10 000 $ = VWAP of the tape consumed by the order.
"""
import glob
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stamp as S  # noqa: E402
import report as RP  # noqa: E402

FEE = 7.0
ZN = ["print", "1500", "10000"]
USD = [1_500.0, 1_500.0, 10_000.0]
LN = ["0 ms", "4 ms", "250 ms"]
BUCKETS = [("ge100", 100, 1e9), ("100-200", 100, 200), ("ge200", 200, 1e9), ("50-100", 50, 100)]


def load(tp, predp, fd):
    syms, s, t, r, k, iv, _ = S.load_table(tp)
    pred = np.nan_to_num(np.load(predp)["pred"])
    R, O, E = [], [], []
    for f in sorted(glob.glob(f"{fd}/*.npz")):
        z = np.load(f)
        ok = z["ok"]
        R.append(z["row"][ok]); O.append(z["out"][ok]); E.append(z["ent"][ok])
    row = np.concatenate(R)
    out = np.concatenate(O)
    ent = np.concatenate(E)
    o = np.lexsort((syms[s[row]], t[row]))
    row, out, ent = row[o], out[o], ent[o]
    v = pred[row] / 1e4
    d = np.where(v < 0, 1, -1)
    return dict(row=row, out=out, ent=ent, v=v, d=d, t=t[row], r=r[row].astype(float), k=k[row].astype(float),
                day=(t[row] // S.D).astype(int), coin=syms[s[row]])


def net_of(X, z, si, li):
    """net bps per stamp (nan = no entry / no exit) for size z, stop si, latency li."""
    o = X["out"][:, z, si, li]
    pe = X["ent"][:, z, 0]
    ok = (X["ent"][:, z, 2] == 1) & ~np.isnan(o[:, 0])
    ratio = np.where((X["k"] > 0) & (pe > 0), X["k"] / np.where(pe > 0, pe, 1), 1.0)
    pay = -X["d"] * X["r"] / 1e4 * ratio * np.nan_to_num(o[:, 1])
    net = np.where(ok, pay + o[:, 0] - FEE, np.nan)
    return net, o, ok


def stats(X, q, net, stopped, usd_pos, d0, d1, months_all, rng):
    n = len(q)
    nt = net[q]
    usd = nt * usd_pos / 1e4
    day = X["day"][q]
    mon = np.array([RP.ym(x) for x in day])
    pm = np.array([usd[mon == m].sum() for m in months_all])
    pnl = np.zeros(d1 - d0 + 1)
    np.add.at(pnl, day - d0, usd)
    eq = np.cumsum(pnl)
    hi, last, longest = 0.0, -1, 0
    for i, x in enumerate(eq):
        if x > hi + 1e-12:
            hi, last = x, i
        longest = max(longest, i - last)
    lo, hi_ = RP.boot_ci(day, nt, rng)
    neg = nt < 0
    st = stopped[q] & neg
    sm = neg & ~st
    win = nt > 0
    rr = (nt[win].mean() / -nt[neg].mean()) if win.any() and neg.any() else float("nan")
    sh = pm.mean() / pm.std(ddof=1) * np.sqrt(12) if pm.std(ddof=1) > 0 else float("nan")
    return dict(n=n, wr=win.mean() * 100, mean=nt.mean(), lo=lo, hi=hi_, mpos=int((pm > 0).sum()), mn=len(months_all), high=longest,
                sharpe=sh, worst=nt.min(), lrow=RP.max_run(neg), srow=RP.max_run(st), negn=int(neg.sum()), stn=int(st.sum()),
                stu=usd[st].sum(), smn=int(sm.sum()), smu=usd[sm].sum(), rr=rr, sum=usd.sum(), pm=pm, mon=mon, usd=usd, st=st, sm=sm)


def main(tp, predp, fd, outp):
    X = load(tp, predp, fd)
    d0, d1 = S.aday(S.TICK0), S.aday(S.TICK1)
    months_all = sorted({RP.ym(x) for x in range(d0, d1 + 1)})
    rng = np.random.default_rng(976)
    L = ["Handoff 10.12 (owner «у нас все задержки 4 мс»): receiver by PRED, entry taker from T − 2 s consuming own-side-aggressor prints until the size "
         "(must complete before T, else skipped), resting stop vs the entry VWAP; exit = opposite-aggressor prints consumed from trigger + latency until the size; "
         "no trigger → the same from T + 60 s. Payment × share of the position open at T. Bybit VIP 3 taker 3,5 + 3,5 bps. Development rows (after the first read).\n",
         "| bucket | size | stop | latency | n | skipped entries | WR | mean net bps | day-CI | months + | Sharpe (month, ×√12) | max days to a new high | worst | "
         "max losses in a row | max stops in a row | losers n | stops n · $ | small n · $ | R:R | Σ $ | exit unfilled at + 5 s (mean) | exit incomplete |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    keep = {}
    for bn, lo, hi in BUCKETS:
        sel = (np.abs(X["v"]) >= lo) & (np.abs(X["v"]) < hi)
        for z in range(3):
            for si, sv in enumerate(S.FILL_STOPS):
                for li in range(3):
                    if bn == "50-100" and not (sv == 100 and li == 1):
                        continue
                    net, o, ok = net_of(X, z, si, li)
                    q = np.nonzero(sel & ok)[0]
                    if len(q) == 0:
                        continue
                    stopped = o[:, 2] > -1e8
                    m = stats(X, q, net, stopped, USD[z], d0, d1, months_all, rng)
                    skip = int((sel & (X["ent"][:, z, 2] == 0)).sum())
                    unf = np.nanmean(o[q, 3]) * 100
                    inc = int((o[q, 5] == 0).sum())
                    L.append(f"| {bn} | {ZN[z]} | {sv:.0f} | {LN[li]} | {m['n']} | {skip} | {m['wr']:.0f} % | {m['mean']:+.1f} | [{m['lo']:+.1f}; {m['hi']:+.1f}] | "
                             f"{m['mpos']} / {m['mn']} | {m['sharpe']:.1f} | {m['high']} | {m['worst']:+.0f} | {m['lrow']} | {m['srow']} | {m['negn']} | "
                             f"{m['stn']} · {m['stu']:+.0f} | {m['smn']} · {m['smu']:+.0f} | {m['rr']:.2f} | {m['sum']:+.0f} | {unf:.1f} % | {inc} |")
                    keep[(bn, z, si, li)] = m
    # same-stamp comparison: stamps where the 10 k$ entry completed, ≥ 100 bps, stop 100
    L.append("\n### Same stamps (10 k$ entry completed), ≥ 100 bps, stop 100: mean net bps by size × latency\n")
    L.append("| size | 0 ms | 4 ms | 250 ms |")
    L.append("|---|---|---|---|")
    sel = (np.abs(X["v"]) >= 100) & (X["ent"][:, 2, 2] == 1)
    for z in range(3):
        cells = []
        for li in range(3):
            net, _, ok = net_of(X, z, 1, li)
            q = sel & ok
            for zz in range(3):
                q &= net_of(X, zz, 1, li)[2]
            cells.append(f"{np.nanmean(net[q]):+.1f} (n {q.sum()})")
        L.append(f"| {ZN[z]} | " + " | ".join(cells) + " |")
    # monthly lines of the headline rows
    for z in (1, 2):
        for li in (1, 2):
            m = keep.get(("ge100", z, 1, li))
            if m is None:
                continue
            L.append(f"\n### Months ≥ 100 bps, stop 100, size {ZN[z]} $, {LN[li]}, Bybit VIP 3\n")
            L.append("| month | n | WR | Σ $ | stops n · $ | small n · $ |")
            L.append("|---|---|---|---|---|---|")
            for mo in months_all:
                w = m["mon"] == mo
                u = m["usd"][w]
                L.append(f"| {mo} | {w.sum()} | {np.mean(u > 0) * 100 if w.any() else 0:.0f} % | {u.sum():+.0f} | {(m['st'] & w).sum()} · {m['usd'][m['st'] & w].sum():+.0f} | "
                         f"{(m['sm'] & w).sum()} · {m['usd'][m['sm'] & w].sum():+.0f} |")
    # entry / exit duration
    L.append("\n### Fill durations ≥ 100 bps (p50 / p90 ms): entry from T − 2 s; exit at stop 100 from trigger + 4 ms\n")
    sel = np.abs(X["v"]) >= 100
    for z in range(3):
        e = X["ent"][sel & (X["ent"][:, z, 2] == 1), z, 1]
        o = X["out"][sel & (X["ent"][:, z, 2] == 1), z, 1, 1]
        x = o[(o[:, 2] > -1e8) & ~np.isnan(o[:, 4]), 4]
        L.append(f"- {ZN[z]}: entry {np.percentile(e, 50):.0f} / {np.percentile(e, 90):.0f}; exit {np.percentile(x, 50):.0f} / {np.percentile(x, 90):.0f}")
    open(outp, "w").write("\n".join(L) + "\n")
    print("ok", len(L))


if __name__ == "__main__":
    main(*sys.argv[1:5])
