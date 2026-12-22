"""TK-1125, H-466 / PS-1461 § 4: the reading of the exit by state, written before the run. python state_exit_read.py /data/tk1125/state-exit"""
import sys

import numpy as np
import pandas as pd

W = sys.argv[1]
PH = (0, 250, 500, 750)
N = {4200: "A1", 4201: "A2", 4202: "A3", 4203: "A4", 4204: "A5", 4205: "A6", 4206: "A7", 4207: "A8", 4208: "A9", 4209: "A10", 4210: "A2z", 4211: "A3z", 4212: "gate",
     4220: "B1", 4221: "B2", 4222: "B3", 4223: "B4", 4224: "B2z", 4225: "B2L"}
HOLD = [("A1", 0), ("A5", 500), ("A6", 1000), ("A7", 2000), ("A8", 4000), ("A9", 6000), ("A10", 8000)]
KEY = ["phase", "job", "coin", "sd", "rung", "win_d_ms", "t_in_ms"]
LOT = ["cell", "phase", "job", "ep", "coin", "pos", "lot"]
RNG = np.random.default_rng(1125)
BLOCK_D, REPS = 3, 4000


def load():
    out = []
    for p in PH:
        d = "%s/p%d/" % (W, p)
        f = pd.read_csv(d + "fills.tsv", sep="\t")
        s = pd.read_csv(d + "macd-shape.tsv", sep="\t", usecols=LOT + ["mx_kind", "mx_hs_t_ms", "mx_hs_net_bps", "mx_hs_hand_ms", "mx_hs_minus_s", "mx_hs_new_low", "mx_hs_joined"])
        c = pd.read_csv(d + "fills-cap.tsv", sep="\t", usecols=LOT + ["w", "m_in_usd"])
        m = f.merge(s, on=LOT, how="left", validate="1:1").merge(c, on=LOT, how="left", validate="1:1")
        assert len(m) == len(f) and m.w.notna().all()
        out.append(m)
    a = pd.concat(out, ignore_index=True)
    assert "LYNUSDT" not in set(a.coin)
    a["c"] = a.cell.map(N)
    a["day"] = a.t_in_ms // 86_400_000
    a["blk"] = a.day // BLOCK_D
    return a


def band(blk, num, den=None, f=lambda x, y: x / y):
    """95 % band of sum(num)/sum(den) over resampled 3-day blocks, all phases inside."""
    g = pd.DataFrame({"b": np.asarray(blk), "x": np.asarray(num, float), "y": 1.0 if den is None else np.asarray(den, float)}).groupby("b").sum()
    i = RNG.integers(0, len(g), (REPS, len(g)))
    v = f(g.x.values[i].sum(1), g.y.values[i].sum(1))
    return "[%.1f .. %.1f]" % tuple(np.quantile(v, (.025, .975)))


def usd_band(blk, num):
    return band(blk, np.asarray(num) / len(PH), f=lambda x, y: x)


def head(a):
    print("\n## Cells ($ = mean of four phases; bps a lot)\n| cell | lots | $ | bps | wins % | Oct | Nov | Dec | p0 | p250 | p500 | p750 | stop lots |\n|" + "---|" * 13)
    for c in N.values():
        g = a[a.c == c]
        m, p = g.groupby("job").net_usd.sum() / 4, g.groupby("phase").net_usd.sum()
        print("| %s | %d | %+.0f | %+.2f | %.1f | %s | %s | %d |" % (c, len(g) / 4, g.net_usd.sum() / 4, g.net_bps.mean(), 100 * (g.net_bps > 0).mean(), " | ".join("%+.0f" % v for v in m), " | ".join("%+.0f" % v for v in p), (g.how == 4).sum() / 4))


def pair(a, x, y):
    k = ["net_bps", "net_usd", "t_out_ms", "mx_hs_hand_ms", "mx_hs_joined", "mx_hs_net_bps", "mx_hs_minus_s", "mx_hs_new_low", "blk", "p_out"]
    m = a[a.c == x][KEY + k].merge(a[a.c == y][KEY + k], on=KEY, how="outer", suffixes=("", "_0"), indicator=True, validate="1:1")
    m["blk"] = m.blk.fillna(m.blk_0)
    return m


def gates(a):
    print("\n## Gates")
    m = pair(a, "gate", "A1")
    same = (m._merge == "both") & (m.t_out_ms == m.t_out_ms_0) & (m.p_out == m.p_out_0) & (m.net_usd == m.net_usd_0)
    print("leave at once = A1: %d of %d lots equal" % (same.sum(), len(m)))
    for new, old in (("A1", 4000), ("B1", 4030)):
        for p in PH:
            o = pd.concat(c[c.cell == old] for c in pd.read_csv("/data/tk1125/two-set/p%d/fills.tsv" % p, sep="\t", chunksize=200_000))
            g = a[(a.c == new) & (a.phase == p)]
            v = KEY + ["p_in", "t_out_ms", "p_out", "net_usd"]
            eq = len(o) == len(g) and (o[v].sort_values(KEY).reset_index(drop=True).equals(g[v].sort_values(KEY).reset_index(drop=True)))
            print("%s phase %d = stored %d: %s (%d lots)" % (new, p, old, "equal" if eq else "NOT EQUAL", len(g)))


def pairs(a):
    print("\n## Part A, exact pairs against A1")
    for x in ("A2", "A3", "A4", "A2z", "A3z"):
        m = pair(a, x, "A1")
        print("%s: unpaired %d of %d" % (x, (m._merge != "both").sum(), len(m)))
        m = m[m._merge == "both"]
        d, u, h = m.net_bps - m.net_bps_0, m.net_usd - m.net_usd_0, m.mx_hs_hand_ms.notna()
        print("  all lots %+.2f bps %s, %+.0f $ %s" % (d.mean(), band(m.blk, d), u.sum() / 4, usd_band(m.blk, u)))
        print("  in plus (handed) %.0f lots a phase: %+.2f bps %s, %+.0f $" % (h.sum() / 4, d[h].mean(), band(m.blk[h], d[h]), u[h].sum() / 4))
        j = m.mx_hs_joined == 1
        o = ~h & ~j
        print("  in minus at the break %.1f lots a phase: difference not zero on %.1f lots a phase, %+.1f $ a phase" % (o.sum() / 4, (d[o] != 0).sum() / 4, u[o].sum() / 4))
        print("  joined after the handover %.1f lots a phase, %+.1f $ a phase" % (j.sum() / 4, u[j].sum() / 4))


def mix(a):
    print("\n## The signal against the mix of its own holds, positions in plus at the break")
    col = {c: a[a.c == c].set_index(KEY) for c, _ in HOLD}
    for x in ("A2", "A3", "A4"):
        g = a[(a.c == x) & a.mx_hs_hand_ms.notna()].set_index(KEY)
        r = [col[c].reindex(g.index) for c, _ in HOLD]
        ext = (g.t_out_ms - r[0].t_out_ms).clip(lower=0).values
        t = np.array([h for _, h in HOLD], float)
        e = np.minimum(ext, t[-1])
        i = np.clip(np.searchsorted(t, e, "right") - 1, 0, len(t) - 2)
        fr = (e - t[i]) / (t[i + 1] - t[i])
        w = np.zeros((len(g), len(t)))
        w[np.arange(len(g)), i] += 1 - fr
        w[np.arange(len(g)), i + 1] += fr
        v = np.column_stack([q.net_bps.values for q in r])
        assert not np.isnan(v).any()
        b = pd.factorize(g.blk)[0]
        k = b.max() + 1
        S = lambda z: np.stack([np.bincount(b, q, k) for q in np.atleast_2d(z)], 1)
        n, sx, sw, sv = S(np.ones(len(g)))[:, 0], S(g.net_bps.values)[:, 0], S(w.T), S(v.T)
        j = RNG.integers(0, k, (REPS, k))
        N_ = n[j].sum(1)
        bs = sx[j].sum(1) / N_ - (sw[j].sum(1) * sv[j].sum(1)).sum(1) / N_**2
        d = g.net_bps.mean() - (w.mean(0) * v.mean(0)).sum()
        print("%s: %+.2f bps over the mix [%.2f .. %.2f], SE %.2f (2.8 SE = %.1f), %.0f lots a phase, extra hold median %.1f s, above 8 s %.1f %%" % (x, d, *np.quantile(bs, (.025, .975)), bs.std(), 2.8 * bs.std(), len(g) / 4, np.median(ext) / 1e3, 100 * (ext > 8000).mean()))
        print("   mix weights " + ", ".join("%g s %.2f" % (h / 1e3, q) for (_, h), q in zip(HOLD, w.mean(0))) + "; fixed holds bps " + ", ".join("%+.1f" % q for q in v.mean(0)) + "; the signal %+.1f" % g.net_bps.mean())


def book(a):
    print("\n## Part B, live book against B1")
    for x in ("B2", "B3", "B4", "B2z", "B2L"):
        m = pair(a, x, "B1")
        s, new, lost = m[m._merge == "both"], m[m._merge == "left_only"], m[m._merge == "right_only"]
        u = m.net_usd.fillna(0) - m.net_usd_0.fillna(0)
        X, Y = a[a.c == x], a[a.c == "B1"]
        z = pd.concat([X.assign(s=1), Y.assign(s=0)])
        g = z.groupby("blk").apply(lambda q: pd.Series([q.net_bps[q.s == 1].sum(), (q.s == 1).sum(), q.net_bps[q.s == 0].sum(), (q.s == 0).sum()]), include_groups=False).values
        t = g[RNG.integers(0, len(g), (REPS, len(g)))].sum(1)
        bb = np.quantile(t[:, 0] / t[:, 1] - t[:, 2] / t[:, 3], (.025, .975))
        print("%s - B1: %+.0f $ %s, %+.2f bps [%.1f .. %.1f] | same lots %+.0f $ (%d), lost entries %+.0f $ (%d), added fills %+.0f $ (%d)" % (
            x, u.sum() / 4, usd_band(m.blk, u), X.net_bps.mean() - Y.net_bps.mean(), *bb, (s.net_usd - s.net_usd_0).sum() / 4, len(s) / 4, -lost.net_usd_0.sum() / 4, len(lost) / 4, new.net_usd.sum() / 4, len(new) / 4))
        top = (m.assign(u=u).groupby("coin").u.sum() / 4).sort_values(ascending=False)
        q = m.assign(u=u).sort_values(["coin", "sd", "t_in_ms"])
        ev = ((q.coin != q.coin.shift()) | (q.sd != q.sd.shift()) | (q.t_in_ms - q.t_in_ms.shift() >= 60_000)).cumsum()
        print("   by month " + ", ".join("%s %+.0f" % (k, v / 4) for k, v in u.groupby(m.job).sum().items()) + " | by phase " + ", ".join("%+.0f" % v for v in u.groupby(m.phase).sum()) + " | best 3 coins %+.0f (%s) | best 10 events %+.0f of %d" % (
            top[:3].sum(), " ".join(top.index[:3]), q.u.groupby(ev).sum().nlargest(10).sum() / 4, ev.max()))


def minus(a):
    print("\n## Sitting through a loss after the handover")
    for x, z, o in (("A2", "A2z", "A1"), ("A3", "A3z", "A1"), ("B2", "B2z", "B1")):
        g = a[(a.c == x) & a.mx_hs_hand_ms.notna()]
        u = g[g.mx_hs_minus_s > 0]
        q = u.mx_hs_minus_s
        t = {c: a[a.c == c].net_usd.sum() / 4 for c in (x, z, o)}
        print("%s: handed lots %.0f a phase, closed a bar in minus %.0f (%.0f %%), seconds in minus median %.1f, 95 %% %.1f, longest %.1f; new low %.0f lots; ended in minus %.0f lots; came back to plus %.0f lots, %+.0f $" % (
            x, len(g) / 4, len(u) / 4, 100 * len(u) / len(g), q.median(), q.quantile(.95), q.max(), (g.mx_hs_new_low > 0).sum() / 4, (g.net_bps < 0).sum() / 4, (u.net_bps > 0).sum() / 4, u[u.net_bps > 0].net_usd.sum() / 4))
        gain, wait = t[x] - t[o], t[x] - t[z]
        print("   gain over %s %+.0f $ with waiting in minus, %+.0f $ without; the waiting is %+.0f $ = %.0f %% of the gain" % (o, gain, gain - wait, wait, 100 * wait / gain if gain else float("nan")))


def mpp(a):
    print("\n## MPP / MPU of the position against its average entry, last fill to exit\n| cell | positions | result % | MPP % | MPU % | MPU worst 5 % | MPU worst 1 % | MPP taken % | result of worst 1 % |\n|" + "---|" * 9)
    for c in N.values():
        g = a[a.c == c].sort_values(["phase", "coin", "sd", "t_in_ms", "rung"]).copy()
        k = g[["phase", "coin", "sd"]].astype(str).agg("|".join, axis=1)
        prev = g.groupby(k.values).t_out_ms.transform(lambda s: s.cummax().shift())
        g["P"] = (prev.isna() | (g.t_in_ms >= prev)).cumsum()
        g["usd"] = np.where(g.net_bps != 0, g.net_usd / g.net_bps * 1e4, 500 * g.w)
        g["q"] = g.usd / g.p_in
        L = g.groupby("P").last()
        s = g.groupby("P")[["usd", "q", "net_usd"]].sum()
        av = s.usd / s.q
        ok = s.usd > 0
        fav, adv = L.p_in * (1 + L.sd * L.mfe_bps / 1e4), L.p_in * (1 + L.sd * L.mae_bps / 1e4)
        P, U, R = (L.sd * (fav / av - 1) * 100)[ok].clip(lower=0), (L.sd * (adv / av - 1) * 100)[ok].clip(upper=0), (100 * s.net_usd / s.usd)[ok]
        w = lambda v, f: v.nsmallest(max(1, int(len(v) * f))).mean()
        print("| %s | %d | %+.3f | %.2f | %.2f | %.2f | %.2f | %.0f | %.2f |" % (c, len(R) / 4, R.mean(), P.mean(), U.mean(), w(U, .05), w(U, .01), 100 * R.mean() / P.mean(), w(R, .01)))


def take(g, rev, reinvest=False, drop=()):
    g = g.sort_values(["t_in_ms", "coin", "rung"], ascending=[True, not rev, True])
    E, pk, dd, out, r, cut = 500.0, 500.0, 0.0, 0, [], 0
    for x in g.itertuples():
        if x.t_in_ms < out or x.w <= 0:
            continue
        out = x.t_out_ms
        if x.Index in drop:
            continue
        o = min(E if reinvest else 500.0, x.m_in_usd)
        cut += o < (E if reinvest else 500.0)
        z = o * x.net_bps / 1e4
        E += z
        pk = max(pk, E)
        dd = max(dd, 1 - E / pk if reinvest else pk - E)
        r.append((x.Index, x.job, x.day, x.net_bps, z))
    return E, dd, cut, pd.DataFrame(r, columns=["i", "job", "day", "bps", "z"])


def deposit(a):
    print("\n## Deposit 500 $, one order at a time")
    for c in ("B1", "B2L"):
        for p in PH:
            g = a[(a.c == c) & (a.phase == p)]
            E, dd, cut, r = take(g, False)
            E2, *_ = take(g, True)
            m = r.groupby("job").z.sum()
            print("%s phase %d fixed: end %+.0f $ (%+.0f %%), reverse order of names %+.0f $, dd %.0f $ (%.0f %% of 500); %s; %.1f bps a trade taken, %.1f all lots; taken %d of %d, cut %.1f %%" % (
                c, p, E - 500, (E - 500) / 5, E2 - 500, dd, dd / 5, ", ".join("%s %+.0f" % kv for kv in m.items()), r.bps.mean(), g.net_bps.mean(), len(r), len(g), 100 * cut / len(r)))
            R, rd, rc, q = take(g, False, True)
            best = set(q.nlargest(10, "bps").i)
            days = q.groupby("day").z.sum().nlargest(3).index
            u = r.groupby("day").z.sum().reindex(range(int(r.day.min()), int(r.day.max()) + 1), fill_value=0)
            lg = np.log1p(q.bps / 1e4).groupby(q.day).sum().reindex(u.index, fill_value=0).values
            s = 500 * np.exp(lg[RNG.integers(0, len(lg), (REPS, len(lg)))].sum(1))
            print("   reinvest: end %.0f $, reverse %.0f $, dd %.0f %%, day band [%.0f .. %.0f], without best 10 trades %.0f $, without best 3 days %.0f $, cut by size %.1f %%" % (
                R, take(g, True, True)[0], 100 * rd, *np.quantile(s, (.025, .975)), take(g, False, True, best)[0], take(g, False, True, set(q[q.day.isin(days)].i))[0], 100 * rc / len(q)))


def sides(a):
    print("\n## Amendment 1: is the gain of an exit different by side (long - short, bps)")
    for x, o in (("A2", "A1"), ("A3", "A1"), ("A4", "A1")):
        m = pair(a, x, o)
        d, l = m.net_bps - m.net_bps_0, m.sd == 1
        t = pd.DataFrame({"b": m.blk, "a": d.where(l, 0), "n": l * 1, "c": d.where(~l, 0), "k": ~l * 1}).groupby("b").sum().values
        r = t[RNG.integers(0, len(t), (REPS, len(t)))].sum(1)
        print("%s - %s: long %+.2f, short %+.2f, difference [%.1f .. %.1f]" % (x, o, d[l].mean(), d[~l].mean(), *np.quantile(r[:, 0] / r[:, 1] - r[:, 2] / r[:, 3], (.025, .975))))


if __name__ == "__main__":
    A = load()
    gates(A)
    sides(A)
    for name, g in (("ALL", A), ("LONG", A[A.sd == 1]), ("SHORT", A[A.sd == -1])):
        print("\n# " + name)
        for fn in (head, pairs, mix, book, minus, mpp, deposit):
            fn(g)
