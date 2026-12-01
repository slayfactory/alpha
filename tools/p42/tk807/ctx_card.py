"""TK-807 v1: matrices T1-T10 for the card (group x half) and block-bootstrap deltas of R2 $ per trade. srv, pandas/numpy. Reads tk807.sqlite (sig, grp_all after ctx_groups.py).
  python3 ctx_card.py matrices   -> /data/p42-tk807/report/card_matrices.md
  python3 ctx_card.py boot       -> delta mean $ per R2 trade (group vs rest), block bootstrap by day (block 4, 5 000, seed 807), pooled halves"""
import sys, json, sqlite3
import numpy as np, pandas as pd

OUT = "/data/p42-tk807"
c = sqlite3.connect(f"{OUT}/tk807.sqlite")
s = pd.read_sql("select * from sig", c)
s["net240"] = s.mfe240n - s.mae240n
s["hit4"] = np.where(s.mae240.isna(), np.nan, (s.mae240 >= 4).astype(float))


def matrices():
    g = pd.read_sql("select * from grp_all", c)
    SG = ["strong fall B1-2", "fall B3", "flat B4", "rise B5", "strong rise B6-7"]
    AG = ["low B1-2", "mid B3-5", "high B6-7"]
    sig_ax = [f"mv_{h}" for h in ("1h", "4h", "6h", "12h", "24h", "3d", "7d", "30d")] + ["dmk_24h", "dmk_7d"]
    abs_ax = ["abs_7d", "abs_3d", "rng_7d", "rng_3d", "eff_7d", "eff_3d"]
    f1 = lambda v: "–" if pd.isna(v) else f"{v:.1f}"
    f0 = lambda v: "–" if pd.isna(v) else f"{v:.0f}"
    f2 = lambda v: "–" if pd.isna(v) else f"{v:.2f}"
    out = []

    def tbl(title, axes, groups, col, fmt):
        out.append(f"**{title}**")
        out.append("| ось | " + " | ".join(groups) + " | всё |")
        out.append("|---|" + "---|" * (len(groups) + 1))
        for ax in axes:
            row = []
            for gr in groups:
                x = g[(g.axis == ax) & (g.grp == gr)]
                row.append(fmt(x[x.half == "H1"].iloc[0][col]) + "/" + fmt(x[x.half == "H2"].iloc[0][col]))
            h1 = s[(s.half == "H1") & s["b_" + ax].ge(0)]
            h2 = s[(s.half == "H2") & s["b_" + ax].ge(0)]
            pop = {"med_net240n": (h1.net240.median(), h2.net240.median()), "hit4": (h1.hit4.mean() * 100, h2.hit4.mean() * 100), "tr_mean": (h1.net.mean(), h2.net.mean())}.get(col)
            out.append(f"| {ax} | " + " | ".join(row) + " | " + ((fmt(pop[0]) + "/" + fmt(pop[1])) if pop else "") + " |")
        out.append("")

    tbl("T1 median(MFE240-MAE240), NATR", sig_ax, SG, "med_net240n", f2)
    tbl("T2 share of signals with price up >= 4 % in 240 min, %", sig_ax, SG, "hit4", f0)
    tbl("T3 R2 mean $ per trade", sig_ax, SG, "tr_mean", f2)
    tbl("T4 R2 sum $", sig_ax, SG, "tr_sum", f0)
    tbl("T5 R2 trades n", sig_ax, SG, "tr_n", f0)
    tbl("T6 median(MFE240-MAE240), NATR", abs_ax, AG, "med_net240n", f2)
    tbl("T7 price up >= 4 % in 240 min, %", abs_ax, AG, "hit4", f0)
    tbl("T8 R2 mean $ per trade", abs_ax, AG, "tr_mean", f2)
    tbl("T9 R2 sum $", abs_ax, AG, "tr_sum", f0)
    tbl("T10 R2 trades n", abs_ax, AG, "tr_n", f0)
    open(f"{OUT}/report/card_matrices.md", "w").write("\n".join(out))
    print("\n".join(out))


def boot():
    rng = np.random.default_rng(807)
    t = s[s.net.notna()].copy()
    days = np.array(sorted(t.date.unique()))
    t["di"] = t.date.map({d: i for i, d in enumerate(days)})

    def run(mask, nb=5000, block=4):
        m = mask(t)
        g, r = t[m], t[~m]
        sg = np.zeros(len(days)); ng = np.zeros(len(days)); sr = np.zeros(len(days)); nr = np.zeros(len(days))
        np.add.at(sg, g.di.values, g.net.values); np.add.at(ng, g.di.values, 1)
        np.add.at(sr, r.di.values, r.net.values); np.add.at(nr, r.di.values, 1)
        nd = len(days); nbk = int(np.ceil(nd / block)); res = []
        for _ in range(nb):
            st = rng.integers(0, nd, nbk)
            idx = ((st[:, None] + np.arange(block)[None, :]) % nd).ravel()[:nd]
            a, b = ng[idx].sum(), nr[idx].sum()
            if a >= 5 and b >= 5:
                res.append(sg[idx].sum() / a - sr[idx].sum() / b)
        return len(g), round(g.net.sum(), 0), round(g.net.mean(), 2), round(g.net.mean() - r.net.mean(), 2), np.round(np.percentile(res, [2.5, 97.5]), 2)

    tests = {"rng_3d high B6-7": lambda x: x.b_rng_3d.isin([5, 6]), "rng_7d high B6-7": lambda x: x.b_rng_7d.isin([5, 6]), "rng_3d low B1-2": lambda x: x.b_rng_3d.isin([0, 1]),
             "rng_7d low B1-2": lambda x: x.b_rng_7d.isin([0, 1]), "mv_24h rise B5-7": lambda x: x.b_mv_24h.isin([4, 5, 6]), "mv_24h flat B4": lambda x: x.b_mv_24h == 3,
             "mv_3d rise B5": lambda x: x.b_mv_3d == 4, "mv_3d strong fall B1-2": lambda x: x.b_mv_3d.isin([0, 1]), "mv_30d strong rise B6-7": lambda x: x.b_mv_30d.isin([5, 6]),
             "mv_30d fall B1-3": lambda x: x.b_mv_30d.isin([0, 1, 2]), "abs_7d low B1-2": lambda x: x.b_abs_7d.isin([0, 1]), "abs_3d high B6-7": lambda x: x.b_abs_3d.isin([5, 6])}
    print("pooled R2 trades", len(t), "mean", round(t.net.mean(), 2))
    for k, f in tests.items():
        print(k, run(f))


if __name__ == "__main__":
    {"matrices": matrices, "boot": boot}[sys.argv[1]]()
