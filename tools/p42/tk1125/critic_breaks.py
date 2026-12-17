#!/usr/bin/env python3
"""TK-1125, the turbo-critic's read-only count on the STORED arrays of `breaks.py` (no tape, no new fills, seen data only; every cut below was made after the look: a description, not a trial).
usage: PYTHONPATH=<dir of breaks.py> python critic_breaks.py <the out dir of breaks.py>  ->  stdout (stored as kb/task/TK-1125/data/breaks/critic-reading.txt)
Sections: A the scale of a fill (the way to the target in bps), B the open profit as a share of the way, C the target moved nearer (algebra on the partial-take rows), D the exit surface target x time-out,
E the loss of the tails by the age of the position, F the breakeven stop opened (what a position back at its entry is worth; the print after the stop), G the walk-forward with the outcome of an option known only at ITS exit,
H partial takes inside the 4 ms, K what an open position is still worth by its state at a checkpoint, L the flow rule opened (checkpoint, month, top fills), M the vessels of the rows side by side."""
import sys

import numpy as np
import pandas as pd

import breaks as bk
from breaks import CK, FI, NC, NF, POS, TAIL_USD

out = sys.argv[1]
fl = pd.read_pickle(f"{out}/fills-sorted.pkl")
z = np.load(f"{out}/feat.npz")
F, TX, NT, OP, A, OK = z["F"], z["TX"], z["NT"], z["OP"], z["A"], z["OK"]
HD = pd.read_pickle(f"{out}/hold.pkl")
PZ = np.load(f"{out}/protect.npz")
n = len(fl)
base_bps = fl["net"].to_numpy()
u = base_bps * POS / 1e4
coin = fl["coin"].to_numpy().astype(int)
ep = fl["ep"].to_numpy()
t_in, t_out = fl["t_in"].to_numpy().astype(float), fl["t_out"].to_numpy().astype(float)
sd, p_in = fl["sd"].to_numpy().astype(float), fl["p_in"].to_numpy().astype(float)
tgt = HD["tgt"].to_numpy()
tdist = sd * (tgt - p_in) / p_in * 1e4                     # the way from the entry to the target, bps (before fees)
d0 = fl["d0"].to_numpy() / p_in * 1e4                      # the rung depth |centre - level|, bps
tail, win, minus = u < TAIL_USD, u > 0, u < 0
BKT = bk.bucket_of(fl["d_wick_s"].to_numpy())
month = pd.to_datetime(t_in, unit="ms").strftime("%Y-%m").to_numpy()
names_p = bk.prot_names()
PN, PC, PT = PZ["NET"], PZ["CUT"], PZ["TEX"]
mfe = PZ["MFE"]


def ud(keys, new):
    g = pd.DataFrame({"k": keys, "d": new - u}).groupby("k")["d"].sum()
    return f"{int((g > 1e-9).sum())}/{int((g < -1e-9).sum())}"


def line(lab, new):
    tl = new < TAIL_USD
    ms = pd.Series(new).groupby(month).sum()
    print(f"{lab}: $ {new.sum():.0f} (vs base {new.sum() - u.sum():+.0f}), coins up/down {ud(coin, new)}, episodes {ud(ep, new)}, tails {int(tl.sum())} ({new[tl].sum():.0f} $), wins {int((new > 0).sum())}, "
          f"months below zero {int((ms < 0).sum())} of {len(ms)}, worst month {ms.min():.0f}, best month {ms.max():.0f}")


print(f"fills {n}, base $ {u.sum():.2f}, tails {int(tail.sum())} {u[tail].sum():.0f}, wins {int(win.sum())} {u[win].sum():.0f}, minus {int(minus.sum())} {u[minus].sum():.0f}")
print("\n== A. the scale: the way from the entry to the target (bps of the entry price) and the rung depth")
print("way to the target p10/p25/p50/p75/p90:", np.percentile(tdist, [10, 25, 50, 75, 90]).round(0), "; rung depth:", np.percentile(d0, [10, 25, 50, 75, 90]).round(0), "; fills with a way <= 0:", int((tdist <= 0).sum()))
for X in (10, 30, 50, 100):
    print(f"  +{X} bps before fees is under a quarter of the way on {int((X < 0.25 * tdist).sum())} fills, under a half on {int((X < 0.5 * tdist).sum())}, the whole way or more on {int((X >= tdist).sum())}")

print("\n== B. the best open profit as a share of the way to the target (prints before the base exit)")
ok = tdist > 0
fr = np.where(ok, mfe / np.where(ok, tdist, 1.0), np.nan)
for q in (0.25, 0.5, 0.75, 0.9):
    m = minus & (fr >= q)
    w = win & (fr >= q)
    print(f"  went >= {int(q * 100)} % of the way: closed in minus {int(m.sum())} fills {u[m].sum():.0f} $ (tails {int((m & tail).sum())} {u[m & tail].sum():.0f} $; coins {len(np.unique(coin[m]))}, episodes {len(np.unique(ep[m]))}); closed in plus {int(w.sum())} {u[w].sum():.0f} $")
for b in range(4):
    m = minus & (fr >= 0.5) & (BKT == b)
    print(f"    >= 50 % then minus, {bk.BN[b]}: {int(m.sum())} fills {u[m].sum():.0f} $")

print("\n== C. the target moved nearer on the same fills (the partial-take rows doubled: the WHOLE position leaves at q of the way, a maker)")
full = {}
for j, r in enumerate(bk.PROT):
    if r[0] != "part":
        continue
    q = r[1]
    new = np.where(PC[:, j], 2.0 * PN[:, j] - base_bps, base_bps) * POS / 1e4
    full[q] = new
    line(f"  whole exit at {int(q * 100)} % of the way", new)
    for b in range(4):
        m = BKT == b
        print(f"      {bk.BN[b]}: {new[m].sum() - u[m].sum():+.0f} $, tails {int((u[m] < TAIL_USD).sum())} -> {int((new[m] < TAIL_USD).sum())}")

print("\n== D. the exit surface on the same fills: target at q of the way x time-out T (a taker at T + 4 ms); cell = $ / tails / tail $ / coins up-down against the base")
for q in (1.0, 0.5, 0.25):
    jq = None if q == 1.0 else [j for j, r in enumerate(bk.PROT) if r[0] == "part" and r[1] == q][0]
    for T in (10.0, 30.0, 60.0, 120.0, 300.0, 600.0):
        if T == 600.0:
            new = u.copy() if q == 1.0 else full[q]
        else:
            m_ = CK.index(T)
            cut = OP[:, m_].copy()
            val = np.where(cut, NT[:, m_], base_bps) * POS / 1e4
            if jq is not None:
                first = PC[:, jq] & (~cut | (PT[:, jq] <= TX[:, m_]))
                val = np.where(first, full[q], val)
            new = val
        tl = new < TAIL_USD
        print(f"  target {q:4.2f} x time-out {int(T):3d} s: $ {new.sum():7.0f} ({new.sum() - u.sum():+7.0f}), tails {int(tl.sum()):4d} {new[tl].sum():7.0f} $, coins {ud(coin, new)}, episodes {ud(ep, new)}")

print("\n== E. where the tails and the late wins stand at an age (marked as a taker at the checkpoint; every tail is a time-out)")
late_win = win & (t_out - t_in >= 60_000.0)
to_win = win & (fl["how"].to_numpy() == 2)
for T in (1.0, 3.0, 10.0, 30.0, 60.0, 120.0, 300.0):
    m_ = CK.index(T)
    o = OP[:, m_]
    mk = NT[:, m_] * POS / 1e4
    print(f"  {int(T):3d} s: open {int(o.sum())}; tails open {int((o & tail).sum())} marked {mk[o & tail].sum():.0f} $ (final {u[o & tail].sum():.0f}); wins still open {int((o & win).sum())} marked {mk[o & win].sum():.0f} $ (final {u[o & win].sum():.0f}); "
          f"all open: marked {mk[o].sum():.0f} $, final {u[o].sum():.0f} $, the hold from here {u[o].sum() - mk[o].sum():+.0f} $, coins up/down for holding on {ud(coin, np.where(o, mk, u)).split('/')[1]}/{ud(coin, np.where(o, mk, u)).split('/')[0]}")

print("\n== F. the breakeven stop opened")
for j, r in enumerate(bk.PROT):
    if r[0] not in ("be", "trail"):
        continue
    c = PC[:, j]
    new = np.where(c, PN[:, j], base_bps) * POS / 1e4
    left = u[c].sum() - new[c].sum()
    pos_exit = c & (PN[:, j] > 0)
    print(f"  {'breakeven' if r[0] == 'be' else 'trail ' + str(int(r[2] * 100)) + ' % back'} after +{r[1]} bps: stopped wins keep {new[c & win].sum():.0f} of {u[c & win].sum():.0f} $; cut {int(c.sum())} fills (wins {int((c & win).sum())}, tails {int((c & tail).sum())}, small minus {int((c & minus & ~tail).sum())}); the cut fills were worth {u[c].sum():.0f} $ under the base and {new[c].sum():.0f} $ stopped: "
          f"given up {left:.0f} $ = {left / max(c.sum(), 1):.2f} $ a stopped position; exit print back above breakeven on {int(pos_exit.sum())} of them; cut within 1 s of the fill {int((c & (PT[:, j] - t_in <= 1000)).sum())}, 1-10 s {int((c & (PT[:, j] - t_in > 1000) & (PT[:, j] - t_in <= 10000)).sum())}, later {int((c & (PT[:, j] - t_in > 10000)).sum())}")
    for a_, b_, lab in ((0, 1000, "stopped within 1 s"), (1000, 10000, "1-10 s"), (10000, 60000, "10-60 s"), (60000, 1e12, "after 60 s")):
        m = c & (PT[:, j] - t_in > a_) & (PT[:, j] - t_in <= b_)
        if m.any():
            print(f"      {lab}: {int(m.sum())} fills, given up {u[m].sum() - new[m].sum():.0f} $ ({(u[m].sum() - new[m].sum()) / m.sum():.2f} $ each), tails among them {int((m & tail).sum())}, wins {int((m & win).sum())}")
# a breakeven stop armed only after half of the way (per fill the smallest X of the grid that is >= half of its way)
be_rows = [(j, r[1]) for j, r in enumerate(bk.PROT) if r[0] == "be"]
new = u.copy()
used = np.zeros(n, bool)
for j, X in be_rows:
    m = ~used & (X >= 0.5 * tdist) & (tdist > 0)
    new[m] = np.where(PC[m, j], PN[m, j], base_bps[m]) * POS / 1e4
    used |= m
line(f"  breakeven stop armed after >= half of the fill's own way (grid 10..100 bps; {int(used.sum())} fills have such an X, the others keep the base)", new)
cutm = used & (new != u)
print(f"      it stops {int(cutm.sum())}: wins {int((cutm & win).sum())} ({(new - u)[cutm & win].sum():.0f} $), tails {int((cutm & tail).sum())} ({(new - u)[cutm & tail].sum():+.0f} $)")


def walk_forward(NR, know, nmin=bk.NMIN, margin=0.0):
    """breaks.walk_forward with the time a fill's outcomes are KNOWN given per fill (`know`), instead of the base exit."""
    K1 = NR.shape[1]
    chosen = np.zeros(n, int)
    for c in np.unique(coin):
        ix = np.nonzero(coin == c)[0]
        order = ix[np.argsort(know[ix], kind="stable")]
        cs = np.vstack([np.zeros(K1), np.cumsum(NR[order], axis=0)])
        to = know[order]
        for i in ix:
            k = int(np.searchsorted(to, t_in[i], side="right"))
            if k < nmin:
                continue
            sc = cs[k]
            j = int(np.argmax(sc))
            if j != 0 and sc[j] - sc[0] >= margin and sc[j] > sc[0]:
                chosen[i] = j
    return chosen, NR[np.arange(n), chosen]


print("\n== G. the walk-forward with every outcome known only when it happened")
fam = bk.rule_family()
tc50 = fl["tc50"].to_numpy()
tc50 = np.where(np.isfinite(tc50), tc50, 600_000.0)
cols = [u]
grp = ["hold"]
nm = ["hold"]
for name, g, fn in fam:
    nb, _ = bk.rule_net(fn(F, A, tc50) & OK[:, None], OP, NT, base_bps)
    cols.append(nb * POS / 1e4)
    grp.append(g)
    nm.append(name)
cols.append(HD["usd_nt"].to_numpy())
grp.append("nolimit")
nm.append("no time-out")
for j, name in enumerate(names_p):
    cols.append(np.where(PC[:, j], PN[:, j], base_bps) * POS / 1e4)
    grp.append("protect")
    nm.append(name)
NR = np.column_stack(cols)
grp = np.array(grp)
t_nt = HD["t_exit_nt"].to_numpy().astype(float)
late = t_nt > t_out
print(f"  no time-out outcomes that the executor's walk-forward treats as known at the base exit although the position is still open: {int(late.sum())} fills; known later by p50 {np.percentile((t_nt - t_out)[late] / 1000, 50):.0f} s, p90 {np.percentile((t_nt - t_out)[late] / 1000, 90):.0f} s, "
      f"max {((t_nt - t_out)[late] / 86400e3).max():.1f} days")
ix_all = np.arange(len(grp))
sets = {"everything (24 + no time-out + 13), known at the base exit (as run)": (ix_all, t_out), "everything, the fill enters the history when its no-time-out exit is over": (ix_all, np.maximum(t_out, t_nt)),
        "everything without the no-time-out option (37 options), known at the base exit": (ix_all[grp != "nolimit"], t_out),
        "hold vs no time-out, as run": (ix_all[(grp == "hold") | (grp == "nolimit")], t_out), "hold vs no time-out, known when over": (ix_all[(grp == "hold") | (grp == "nolimit")], np.maximum(t_out, t_nt))}
for lab, (cc, know) in sets.items():
    for mg in (0.0, 100.0):
        ch, uu = walk_forward(NR[:, cc], know, margin=mg)
        g = grp[cc][ch]
        by = "; ".join(f"{k} {int((g == k).sum())} fills {(uu - u)[g == k].sum():+.0f} $" for k in ("clock", "nolimit", "protect") if (g == k).any())
        sig = ~np.isin(g, ("hold", "clock", "nolimit", "protect"))
        print(f"  {lab}, margin {int(mg)}: $ {uu.sum():.0f} ({uu.sum() - u.sum():+.0f}), coins {ud(coin, uu)}, episodes {ud(ep, uu)}; chosen: {by}; signal rules {int(sig.sum())} fills {(uu - u)[sig].sum():+.0f} $")
        if mg == 0.0 and "when its no-time-out exit is over" in lab:
            dc = pd.Series(uu - u).groupby(fl["sym"].to_numpy()).sum().sort_values(ascending=False)
            de = pd.Series(uu - u).groupby(ep).sum().sort_values(ascending=False)
            print(f"      best 3 coins {dc.head(3).round(0).to_dict()}, without them {dc.iloc[3:].sum():+.0f} $; best 5 episodes {de.head(5).sum():+.0f} $, without them {de.iloc[5:].sum():+.0f} $; worst 3 coins {dc.tail(3).round(0).to_dict()}")

print("\n== H. the partial take inside the first 4 ms after the fill (the limit could not rest yet)")
for j, r in enumerate(bk.PROT):
    if r[0] == "part":
        m = PC[:, j] & (PT[:, j] - t_in < bk.LAT)
        print(f"  {names_p[j]}: {int(m.sum())} of {int(PC[:, j].sum())} takes within 4 ms; their half-take adds {((np.where(PC[:, j], PN[:, j], base_bps) - base_bps) * POS / 1e4)[m].sum():+.0f} $")

print("\n== K. what an OPEN position is still worth from a checkpoint on (final $ of the base minus its taker mark there), by its state at the checkpoint")


def bins(lab, v, edges, m_):
    o = OP[:, m_] & OK
    rest = u - NT[:, m_] * POS / 1e4
    parts = []
    for a_, b_ in zip(edges[:-1], edges[1:]):
        m = o & (v >= a_) & (v < b_)
        if m.any():
            g = pd.Series(rest[m]).groupby(coin[m]).sum()
            parts.append(f"[{a_:g},{b_:g}) n {int(m.sum())} rest {rest[m].sum():+.0f} $ tails {int((m & tail).sum())} coins +{int((g > 0).sum())}/-{int((g < 0).sum())}")
    print(f"  {CK[m_]:g} s, {lab}: " + " | ".join(parts))


INF = 1e18
for T in (1.0, 3.0, 10.0, 30.0, 60.0, 120.0):
    m_ = CK.index(T)
    bins("progress x (rung depths toward the centre)", F[:, m_, FI["x"]], [-INF, -1.0, -0.5, -0.1, 0.1, 0.5, INF], m_)
    bins("flow against sh (last second)", F[:, m_, FI["sh"]], [0.0, 0.3, 0.5, 0.7, 0.85, 1.0001], m_)
    bins("tape speed D", F[:, m_, FI["D"]], [0.0, 0.1, 0.5, 1.0, 2.0, INF], m_)
    bins("flow against since the fill sc", F[:, m_, FI["sc"]], [0.0, 0.3, 0.5, 0.7, 0.85, 1.0001], m_)

print("\n== L. the one rule above its random cut: flow against >= 0.85 and no progress")
k = [i for i, x in enumerate(nm) if x.startswith("flow against: no progress and share >= 0.85")][0]
new = NR[:, k]
d = new - u
cond = [fn for name, g, fn in fam if name.startswith("flow against: no progress and share >= 0.85")][0](F, A, tc50) & OK[:, None]
anyc, mcut = bk.cut_of(cond, OP)
for m_ in range(NF):
    m = anyc & (mcut == m_)
    if m.any():
        print(f"  cut at {CK[m_]:g} s: {int(m.sum())} fills, change {d[m].sum():+.0f} $, tails {int((m & tail).sum())} ({d[m & tail].sum():+.0f}), wins {int((m & win).sum())} ({d[m & win].sum():+.0f})")
ms = pd.Series(d).groupby(month).sum()
print("  by month:", ms.round(0).to_dict())
srt = np.sort(d)[::-1]
print(f"  the 10 best fills {srt[:10].sum():+.0f} $, the 10 worst {srt[-10:].sum():+.0f} $; total {d.sum():+.0f} $; last quarter of the fills by time {d[np.argsort(t_in)[int(0.75 * n):]].sum():+.0f} $")
dc = pd.Series(d).groupby(fl["sym"].to_numpy()).sum().sort_values(ascending=False)
print(f"  best 3 coins {dc.head(3).round(0).to_dict()}, worst 3 {dc.tail(3).round(0).to_dict()}")
half = np.zeros(n, bool)
for c in np.unique(coin):
    ix = np.nonzero(coin == c)[0]
    o = ix[np.argsort(t_in[ix])]
    half[o[len(o) // 2:]] = True
g1 = pd.Series(d[~half]).groupby(coin[~half]).sum()
g2 = pd.Series(d[half]).groupby(coin[half]).sum().reindex(g1.index).fillna(0.0)
print(f"  coins up in the first half of their fills {int((g1 > 0).sum())}: their second half {g2[g1 > 0].sum():+.0f} $ ({int((g2[g1 > 0] > 0).sum())} up / {int((g2[g1 > 0] < 0).sum())} down); coins down in the first half {int((g1 < 0).sum())}: second half {g2[g1 < 0].sum():+.0f} $")

print("\n== M. the vessels of the rows side by side (same fills)")
line("  base (600-s hold)", u)
line("  flow against >= 0.85, no progress", NR[:, k])
line("  clock 60 s", NR[:, nm.index("clock 60 s")])
line("  no time-out", HD["usd_nt"].to_numpy())
for j, name in enumerate(names_p):
    if name.startswith("breakeven stop after +100") or name.startswith("partial take: half at 50"):
        line("  " + name[:60], np.where(PC[:, j], PN[:, j], base_bps) * POS / 1e4)
line("  whole exit at 50 % of the way", full[0.5])

print("\n== N. the age x position rule that section K points at (seen after the look; a lead, not a result): at the checkpoint a position standing in a band of x (rung depths toward the centre) leaves as a taker, the others keep the base")
xs = F[:, :, FI["x"]]


def band(Ts, lo, hi):
    new = u.copy()
    done = np.zeros(n, bool)
    for T in Ts:
        m_ = CK.index(T)
        c = OP[:, m_] & OK & ~done & (xs[:, m_] >= lo) & (xs[:, m_] < hi)
        new[c] = NT[c, m_] * POS / 1e4
        done |= c
    return new, done


for lab, Ts, lo, hi in (("60 s, within half a rung depth of the entry [-0.5, 0.5)", (60.0,), -0.5, 0.5), ("120 s, the same band", (120.0,), -0.5, 0.5), ("the first of 60 / 120 / 300 s, the same band", (60.0, 120.0, 300.0), -0.5, 0.5),
                        ("30 s, band [-0.1, 0.5)", (30.0,), -0.1, 0.5), ("the mirror: 60 s, deeper than half a rung depth beyond the entry (x < -0.5)", (60.0,), -INF, -0.5),
                        ("the mirror: 30 s, x < -0.5", (30.0,), -INF, -0.5)):
    new, done = band(Ts, lo, hi)
    line(f"  {lab} [{int(done.sum())} cut: tails {int((done & tail).sum())} {(new - u)[done & tail].sum():+.0f} $, wins {int((done & win).sum())} {(new - u)[done & win].sum():+.0f} $]", new)
    d = new - u
    g1 = pd.Series(d[~half]).groupby(coin[~half]).sum()
    g2 = pd.Series(d[half]).groupby(coin[half]).sum().reindex(g1.index).fillna(0.0)
    print(f"      by wick distance: " + "; ".join(f"{bk.BN[b]} {d[BKT == b].sum():+.0f}" for b in range(4)) + f"; coins up in the first half of their fills {int((g1 > 0).sum())} -> second half {g2[g1 > 0].sum():+.0f} $ ({int((g2[g1 > 0] > 0).sum())} up / {int((g2[g1 > 0] < 0).sum())} down), "
          f"coins down in the first half {int((g1 < 0).sum())} -> second half {g2[g1 < 0].sum():+.0f} $; last quarter by time {d[np.argsort(t_in)[int(0.75 * n):]].sum():+.0f} $; best month {pd.Series(d).groupby(month).sum().max():+.0f}, months up {int((pd.Series(d).groupby(month).sum() > 0).sum())} of 12; 10 best fills {np.sort(d)[-10:].sum():+.0f} $")

print("\n== O. the money by the rung of the ladder (0 = the shallowest) and by the variant; the size is flat 500 $")
rung = fl["rung"].to_numpy().astype(int)
for r_ in sorted(np.unique(rung)):
    m = rung == r_
    g = pd.Series(u[m]).groupby(coin[m]).sum()
    ms = pd.Series(u[m]).groupby(month[m]).sum()
    print(f"  rung {r_}: fills {int(m.sum())}, $ {u[m].sum():.0f} ({u[m].sum() / m.sum():.2f} $ a fill), wins {int((m & win).sum())}, tails {int((m & tail).sum())} ({u[m & tail].sum():.0f} $), coins up/down {int((g > 0).sum())}/{int((g < 0).sum())}, months below zero {int((ms < 0).sum())} of {len(ms)}, "
          f"way to the target p50 {np.percentile(tdist[m], 50):.0f} bps, at a wick (<= 2 s) {int((m & (BKT == 0)).sum())}")
for lab, w in (("size rising with the depth 0.5 / 1 / 1.5 / 2 / 2.5", (0.5, 1.0, 1.5, 2.0, 2.5)), ("the shallowest rung at half size", (0.5, 1.0, 1.0, 1.0, 1.0)), ("no shallowest rung", (0.0, 1.0, 1.0, 1.0, 1.0))):
    ww = np.array(w)[np.clip(rung, 0, 4)]
    new = u * ww
    ms = pd.Series(new).groupby(month).sum()
    g = pd.Series(new).groupby(coin).sum()
    print(f"  {lab}: $ {new.sum():.0f} on {ww.sum() / n:.2f} of the base notional, tail $ {new[tail].sum():.0f}, coins up/down {int((g > 0).sum())}/{int((g < 0).sum())}, months below zero {int((ms < 0).sum())}, worst month {ms.min():.0f}; worst episode {pd.Series(new).groupby(ep).sum().min():.0f} $ (base {pd.Series(u).groupby(ep).sum().min():.0f})")
vid = fl["vid"].to_numpy().astype(int)
for v in sorted(np.unique(vid)):
    m = vid == v
    print(f"  variant {v} (exit fraction {bk.FS_VID[v]}, {'resting' if v < 2 else 'virtual'}): fills {int(m.sum())}, $ {u[m].sum():.0f}, tails {int((m & tail).sum())} ({u[m & tail].sum():.0f} $)")
