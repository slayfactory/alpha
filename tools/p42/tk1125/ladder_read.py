"""TK-1125: the reading of the ladder run, written before the run (ladder-prereg.md § 4). python ladder_read.py /data/tk1125/ladder /data/tk1125/two-set"""
import sys

import numpy as np
import pandas as pd

from ladder_cells import CELLS, LS

W, OLD = sys.argv[1:3]
PH = (0, 250, 500, 750)
RNG = np.random.default_rng(1125)
REPS = 4000
WHAT = {c[0]: c[-1] for c in CELLS}
P = ["cell", "phase", "job", "coin", "pos"]
USE = P + ["sd", "rung", "t_in_ms", "p_in", "centre", "t_out_ms", "p_out", "net_bps", "net_usd", "mfe_bps", "mae_bps"]


def load(w, only=None):
    out = []
    for p in PH:
        d = pd.read_csv("%s/p%d/fills.tsv" % (w, p), sep="\t", usecols=lambda c: c in USE)
        d = d[~d.coin.str.startswith("LYN")]
        out.append((d if only is None else d[d.cell == only]).assign(phase=p))
    return pd.concat(out, ignore_index=True)


def main():
    f, g0 = load(W), load(OLD, 4030)
    k = ["phase", "job", "coin", "sd", "rung", "t_in_ms", "p_in", "t_out_ms", "p_out", "net_usd"]
    a, b = (x[k].sort_values(k).reset_index(drop=True) for x in (f[f.cell == 4300], g0))
    print("GATE 4300 = stored 4030:", "PASS" if a.equals(b) else "FAIL", len(a), len(b))
    if not a.equals(b):
        sys.exit(1)
    lot = 500.0
    f["b"] = (f.t_in_ms // 86400000) // 3
    bs = np.sort(f.b.unique())
    # one ruler of depth for every cell: a blow = fills of a coin and side less than 60 s apart over all cells and phases, from the centre at its first fill to the furthest price seen
    f = f.sort_values(["coin", "sd", "t_in_ms"], kind="stable").reset_index(drop=True)
    new = (f.coin != f.coin.shift()) | (f.sd != f.sd.shift()) | (f.t_in_ms - f.t_in_ms.shift() >= 60000)
    f["blow"] = new.cumsum()
    f["far"] = f.sd * f.p_in * (1 + f.sd * f.mae_bps.clip(upper=0) / 1e4)
    q = f.groupby("blow").agg(c=("centre", "first"), sd=("sd", "first"), far=("far", "min"))
    f["cls"] = f.blow.map(pd.cut(100 * (q.sd * q.c - q.far) / q.c, [-np.inf, 4, 8, 12, np.inf], labels=["<4", "4-8", "8-12", ">12"]))
    f["mae_usd"], f["mfe_usd"] = f.mae_bps * lot / 1e4, f.mfe_bps * lot / 1e4
    pos = f.groupby(P).agg(sd=("sd", "first"), n=("sd", "size"), t0=("t_in_ms", "min"), t1=("t_out_ms", "max"), net=("net_usd", "sum"), mae=("mae_usd", "sum"), mfe=("mfe_usd", "sum")).reset_index()
    idx = RNG.integers(0, len(bs), (REPS, len(bs)))
    N, T = {}, {}
    for c, x in f.groupby("cell"):
        N[c] = x.groupby("b").net_usd.sum().reindex(bs, fill_value=0).values / 4
        T[c] = x.groupby("b").size().reindex(bs, fill_value=0).values * lot / 4
    looks = [c for c in N if c not in (4300, 4301)]
    D = {c: (N[c] - N[4301])[idx].sum(1) for c in looks}
    R = {c: 1e3 * N[c][idx].sum(1) / T[c][idx].sum(1) - 1e3 * N[4301][idx].sum(1) / T[4301][idx].sum(1) for c in looks}
    cut = [np.quantile(np.max([np.abs(X[c] - X[c].mean()) / X[c].std() for c in looks], 0), 0.95) for X in (D, R)]
    print("widening for %d looks: $ %.2f SE, per 1 000 $ %.2f SE; $ a phase = sum of 4 phases / 4\n" % (len(looks), *cut))
    names = sorted(N)
    print("cell what | pos lots | $ | months | L / S | phases | per 1000 $ | dd | peak open | MPP / MPU $ a position, worst 1 % MPU | <= -100 $: count, sum, worst | gain / loss")
    for c in names:
        x, y = f[f.cell == c], pos[pos.cell == c]
        s = lambda m: x[m].net_usd.sum() / 4
        dd, pk = [], []
        for _, z in x.groupby("phase"):
            v = z.sort_values("t_out_ms").net_usd.cumsum().values
            dd.append((np.maximum.accumulate(v) - v).max())
            e = np.concatenate([z.t_in_ms * 2 + 1, z.t_out_ms * 2])
            pk.append(np.concatenate([np.ones(len(z)), -np.ones(len(z))])[np.argsort(e, kind="stable")].cumsum().max() * lot)
        big = y.net <= -100
        print("%d %-42s | %5.0f %5.0f | %+6.0f | %s | %+.0f / %+.0f | %s | %.2f | %.0f | %.0f | %+.1f / %+.1f, %+.0f | %.1f, %+.0f, %.0f | %+.0f / %+.0f" % (
            c, WHAT[c], len(y) / 4, len(x) / 4, N[c].sum(), " ".join("%+.0f" % s(x.job == j) for j in sorted(x.job.unique())), s(x.sd > 0), s(x.sd < 0), " ".join("%+.0f" % x[x.phase == p].net_usd.sum() for p in PH),
            1e3 * N[c].sum() / T[c].sum(), np.mean(dd), np.mean(pk), y.mfe.mean(), y.mae.mean(), y.mae.nsmallest(max(1, len(y) // 100)).mean(), big.sum() / 4, y.net[big].sum() / 4, y.net.min(), y.net[y.net > 0].sum() / 4, y.net[y.net < 0].sum() / 4))
    print("\nagainst 4301 (no cap): $ difference [band] {widened} | per 1 000 $ difference [band] {widened} | 2.8 SE | label")
    ls_of = {c[0]: (c[2], c[5], c[6], c[8]) for c in CELLS}
    lab = {}
    for c in looks:
        d, r = N[c].sum() - N[4301].sum(), 1e3 * (N[c].sum() / T[c].sum() - N[4301].sum() / T[4301].sum())
        sd, sr = D[c].std(), R[c].std()
        nb = []
        l, lr, fl, ex = ls_of[c]
        for e, (l2, lr2, f2, e2) in ls_of.items():
            if e in looks and fl == f2 == "2.5" and ex == e2 and l in LS and l2 in LS and e < 4340 and c < 4340:
                g = (0, 1.2, 1.3, 1.5)
                if (lr == lr2 and abs(LS.index(l) - LS.index(l2)) == 1) or (l == l2 and lr and lr2 and abs(g.index(lr) - g.index(lr2)) == 1):
                    nb.append(np.sign(N[e].sum() - N[4301].sum()) == np.sign(d))
        if d - cut[0] * sd > 0 and r - cut[1] * sr > 0 and all(nb):
            edge = l not in LS[1:-1] or (lr and lr not in (1.3,))
            lab[c] = "repeats the known direction" + (", edge, not bracketed" if edge else "") + ("" if nb else ", no neighbour in the run")
        elif T[c].sum() < T[4301].sum() and np.quantile(R[c], 0.025) < 0 < np.quantile(R[c], 0.975):
            lab[c] = "only trades less"
        elif d > 0 and r <= 0:
            lab[c] = "more money at risk, not a better ladder"
        else:
            lab[c] = "not visible"
        print("%d %-42s | %+6.0f [%+.0f..%+.0f] {%+.0f..%+.0f} | %+.2f [%+.2f..%+.2f] {%+.2f..%+.2f} | %.0f | %s" % (
            c, WHAT[c], d, *np.quantile(D[c], (0.025, 0.975)), d - cut[0] * sd, d + cut[0] * sd, r, *np.quantile(R[c], (0.025, 0.975)), r - cut[1] * sr, r + cut[1] * sr, 2.8 * sd, lab[c]))
    print("\nblow class (from the centre, %): lots, $, gain / loss, per 1 000 $ traded")
    for c in names:
        x = f[f.cell == c]
        print(c, " | ".join("%s: %.0f, %+.0f, %+.0f / %+.0f, %.1f" % (m, len(z) / 4, z.net_usd.sum() / 4, z.net_usd[z.net_usd > 0].sum() / 4, z.net_usd[z.net_usd < 0].sum() / 4, 1e3 * z.net_usd.sum() / (len(z) * lot)) for m, z in x.groupby("cls", observed=True)))
    print("\npositions by fills 1-2 / 3-4 / 5 / 6+: count, $ | his two trades: fills, $ by phase")
    for c in names:
        y = pos[pos.cell == c]
        g = pd.cut(y.n, [0, 2, 4, 5, 999], labels=["1-2", "3-4", "5", "6+"])
        t = []
        for coin, at in (("AKEUSDT", "2026-11-28 05:45:59"), ("POWERUSDT", "2026-12-12 09:55:14")):
            m = pd.Timestamp(at).value // 10**6
            z = y[(y.coin == coin) & (abs(y.t0 - m) < 20000)]
            t.append(coin[:-4] + " " + " ".join("%d:%d/%+.0f" % (r.phase, r.n, r.net) for r in z.itertuples()))
        print(c, " | ".join("%s %.0f %+.0f" % (m, len(z) / 4, z.net.sum() / 4) for m, z in y.groupby(g, observed=True)), "|", "; ".join(t))
    print("\n500 $ deposit, one order at a time, 4 phases ($, taken): groups a, c, e, f")
    for c in names:
        if c < 4310 or 4340 <= c < 4342 or c in (4350, 4351):
            o = []
            for p in PH:
                z = f[(f.cell == c) & (f.phase == p)].sort_values(["t_in_ms", "rung"])
                end, tot, n = -1, 0.0, 0
                for t0, t1, v in zip(z.t_in_ms, z.t_out_ms, z.net_usd):
                    if t0 > end:
                        end, tot, n = t1, tot + v, n + 1
                o.append("%+.0f (%d)" % (tot, n))
            print(c, WHAT[c], " ".join(o))


main()
