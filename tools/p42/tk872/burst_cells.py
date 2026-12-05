"""TK-872 step 2: the 5 pre-registered burst cells on the 436 base trades — fired / not fired tables, A1 / A2 / F split, skip-rule Δ.
Cells (fixed in the card before P&L was read): Z 0.6 %, (W s, K) = (5,3) centre, (3,3), (10,3), (5,2), (5,5). Primary = seller-aggressor prints;
secondary (not a cell of the rule, +5 looks) = all prints. Rule direction fixed: SKIP the not-fired trades (quiet approach). P&L in $ at lev 5 (2 500 $ position) = page `pnl` x 5.
Usage: burst_cells.py <index.json> <feat.csv> <out.md>
"""
import datetime as dt
import json
import sys

import numpy as np
import pandas as pd

CELLS = [("c0", 5, 3), ("c1", 3, 3), ("c2", 10, 3), ("c3", 5, 2), ("c4", 5, 5)]
MARGIN, LEV = 500.0, 5
A1_END = dt.date(2026, 6, 30)
A2_END = dt.date(2026, 11, 24)
rng = np.random.default_rng(872)


def load(idx, feat):
    d = json.load(open(idx))
    tr = pd.DataFrame(d["trades"], columns=d["cols"])
    f = pd.read_csv(feat)
    tr = tr.merge(f.drop(columns=["sym", "entry_ms"]), on="i", how="left")
    tr["usd"] = tr.pnl * LEV
    tr["ed"] = pd.to_datetime(tr.entry_ms, unit="ms").dt.date
    tr["xd"] = pd.to_datetime(tr.exit_ms, unit="ms").dt.date
    tr["grp"] = np.where(tr.ed <= A1_END, "A1", np.where(tr.ed <= A2_END, "A2", "F"))
    return tr


def pace(tr, flavor, W, Z=0.6):
    n = tr[f"{'ns' if flavor == 'sell' else 'na'}_W{W}_Z{Z}"]
    rate = tr["rate_sell" if flavor == "sell" else "rate_all"]
    return n / (W * rate)


def eq_stats(x):
    """x: trades (usd, xd) -> sum, sharpe (UTC exit days, calendar days incl. zero, sqrt 365), max DD $, % margin, days between new highs (longest, mean, p90)."""
    if len(x) == 0:
        return dict(n=0, s=0.0, sh=np.nan, dd=0.0, ddp=0.0, lg=0, mn=np.nan, p90=np.nan)
    days = pd.date_range(dt.date(2026, 1, 1), dt.date(2026, 11, 24), freq="D")
    daily = x.groupby("xd").usd.sum().reindex(days.date, fill_value=0.0).to_numpy()
    sh = daily.mean() / daily.std(ddof=1) * np.sqrt(365) if daily.std(ddof=1) > 0 else np.nan
    cum = np.cumsum(daily)
    hi = np.maximum.accumulate(np.maximum(cum, 0))
    dd = float((hi - cum).max())
    newhi = np.flatnonzero(cum >= hi) if len(cum) else []
    # days between new highs of the daily cumulative curve (from 0): gaps between successive days on which cum reaches a new maximum
    run = np.maximum.accumulate(cum)
    ev = [0] + [i + 1 for i in range(len(cum)) if cum[i] > (run[i - 1] if i else 0)]
    ev.append(len(cum))
    gaps = np.diff(ev)
    return dict(n=len(x), s=float(x.usd.sum()), sh=float(sh), dd=dd, ddp=dd / MARGIN * 100, lg=int(gaps.max()), mn=float(gaps.mean()), p90=float(np.percentile(gaps, 90)))


def grp_row(x):
    w, l, s = x[x.usd > 0], x[x.usd <= 0], x[x.kind == "stop"]
    f = lambda g: f"{len(g)}·{g.usd.mean():+.2f}" if len(g) else "0"
    best = x.usd.sum() - x.usd.max() if len(x) else 0.0
    return f"{len(x)} | {x.usd.sum():+.1f} | {f(w)} | {f(l)} | {len(s)}·{s.usd.sum():+.1f} | {best:+.1f}"


def boot_delta(x, mask_skip, nb=5000):
    """day-block bootstrap (block ceil(n^(1/3)) days) of Δ = -Σ$ of skipped trades; days = UTC entry days of the sample."""
    days = pd.date_range(dt.date(2026, 1, 1), dt.date(2026, 11, 24), freq="D").date
    per = (-x[mask_skip].groupby("ed").usd.sum()).reindex(days, fill_value=0.0).to_numpy()
    n = len(per)
    b = int(np.ceil(n ** (1 / 3)))
    out = np.empty(nb)
    for k in range(nb):
        st = rng.integers(0, n, size=int(np.ceil(n / b)))
        idx = (st[:, None] + np.arange(b)[None, :]) % n
        out[k] = per[idx.ravel()[:n]].sum()
    return np.percentile(out, [2.5, 97.5])


def auc(a, b):
    """P(a > b) over pairs (Mann-Whitney), a / b arrays."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    if len(a) == 0 or len(b) == 0:
        return np.nan
    r = pd.Series(np.concatenate([a, b])).rank().to_numpy()
    return (r[: len(a)].sum() - len(a) * (len(a) + 1) / 2) / (len(a) * len(b))


def main():
    tr = load(sys.argv[1], sys.argv[2])
    out = []
    P = out.append
    nt = tr[tr.tape == 1].copy()
    P(f"# TK-872 burst static — {len(tr)} trades, tape for {len(nt)}; no tape: {list(tr[tr.tape != 1].i)}")
    P(f"median 24 h coverage {nt.cov_h.median():.1f} h; base Σ (tape set) {nt.usd.sum():+.2f} $, all {tr.usd.sum():+.2f} $\n")
    P("Groups: A1 = entries 01.01–30.06, A2 = 01.07–24.11, F = 25.11–05.12 (forward, report only).\n")
    base = {g: nt[nt.grp == g] for g in ("A1", "A2", "F")}
    base["ALL"] = nt
    base_ab = nt[nt.grp != "F"]
    P("## Base (tape set)\n\n| group | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |\n|---|---|---|---|---|---|---|")
    for g in ("ALL", "A1", "A2", "F"):
        P(f"| {g} | {grp_row(base[g])} |")
    bs = eq_stats(base_ab)
    P(f"\nA1+A2 base: n {bs['n']}, Σ {bs['s']:+.1f} $, Sharpe {bs['sh']:.2f}, max DD {bs['dd']:.1f} $ ({bs['ddp']:.1f} % of 500), days between highs longest {bs['lg']} / mean {bs['mn']:.1f} / p90 {bs['p90']:.0f}\n")
    for flavor in ("sell", "all"):
        P(f"\n# Flavor: {'SELLER-AGGRESSOR prints (primary)' if flavor == 'sell' else 'ALL prints (secondary, extra 5 looks)'}\n")
        for name, W, K in CELLS:
            nt["pace"] = pace(nt, flavor, W)
            nt["fired"] = nt.pace >= K
            P(f"## {flavor} {name}: W {W} s, K {K}, Z 0.6 %\n")
            P("| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |\n|---|---|---|---|---|---|---|---|")
            for g in ("ALL", "A1", "A2", "F"):
                x = nt if g == "ALL" else nt[nt.grp == g]
                for lab, m in (("fired", x.fired), ("not fired", ~x.fired)):
                    P(f"| {g} | {lab} | {grp_row(x[m])} |")
            P("")
            rows = []
            for g in ("A1", "A2", "ALL"):
                x = nt if g == "ALL" else nt[nt.grp == g]
                if g == "ALL":
                    x = nt[nt.grp != "F"]
                sk = x[~x.fired]
                d = -sk.usd.sum()
                d_nw = d + (sk.usd.min() if len(sk) else 0.0)
                rows.append((g, len(sk), d, d_nw, (-x[x.fired].usd.sum())))
            lo, hi = boot_delta(nt[nt.grp != "F"], ~nt[nt.grp != "F"].fired)
            P("skip-not-fired Δ (pre-registered direction): " + "; ".join(f"{g}: skipped {n}, Δ {d:+.1f} $, w/o worst skipped {dnw:+.1f}" for g, n, d, dnw, _ in rows)
              + f"; A1+A2 day-block bootstrap Δ [{lo:+.1f}; {hi:+.1f}]")
            P("reverse (skip fired, NOT pre-registered, informational): " + "; ".join(f"{g}: Δ {r:+.1f} $" for g, _, _, _, r in rows))
            kept = nt[(nt.grp != "F") & nt.fired]
            ks = eq_stats(kept)
            P(f"kept = fired, A1+A2: n {ks['n']}, Σ {ks['s']:+.1f} $ (base {bs['s']:+.1f}), Sharpe {ks['sh']:.2f} (base {bs['sh']:.2f}), max DD {ks['dd']:.1f} $ ({ks['ddp']:.1f} %) "
              f"(base {bs['dd']:.1f}), days between highs longest {ks['lg']} / mean {ks['mn']:.1f} / p90 {ks['p90']:.0f} (base {bs['lg']} / {bs['mn']:.1f} / {bs['p90']:.0f})")
            # mechanism: fire rate by exit kind, AUC of the continuous pace
            fr = []
            for kd in ("stop", "rt", "trail"):
                x = nt[nt.kind == kd]
                fr.append(f"{kd} {len(x)}: fired {int(x.fired.sum())} ({x.fired.mean() * 100:.0f} %)" if len(x) else f"{kd} 0")
            win = nt[nt.usd > 0]
            los = nt[nt.usd <= 0]
            P("fire rate by exit: " + "; ".join(fr) + f"; winners {len(win)}: {win.fired.mean() * 100:.0f} %, non-winners {len(los)}: {los.fired.mean() * 100:.0f} %")
            P(f"AUC pace(winner > non-winner) {auc(win.pace.fillna(0), los.pace.fillna(0)):.3f}; pace(non-stop > stop) {auc(nt[nt.kind != 'stop'].pace.fillna(0), nt[nt.kind == 'stop'].pace.fillna(0)):.3f}")
            P("stop share per group (fired / not fired / all): " + "; ".join(
                f"{g} {(x[x.fired].kind == 'stop').mean() * 100:.1f} % / {(x[~x.fired].kind == 'stop').mean() * 100:.1f} % / {(x.kind == 'stop').mean() * 100:.1f} %"
                for g, x in (("A1", nt[nt.grp == "A1"]), ("A2", nt[nt.grp == "A2"]))))
            sk_all = nt[(nt.grp != 'F') & ~nt.fired]
            P(f"skipped A1+A2 by exit: " + ", ".join(f"{k} {int((sk_all.kind == k).sum())}·{sk_all[sk_all.kind == k].usd.sum():+.1f}" for k in ("stop", "rt", "trail")) + "\n")

    # appendix (descriptive, NOT a cell, +looks counted): gradient of the continuous centre pace and the buyer-aggressor side
    P("\n# Appendix — descriptive, not cells\n")
    nt["p0"] = pace(nt, "sell", 5)
    ab = nt[nt.grp != "F"].copy()
    ab["q"] = pd.qcut(ab.p0.rank(method="first"), 5, labels=False)
    P("## Quintiles of the centre pace (sell, W 5 s, Z 0.6 %), A1+A2\n")
    P("| quintile | pace range | n | Σ $ | $ per trade | stops n·Σ |\n|---|---|---|---|---|---|")
    for q in range(5):
        g = ab[ab.q == q]
        st = g[g.kind == "stop"]
        P(f"| {q + 1} | {g.p0.min():.1f}–{g.p0.max():.1f} | {len(g)} | {g.usd.sum():+.1f} | {g.usd.mean():+.2f} | {len(st)}·{st.usd.sum():+.1f} |")
    rate_buy = nt.rate_all - nt.rate_sell
    nb = nt["na_W5_Z0.6"] - nt["ns_W5_Z0.6"]
    nt["pb"] = nb / (5 * rate_buy)
    ns_, ot_ = nt[nt.kind == "stop"], nt[nt.kind != "stop"]
    P("")
    P(f"Buyer-aggressor pace (W 5 s, Z 0.6 %): AUC(non-stop > stop) {auc(ot_.pb.fillna(0), ns_.pb.fillna(0)):.3f}; AUC(winner > non-winner) {auc(nt[nt.usd > 0].pb.fillna(0), nt[nt.usd <= 0].pb.fillna(0)):.3f}; "
      f"fired at K 3: stops {int((ns_.pb >= 3).sum())} of {len(ns_)}, others {int((ot_.pb >= 3).sum())} of {len(ot_)}")
    mo = pd.to_datetime(nt.entry_ms, unit="ms").dt.strftime("%m")
    P(f"Sell c0 fire rate A1 {nt[nt.grp == 'A1'].p0.ge(3).mean() * 100:.0f} %, A2 {nt[nt.grp == 'A2'].p0.ge(3).mean() * 100:.0f} %, F {nt[nt.grp == 'F'].p0.ge(3).mean() * 100:.0f} %")
    open(sys.argv[3], "w").write("\n".join(out))
    print("\n".join(out)[:200])


if __name__ == "__main__":
    main()
