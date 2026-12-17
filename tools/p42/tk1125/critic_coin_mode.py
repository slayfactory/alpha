#!/usr/bin/env python3
"""TK-1125 turbo-critic, reading of the coin-mode count (`coin_mode.py`): read-only arithmetic on its cache (the stored D1 fills of H1, a and the window W).
No tape, no new fill, no date after 13.12.2026, nothing registered; every row is a description of seen data.

  count    <cache.npz> [jobs] [shuffles]   sections A - G (the size of the lift against two nulls, the lift opened, concentration)
  count2   <cache.npz> [jobs] [shuffles]   sections H - J (the class known before the day: its ladder, a coin-day permutation, leave-outs, months, who is in the classes)
  count3   <cache.npz>                     sections K - L (one coin-day inside the lift; the time to the exit by class)
  refills  <out-p5>                        the skipped refills (D >= 4 %, buy) of pass 5 by its group: the 847 of the coin-mode cache against the 719 of the card

  srv: PYTHONPATH=/data/tk1125/code-coin nice -n 19 /data/tk592/venv/bin/python critic_coin_mode.py count /data/tk1125/coin-mode/cache.npz 8 2000
"""
import multiprocessing as mp
import sys
import time

import numpy as np

import coin_mode as cm

SN = ("H1c", "a", "W", "seen", "P")
LS, XS = cm.LS, cm.XS
C = {}


def dsm(idx):
    """Start of the day(s) `idx` in epoch ms (array form of `coin_mode.day_start_ms`)."""
    return ((cm.STORE0 - cm.EPOCH0).days + np.asarray(idx, float)) * 86_400_000.0


def prep():
    """Per fill: the sample masks, the coin's fills earlier on the same day (intra), the trailing count before the day (prior = count - intra), per coin-day the prior at its first fill."""
    F = cm.G["F"]
    n = len(F["ti"])
    C["sm"] = np.array([cm.smask(nm, F["set"], F["day"]) for nm in SN])
    intra = np.zeros(n)
    for s_ in np.unique(F["sym"]):
        qi = np.flatnonzero(F["sym"] == s_)
        tf = F["ti"][qi]
        intra[qi] = np.searchsorted(tf, tf - cm.LAG, "right") - np.searchsorted(tf, dsm(F["day"][qi]), "left")
    C["intra"] = intra
    cd = F["cdid"]
    ucd, first, inv = np.unique(cd, return_index=True, return_inverse=True)
    C["cd_inv"], C["cd_day"] = inv, F["day"][first]
    C["prior"] = {L: cm.G["cnt"][L] - intra for L in LS}
    C["prior0"] = {L: C["prior"][L][first] for L in LS}
    C["base"] = cm.admit_sets(np.ones(n, bool))


def deltas(cols):
    """[L, X, sample, (cap 25, no cap)]: line B a fill of the row «column < X» minus the row of all fills."""
    B = cm.G["F"]["B"]
    sm, tb = C["sm"], C["base"]
    out = np.full((len(LS), len(XS), len(SN), 2), np.nan)
    for iL, L in enumerate(LS):
        c = cols[L]
        for j, X in enumerate(XS):
            al = c < X
            tk = cm.admit_sets(al)
            for k, m in enumerate(sm):
                if (tk & m).any():
                    out[iL, j, k, 0] = B[tk & m].mean() - B[tb & m].mean()
                    out[iL, j, k, 1] = B[al & m].mean() - B[m].mean()
    return out


def null_task(args):
    kind, seed = args
    F = cm.G["F"]
    n = len(F["ti"])
    rnd = np.random.default_rng(5000 + seed)
    if kind == "fill":                       # the executor's null: the column shuffled among the fills of the same date
        base_order = np.argsort(F["day"], kind="stable")
        rnd_order = np.lexsort((rnd.random(n), F["day"]))
        cols = {}
        for L in LS:
            c = np.empty(n)
            c[base_order] = cm.G["cnt"][L][rnd_order]
            cols[L] = c
    else:                                    # the coin's history before the day permuted among the coin-days with a fill of the same date; the fills of the day keep their order
        d = C["cd_day"]
        m = len(d)
        base_order = np.argsort(d, kind="stable")
        rnd_order = np.lexsort((rnd.random(m), d))
        cols = {}
        for L in LS:
            p0 = np.empty(m)
            p0[base_order] = C["prior0"][L][rnd_order]
            cols[L] = p0[C["cd_inv"]] + C["intra"]
    return deltas(cols)


def boot_delta(take_x, take_0, mask, reps=4000, seed=21):
    """90 % interval of (B a fill of row X - B a fill of the base row) over resampled dates."""
    F = cm.G["F"]
    B, day = F["B"], F["day"]
    days = np.unique(day[mask])
    pos = np.full(int(day.max()) + 1, -1)
    pos[days] = np.arange(len(days))
    def per(t):
        mm = t & mask
        return np.bincount(pos[day[mm]], weights=B[mm], minlength=len(days)), np.bincount(pos[day[mm]], minlength=len(days)).astype(float)
    sx, nx = per(take_x)
    s0, n0 = per(take_0)
    rnd = np.random.default_rng(seed)
    idx = rnd.integers(0, len(days), size=(reps, len(days)))
    d = sx[idx].sum(1) / np.maximum(nx[idx].sum(1), 1) - s0[idx].sum(1) / np.maximum(n0[idx].sum(1), 1)
    return np.percentile(d, 5), np.percentile(d, 95), float(np.mean(d > 0))


def f(x, p=2):
    return "n/a" if x is None or np.isnan(x) else f"{x:+.{p}f}"


def cell(m):
    B = cm.G["F"]["B"]
    return f"{int(m.sum())} · {f(B[m].mean()) if m.any() else 'n/a'} $ · {B[m].sum():+,.0f} $"


def count(cache, jobs, nperm):
    t0 = time.time()
    cm.setup(cache)
    prep()
    F = cm.G["F"]
    B, day, sym = F["B"], F["day"], F["sym"]
    n = len(B)
    sm = C["sm"]
    W = print
    W(f"TK-1125 turbo-critic, the coin-mode count read: cache {cache}, {n} D1 fills, line B at a 500 $ limit, the first-come cap of 25 (`coin_mode.admit_sets`). Samples: " + ", ".join(f"{nm} {int(m.sum())}" for nm, m in zip(SN, sm)) + ".")
    obs = deltas({L: cm.G["cnt"][L] for L in LS})
    obs2 = deltas({L: C["prior0"][L][C["cd_inv"]] + C["intra"] for L in LS})
    W("\n## A. The lift, observed: line B a fill of the row «count < X» minus the row of all fills (cap 25 | no cap), column = the trailing count\n")
    W("| L | X | H1c | a | W | seen (H1c + a) | P (all three) |\n|---|---|---|---|---|---|---|")
    for iL, L in enumerate(LS):
        for j, X in enumerate(XS):
            W(f"| {L} | {X} | " + " | ".join(f"{f(obs[iL, j, k, 0])} / {f(obs[iL, j, k, 1])}" for k in range(len(SN))) + " |")
    dif = [int(((cm.G['cnt'][L] < 5) != ((C['prior0'][L][C['cd_inv']] + C['intra']) < 5)).sum()) for L in LS]
    W(f"\nThe column rebuilt as «the count at the coin-day's first fill + the coin's earlier fills of the day» differs from the trailing count in the class «< 5» on {dif} fills (L = 30 / 60 / 90); its lift on P under the cap at X = 5: " + " / ".join(f(obs2[iL, 0, 4, 0]) for iL in range(3)) + " $.")
    ctx = mp.get_context("fork")
    res = {}
    with ctx.Pool(jobs) as pool:
        for kind in ("fill", "coinday"):
            res[kind] = np.array(pool.map(null_task, [(kind, s) for s in range(nperm)], chunksize=8))
    t1 = time.time()
    for kind, title, ob in (("fill", "B. Null 1 — the column shuffled among the FILLS of the same date (the executor's null; it also carries what any thinning of the list does under the cap)", obs),
                            ("coinday", "C. Null 2 — the coin's history before the day permuted among the COIN-DAYS with a fill of the same date; the order of the coin's fills inside the day stays (so only «which coin» is shuffled, the unit is the coin-day)", obs2)):
        R = res[kind]
        W(f"\n## {title}; {nperm} shuffles\n")
        W("Cell: observed lift · mean of the null · share of the shuffles at or above the observed.\n")
        W("| L | X | P, cap 25 | seen, cap 25 | W, cap 25 | P, no cap | seen, no cap | W, no cap |\n|---|---|---|---|---|---|---|---|")
        cols = [(4, 0), (3, 0), (2, 0), (4, 1), (3, 1), (2, 1)]
        for iL, L in enumerate(LS):
            for j, X in enumerate(XS):
                W(f"| {L} | {X} | " + " | ".join(f"{f(ob[iL, j, k, c])} · {f(np.nanmean(R[:, iL, j, k, c]))} · {np.mean(R[:, iL, j, k, c] >= ob[iL, j, k, c]) * 100:.1f} %" for k, c in cols) + " |")
        W("\nThe 15 rows as one family (the largest standardised lift of the 15 against the largest of each shuffle; the rows nest, the shuffle keeps that):\n")
        W("| statistic | the row with the largest standardised lift | its lift | share of shuffles whose largest row is at or above |\n|---|---|---|---|")
        for nm_, (k, c) in zip(("P, cap 25", "seen, cap 25", "W, cap 25", "P, no cap", "seen, no cap", "W, no cap"), cols):
            mu, sd = np.nanmean(R[:, :, :, k, c], axis=0), np.nanstd(R[:, :, :, k, c], axis=0)
            zo = (ob[:, :, k, c] - mu) / sd
            zs = (R[:, :, :, k, c] - mu) / sd
            a = np.unravel_index(np.nanargmax(zo), zo.shape)
            W(f"| {nm_} | L {LS[a[0]]}, X {XS[a[1]]} | {f(ob[a[0], a[1], k, c])} $ (z {zo[a]:+.2f}) | {np.mean(np.nanmax(zs.reshape(len(zs), -1), axis=1) >= zo[a]) * 100:.1f} % |")
        up3 = np.all(R[:, :, :, :3, 0] > 0, axis=3)
        ou3 = np.all(ob[:, :, :3, 0] > 0, axis=2)
        W(f"\nRows above the baseline in each of H1c, a and W under the cap: observed {int(ou3.sum())} of 15, shuffle mean {up3.sum(axis=(1, 2)).mean():.2f}, share of shuffles at or above {np.mean(up3.sum(axis=(1, 2)) >= ou3.sum()) * 100:.1f} %; X = 5 at all three lookbacks: observed {bool(ou3[:, 0].all())}, share of shuffles {np.mean(up3[:, :, 0].all(axis=1)) * 100:.1f} %.")
    W("\n## D. The lift with its 90 % interval over resampled dates (cap 25; row X minus all fills, both lists resampled together; share of resamples above zero)\n")
    W("| L | X | P | seen | H1c | a | W |\n|---|---|---|---|---|---|---|")
    for iL, L in enumerate(LS):
        for j, X in enumerate(XS):
            tk = cm.admit_sets(cm.G["cnt"][L] < X)
            cells_ = []
            for k in (4, 3, 0, 1, 2):
                lo, hi, sh = boot_delta(tk, C["base"], sm[k])
                cells_.append(f"{f(obs[iL, j, k, 0])} [{f(lo)}, {f(hi)}] {sh * 100:.0f} %")
            W(f"| {L} | {X} | " + " | ".join(cells_) + " |")
    W("\n## E. The class «count < 5» opened: the coin's history before the day (prior) and the place of the fill inside the day (no cap; n · B a fill · B sum)\n")
    W("| L | sample | taken: prior < 5, count < 5 | left out, the later fills of the day of a rarely-filled coin: prior < 5, count >= 5 | left out, an often-filled coin: prior >= 5 |\n|---|---|---|---|---|")
    for L in LS:
        c, pr = cm.G["cnt"][L], C["prior"][L]
        for k, nm in enumerate(SN):
            m = sm[k]
            W(f"| {L} | {nm} | {cell(m & (c < 5))} | {cell(m & (pr < 5) & (c >= 5))} | {cell(m & (pr >= 5))} |")
    W("\nThe two parts as rows of their own under the cap of 25 (fills · B a fill · B sum; lift a fill against all fills): «in advance» = every fill of the day of a coin with prior0 < 5 (the class is known before the day); «budget» = the coin's first 5 fills of the day whatever its history.\n")
    W("| row | H1c | a | W | seen | P |\n|---|---|---|---|---|---|")
    rows = [(f"in advance, L {L}", C["prior0"][L][C["cd_inv"]] < 5) for L in LS] + [("budget: first 5 fills of the coin-day", C["intra"] < 5), ("budget: first 2", C["intra"] < 2), ("budget: first fill", C["intra"] < 1)]
    for nm_, al in rows:
        tk = cm.admit_sets(al)
        W(f"| {nm_} | " + " | ".join(f"{cell(tk & sm[k])} · {f(B[tk & sm[k]].mean() - B[C['base'] & sm[k]].mean())}" for k in range(len(SN))) + " |")
    W("\n## F. Where the money of the row «count < 5» sits (cap 25, pooled P; shares of the row's B sum)\n")
    W("| L | fills | B sum | last quarter of the dates | best month | best date | best coin | top-10 fills | without its best 5 dates: B a fill | months with the lift a fill above zero |\n|---|---|---|---|---|---|---|---|---|---|")
    mon = cm.G["monk"][day]
    pm = sm[4]
    dP = np.unique(day[pm])
    q4 = dP[int(len(dP) * 0.75)]
    W(f"(the last quarter of the {len(dP)} dates begins at day index {int(q4)} = {cm.STORE0 + __import__('datetime').timedelta(days=int(q4))})\n")
    for L in [0] + list(LS):
        tk = (C["base"] if L == 0 else cm.admit_sets(cm.G["cnt"][L] < 5)) & pm
        s = B[tk].sum()
        bm = max(B[tk & (mon == m_)].sum() for m_ in np.unique(mon[pm]))
        ds_ = np.bincount(day[tk], weights=B[tk])
        names, inv = np.unique(sym[tk], return_inverse=True)
        cs = np.bincount(inv, weights=B[tk])
        top5 = np.argsort(ds_)[-5:]
        rest = tk & ~np.isin(day, top5)
        lift_m = [B[tk & (mon == m_)].mean() - B[C["base"] & pm & (mon == m_)].mean() for m_ in np.unique(mon[pm]) if (tk & (mon == m_)).any()]
        W(f"| {'all fills' if L == 0 else L} | {int(tk.sum())} | {s:+,.0f} $ | {B[tk & (day >= q4)].sum() / s * 100:.0f} % | {bm / s * 100:.0f} % | {ds_.max() / s * 100:.0f} % | {names[cs.argmax()]} {cs.max() / s * 100:.0f} % | {np.sort(B[tk])[-10:].sum() / s * 100:.0f} % | {f(B[rest].mean())} $ | {sum(x > 0 for x in lift_m)} of {len(lift_m)} |")
    W("\n## G. The window by halves (cap 25 of the row; the trailing 30 days of the first half lie mostly in the frame of set a, of the second half mostly in the full window)\n")
    W("| L | row | 14 – 28.11.2026 | 29.11 – 13.12.2026 | share of the trailing span of the fill inside the full-coverage window, mean (first / second half) |\n|---|---|---|---|---|")
    w = sm[2]
    d0 = cm.day_idx("2026-11-14")
    h1, h2 = w & (day < d0 + 15), w & (day >= d0 + 15)
    for L in LS:
        inside = np.minimum((F["ti"] - cm.day_start_ms(d0)) / (L * cm.DAY), 1.0)
        for nm_, al in (("all fills", np.ones(n, bool)), ("count < 5", cm.G["cnt"][L] < 5), ("count >= 5", cm.G["cnt"][L] >= 5)):
            tk = cm.admit_sets(al)
            W(f"| {L} | {nm_} | {cell(tk & h1)} | {cell(tk & h2)} | {inside[h1].mean() * 100:.0f} % / {inside[h2].mean() * 100:.0f} % |")
    W(f"\nwall: setup {t1 - t0:.0f} s incl. the two nulls ({nperm} shuffles each, {jobs} processes); total {time.time() - t0:.0f} s")


def refills(out5):
    import pass5 as p5
    import unpicked as up
    import wick_armed as wa
    N5, meta5, _, _ = p5.load5(out5)
    E0, R0 = N5["E0"], N5["R0"]
    cd = E0[:, wa.NCOL].astype(int)
    _, net0, _, D0 = wa.outcome(E0, cm.LI)
    grp = np.array([m_["grp"] for m_ in meta5])[cd]
    ok = (~np.isnan(R0[:, 0])) & (E0[:, 0] == 1) & (D0 >= cm.DMIN)
    print("skipped refills (buy, D >= 4 %) of pass 5 by group: n · net % a fill")
    for g in np.unique(grp):
        m = ok & (grp == g)
        print(f"  {g}: {int(m.sum())} · {net0[m].mean() / 100 if m.any() else float('nan'):+.3f} %")
    m = ok & np.isin(grp, ["sa", "sb"])
    print(f"  sa + sb: {int(m.sum())} · {net0[m].mean() / 100:+.3f} %;  i + sa + sb: {int((ok & np.isin(grp, ['i', 'sa', 'sb'])).sum())}")


# ---------------------------------------------------------------- the class known before the day («in advance»)
def adv_deltas(p0s):
    """[L, X, sample, (cap 25, no cap)] for the row «every fill of the day of a coin whose count before the day is under X»."""
    return deltas({L: p0s[L][C["cd_inv"]] for L in LS})


def adv_null(seed):
    rnd = np.random.default_rng(9000 + seed)
    d = C["cd_day"]
    base_order = np.argsort(d, kind="stable")
    rnd_order = np.lexsort((rnd.random(len(d)), d))
    p0s = {}
    for L in LS:
        p0 = np.empty(len(d))
        p0[base_order] = C["prior0"][L][rnd_order]
        p0s[L] = p0
    return adv_deltas(p0s)


def boot_coin(take_x, take_0, mask, reps=4000, seed=22):
    """90 % interval of the lift over resampled COINS (both lists together)."""
    F = cm.G["F"]
    B = F["B"]
    names, inv = np.unique(F["sym"], return_inverse=True)
    def per(t):
        mm = t & mask
        return np.bincount(inv[mm], weights=B[mm], minlength=len(names)), np.bincount(inv[mm], minlength=len(names)).astype(float)
    sx, nx = per(take_x)
    s0, n0 = per(take_0)
    keep = n0 > 0
    sx, nx, s0, n0 = sx[keep], nx[keep], s0[keep], n0[keep]
    rnd = np.random.default_rng(seed)
    idx = rnd.integers(0, len(n0), size=(reps, len(n0)))
    d = sx[idx].sum(1) / np.maximum(nx[idx].sum(1), 1) - s0[idx].sum(1) / np.maximum(n0[idx].sum(1), 1)
    return np.percentile(d, 5), np.percentile(d, 95), float(np.mean(d > 0))


def count2(cache, jobs, nperm):
    t0 = time.time()
    cm.setup(cache)
    prep()
    F = cm.G["F"]
    B, day, sym, net = F["B"], F["day"], F["sym"], F["net"]
    n = len(B)
    sm = C["sm"]
    W = print
    inv = C["cd_inv"]
    W("\n## H. The class known BEFORE the day («in advance»): every fill of the day of a coin whose own D1 fills in the L days before the day (at its first fill of the day) are under X\n")
    obs = adv_deltas(C["prior0"])
    ctx = mp.get_context("fork")
    with ctx.Pool(jobs) as pool:
        R = np.array(pool.map(adv_null, range(nperm), chunksize=8))
    W("Cell: fills under the cap · B a fill · B sum · lift a fill against all fills [90 % over dates] · share of the coin-day permutations (the class permuted among the coin-days with a fill of the same date) at or above the lift.\n")
    W("| L | X | H1c | a | W | seen | P | P, no cap: lift · permutation share |\n|---|---|---|---|---|---|---|---|")
    for iL, L in enumerate(LS):
        for j, X in enumerate(XS):
            tk = cm.admit_sets(C["prior0"][L][inv] < X)
            cs = []
            for k in range(len(SN)):
                lo, hi, _ = boot_delta(tk, C["base"], sm[k])
                cs.append(f"{cell(tk & sm[k])} · {f(obs[iL, j, k, 0])} [{f(lo)}, {f(hi)}] · {np.mean(R[:, iL, j, k, 0] >= obs[iL, j, k, 0]) * 100:.1f} %")
            W(f"| {L} | {X} | " + " | ".join(cs) + f" | {f(obs[iL, j, 4, 1])} · {np.mean(R[:, iL, j, 4, 1] >= obs[iL, j, 4, 1]) * 100:.1f} % |")
    W("\nThe 15 rows as one family (largest standardised lift against the largest of each permutation):\n")
    W("| statistic | row | lift | share of permutations at or above |\n|---|---|---|---|")
    for nm_, (k, c) in zip(("P, cap 25", "seen, cap 25", "W, cap 25", "H1c, cap 25", "a, cap 25", "P, no cap", "seen, no cap"), [(4, 0), (3, 0), (2, 0), (0, 0), (1, 0), (4, 1), (3, 1)]):
        mu, sd = np.nanmean(R[:, :, :, k, c], axis=0), np.nanstd(R[:, :, :, k, c], axis=0)
        zo = (obs[:, :, k, c] - mu) / sd
        zs = (R[:, :, :, k, c] - mu) / sd
        a = np.unravel_index(np.nanargmax(zo), zo.shape)
        W(f"| {nm_} | L {LS[a[0]]}, X {XS[a[1]]} | {f(obs[a[0], a[1], k, c])} $ (z {zo[a]:+.2f}; null mean {f(mu[a])}) | {np.mean(np.nanmax(zs.reshape(len(zs), -1), axis=1) >= zo[a]) * 100:.1f} % |")
    up3 = np.all(R[:, :, :, :3, 0] > 0, axis=3)
    ou3 = np.all(obs[:, :, :3, 0] > 0, axis=2)
    W(f"\nRows above the baseline in each of H1c, a and W under the cap: observed {int(ou3.sum())} of 15 ({[(LS[i], XS[j]) for i, j in zip(*np.nonzero(ou3))]}), permutation mean {up3.sum(axis=(1, 2)).mean():.2f}, share at or above {np.mean(up3.sum(axis=(1, 2)) >= ou3.sum()) * 100:.1f} %.")
    W("\n## I. The row X = 5 in advance: leave-outs, coins, months (cap 25 of the row; line B at 500 $)\n")
    mon = cm.G["monk"][day]
    pm = sm[4]
    isb = sym == "BULLAUSDT"
    W("| L | P: lift [90 % over coins] share above zero | P without BULLAUSDT: all fills B a fill · row B a fill · lift | P without the 3 worst coins of the all-fills row: lift | W without BULLAUSDT and 04.12: all fills · row | months of P with the lift above zero · months with the row's B sum above zero / all fills' | the 13 months: lift above zero · row B sum above zero |\n|---|---|---|---|---|---|---|")
    d412 = cm.day_idx("2026-12-04")
    tb = C["base"]
    names, sinv = np.unique(sym, return_inverse=True)
    csum = np.bincount(sinv[tb & pm], weights=B[tb & pm], minlength=len(names))
    w3 = np.isin(sym, names[np.argsort(csum)[:3]])
    W(f"(the 3 worst coins of the all-fills row on P: {[(str(names[i]), round(float(csum[i]))) for i in np.argsort(csum)[:3]]})\n")
    allm = np.unique(mon)
    for L in LS:
        al = C["prior0"][L][inv] < 5
        tk = cm.admit_sets(al)
        lo, hi, sh = boot_coin(tk, tb, pm)
        lift = B[tk & pm].mean() - B[tb & pm].mean()
        nb = pm & ~isb
        n3 = pm & ~w3
        wl = sm[2] & ~isb & (day != d412)
        lm = [(B[tk & pm & (mon == m_)].mean() - B[tb & pm & (mon == m_)].mean(), B[tk & pm & (mon == m_)].sum(), B[tb & pm & (mon == m_)].sum()) for m_ in np.unique(mon[pm])]
        la = [(B[tk & (mon == m_)].mean() - B[tb & (mon == m_)].mean(), B[tk & (mon == m_)].sum()) for m_ in allm]
        W(f"| {L} | {f(lift)} [{f(lo)}, {f(hi)}] {sh * 100:.0f} % | {f(B[tb & nb].mean())} · {f(B[tk & nb].mean())} · {f(B[tk & nb].mean() - B[tb & nb].mean())} | {f(B[tk & n3].mean() - B[tb & n3].mean())} | {cell(tb & wl)} · {cell(tk & wl)} | {sum(x[0] > 0 for x in lm)} of {len(lm)} · {sum(x[1] > 0 for x in lm)} / {sum(x[2] > 0 for x in lm)} | {sum(x[0] > 0 for x in la)} of {len(la)} · {sum(x[1] > 0 for x in la)} |")
    W("\nMonth by month, L = 30, X = 5 in advance (fills · B sum · B a fill | all fills):\n")
    al = C["prior0"][30][inv] < 5
    tk = cm.admit_sets(al)
    for m_ in allm:
        mm = mon == m_
        W(f"  {m_ // 12}-{m_ % 12 + 1:02d}: {cell(tk & mm)} | {cell(tb & mm)}")
    W("\nWhere the money of the row sits (P, cap 25): L · fills · B sum · last quarter (from 05.10.2026) · best month · best date · best coin · top-10 fills\n")
    for L in LS:
        tk = cm.admit_sets(C["prior0"][L][inv] < 5) & pm
        s = B[tk].sum()
        bm = max(B[tk & (mon == m_)].sum() for m_ in np.unique(mon[pm]))
        ds_ = np.bincount(day[tk], weights=B[tk])
        cs_ = np.bincount(sinv[tk], weights=B[tk], minlength=len(names))
        W(f"  {L} · {int(tk.sum())} · {s:+,.0f} $ · {B[tk & (day >= 297)].sum() / s * 100:.0f} % · {bm / s * 100:.0f} % · {ds_.max() / s * 100:.0f} % · {names[cs_.argmax()]} {cs_.max() / s * 100:.0f} % · {np.sort(B[tk])[-10:].sum() / s * 100:.0f} %")
    W("\n## J. The two classes (L = 30, the count before the day under 5 / at or above 5), no cap: who is in them and where the losses sit\n")
    W("| sample | class | coins | coin-days with a fill | fills | B a fill | B sum | wins (exit at the centre): n · B sum | fills with net <= -2 % of the limit: n · B sum | of them net <= -10 %: n · B sum | levels >= 10 %: n · B a fill | worst coin |\n|---|---|---|---|---|---|---|---|---|---|---|---|")
    p0 = C["prior0"][30][inv]
    for k, nm in enumerate(SN):
        for cn, cmask in (("< 5", p0 < 5), (">= 5", p0 >= 5), (">= 20", p0 >= 20)):
            m = sm[k] & cmask
            big, big10, deep, win = m & (net <= -2.0), m & (net <= -10.0), m & (F["D"] >= 1000), m & (F["cls"] == 1)
            nn, ii = np.unique(sym[m], return_inverse=True)
            cc = np.bincount(ii, weights=B[m])
            W(f"| {nm} | {cn} | {len(nn)} | {len(np.unique(F['cdid'][m]))} | {int(m.sum())} | {f(B[m].mean())} $ | {B[m].sum():+,.0f} $ | {int(win.sum())} · {B[win].sum():+,.0f} $ | {int(big.sum())} · {B[big].sum():+,.0f} $ | {int(big10.sum())} · {B[big10].sum():+,.0f} $ | {int(deep.sum())} · {f(B[deep].mean()) if deep.any() else 'n/a'} $ | {nn[cc.argmin()]} {cc.min():+,.0f} $ |")
    W("\nIs the class a state or a name (L = 30): of the coins with a fill in the sample, how many are in one class on every one of their fill days, and in both:\n")
    for k, nm in enumerate(SN):
        m = sm[k]
        lo_ = set(sym[m & (p0 < 5)])
        hi_ = set(sym[m & (p0 >= 5)])
        W(f"  {nm}: only under 5: {len(lo_ - hi_)} coins, only at or above 5: {len(hi_ - lo_)}, both: {len(lo_ & hi_)}")
    W("\nThe window by halves, in advance X = 5 (cap 25 of the row): L · 14 – 28.11 row | rest · 29.11 – 13.12 row | rest; share of the fills in the class (first / second half)\n")
    d0 = cm.day_idx("2026-11-14")
    w = sm[2]
    h1, h2 = w & (day < d0 + 15), w & (day >= d0 + 15)
    for L in LS:
        al = C["prior0"][L][inv] < 5
        tk, tr = cm.admit_sets(al), cm.admit_sets(~al)
        W(f"  {L} · {cell(tk & h1)} | {cell(tr & h1)} · {cell(tk & h2)} | {cell(tr & h2)}; {al[h1].mean() * 100:.0f} % / {al[h2].mean() * 100:.0f} %")
    W(f"\nwall: {time.time() - t0:.0f} s ({nperm} permutations, {jobs} processes)")


def count3(cache):
    """Sections K (the one coin-day inside the lift, leave-outs) and L (the time from the fill to the exit by class: what an order placed after a reaction could still take)."""
    import datetime
    cm.setup(cache)
    prep()
    F = cm.G["F"]
    B, day, sym, net = F["B"], F["day"], F["sym"], F["net"]
    sm, inv, tb = C["sm"], C["cd_inv"], C["base"]
    print("## K. One coin-day inside the lift: HFTUSDT (no cap unless said)")
    h=sym=="HFTUSDT"
    for d in np.unique(day[h]):
        m=h&(day==d)
        if abs(B[m].sum())>300: print(f"  HFTUSDT {cm.STORE0+datetime.timedelta(days=int(d))}: {int(m.sum())} fills, B sum {B[m].sum():+,.0f} $, first 5 of the day {B[m&(C['intra']<5)].sum():+,.0f} $, later {B[m&(C['intra']>=5)].sum():+,.0f} $; under the cap of all fills {int((m&tb).sum())} fills {B[m&tb].sum():+,.0f} $")
    isb=sym=="BULLAUSDT"
    print("| L | P without HFTUSDT: all fills B a fill · in advance X 5 B a fill · B sum · lift | P without HFTUSDT and BULLAUSDT: lift | seen without HFTUSDT: lift | the later fills of the day of a rarely-filled coin (prior < 5, count >= 5) without HFTUSDT, no cap: H1c · a · W |")
    print("|---|---|---|---|---|")
    for L in cm.LS:
        al=C["prior0"][L][inv]<5; tk=cm.admit_sets(al)
        def lift(m): return B[tk&m].mean()-B[tb&m].mean()
        p=sm[4]&~h; pb=p&~isb; s=sm[3]&~h
        c,pr=cm.G["cnt"][L],C["prior"][L]
        late=(pr<5)&(c>=5)&~h
        print(f"| {L} | {B[tb&p].mean():+.2f} · {B[tk&p].mean():+.2f} · {B[tk&p].sum():+,.0f} $ · {lift(p):+.2f} | {lift(pb):+.2f} | {lift(s):+.2f} | "+" · ".join(cell(late&sm[k]) for k in range(3))+" |")
    print("\nThe ladder in advance without HFTUSDT and BULLAUSDT, P under the cap: lift a fill at X = 5 / 10 / 20 / 30 / 50; and the B sum of the row against all fills (same leave-out)")
    pb=sm[4]&~h&~isb
    for L in cm.LS:
        out=[];sums=[]
        for X in cm.XS:
            tk=cm.admit_sets(C["prior0"][L][inv]<X)
            out.append(f"{B[tk&pb].mean()-B[tb&pb].mean():+.2f}"); sums.append(f"{B[tk&pb].sum():+,.0f}")
        print(f"  L {L}: {' / '.join(out)} $; sums {' / '.join(sums)} $ against {B[tb&pb].sum():+,.0f} $")
    print("\nThe ladder in advance as read (all coins), P under the cap: B sum of the row at X = 5 / 10 / 20 / 30 / 50 against all fills", f"{B[tb&sm[4]].sum():+,.0f} $; by sample H1c / a / W all fills {B[tb&sm[0]].sum():+,.0f} / {B[tb&sm[1]].sum():+,.0f} / {B[tb&sm[2]].sum():+,.0f} $")
    dt=(F["xt"]-F["ti"])/1000.0
    p0=C["prior0"][30][inv]
    print("## L. What a real order placed only after a reaction could still take (L = 30 classes, no cap; time from the fill to the exit print)")
    print("| sample | class | wins by the time to the exit < 1 s / 1 – 10 s / 10 – 60 s / 60 – 600 s: n · B sum | losses (not a win) by net > -2 % / -2 … -10 % / <= -10 %: n · B sum | share of the fills that are wins |")
    print("|---|---|---|---|---|")
    for k in (3,2,4):
        for cn,cmk in (("< 5",p0<5),(">= 5",p0>=5)):
            m=sm[k]&cmk; w=m&(F["cls"]==1); l=m&(F["cls"]!=1)
            a=" / ".join(f"{int((w&(dt>=lo)&(dt<hi)).sum())} · {B[w&(dt>=lo)&(dt<hi)].sum():+,.0f} $" for lo,hi in ((0,1),(1,10),(10,60),(60,1e9)))
            b=" / ".join(f"{int((l&mm).sum())} · {B[l&mm].sum():+,.0f} $" for mm in (net>-2.0,(net<=-2.0)&(net>-10.0),net<=-10.0))
            print(f"| {SN[k]} | {cn} | {a} | {b} | {w.sum()/max(m.sum(),1)*100:.0f} % |")
    print("\nCoin-days with a D1 fill of the often-filled class (count before the day >= 5, L = 30), all 367 dates:", len(np.unique(F["cdid"][p0>=5])), "of", len(np.unique(F["cdid"])), "coin-days with a fill;", int((p0>=5).sum()), "fills of", len(p0))
    RF=cm.G["RF"]; print("skipped refills in the cache:", len(RF["ti"]), "by set", [int((RF["set"]==s).sum()) for s in range(3)])


if __name__ == "__main__":
    if sys.argv[1] == "count":
        count(sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 8, int(sys.argv[4]) if len(sys.argv) > 4 else 2000)
    elif sys.argv[1] == "count2":
        count2(sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 8, int(sys.argv[4]) if len(sys.argv) > 4 else 2000)
    elif sys.argv[1] == "count3":
        count3(sys.argv[2])
    elif sys.argv[1] == "refills":
        refills(sys.argv[2])
