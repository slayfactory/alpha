#!/usr/bin/env python3
"""TK-1125 R1 · the pooled bps / $ phrases of the README as per-coin numbers in % of the coin's own capital ($ last). Owner: «все нужно в ПРОЦЕНТАХ!»; the verifier found «29.6 → 3.1 bps», «−830 $ against +200 $» and «−2 710 bps» pooled.
Reads the raw runs of srv (`run-grid.npz`, `run-fine.npz`; not in git), the E1 base fills (`fills-base.csv.gz`) and the best cell's per-coin csv for the fixed capital of a coin (`capital`, the same for every cell; `wick_r1_agg.fixed_capital`).
usage: python wick_r1_percent.py <dir with run-*.npz> <ref dir with fills-base.csv.gz> <best-cell-per-coin.csv> <out.md>
Output: the numbers of the README phrases, each as: median over the coins [min .. max], counts of coins, then the pooled $ in brackets."""
import sys

import numpy as np
import pandas as pd

POS = 500.0
UAI = "UAIUSDT"
CELL_MATCH, CELL_BEST = "tau20s-H1s", "tau5s-H8s"


def load(path):
    z = np.load(path, allow_pickle=True)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    syms = z["syms"]
    F["sym"] = [str(syms[int(c)]) for c in F.coin]
    F["usd"] = F.net * POS / 1e4
    return F, [str(x) for x in z["cfgs"]]


def per_coin(F, cap, mask=None):
    """-> DataFrame by coin: fills, usd, net_pct (of the coin's capital), per_fill_pct (the net % over the month / fills)."""
    G = F if mask is None else F[mask]
    g = G.groupby("sym").agg(fills=("usd", "size"), usd=("usd", "sum"))
    g["net_pct"] = g.usd / cap.reindex(g.index) * 100
    g["per_fill_pct"] = g.net_pct / g.fills
    return g


def rng(s, nd=2):
    s = s.dropna()
    return f"median {s.median():.{nd}f} [{s.min():.{nd}f} .. {s.max():.{nd}f}] over {len(s)} coins"


def main(rund, refd, bestcsv, out):
    cap = pd.read_csv(bestcsv).set_index("coin").capital.astype(float)
    Fg, ng = load(f"{rund}/run-grid.npz")
    Ff, nf = load(f"{rund}/run-fine.npz")
    M = Fg[Fg.cfg == ng.index(CELL_MATCH)]
    B = Ff[Ff.cfg == nf.index(CELL_BEST)]
    bf = pd.read_csv(f"{refd}/fills-base.csv.gz")
    bf["sym"] = bf.coin
    bf["usd"] = bf.net_bps * POS / 1e4
    L = ["# R1 · the pooled phrases of the README as per-coin numbers (% of the coin's own fixed capital; $ last)", "", f"capital per coin = `capital` of `best-cell-per-coin.csv` (the E1 base capital; coins the base did not trade: the largest realised capital over the cells); position 500 $; matched cell = {CELL_MATCH}, best cell = {CELL_BEST}.", ""]
    # 1. net per fill outside UAI: base against the matched cell
    pb, pm = per_coin(bf, cap, bf.sym != UAI), per_coin(M, cap, M.sym != UAI)
    both = pb.index.intersection(pm.index)
    L += [f"## 1. Net per fill outside UAI, base → {CELL_MATCH} (per coin, % of the coin's capital)",
          f"- the coin's month, net % of capital: base {rng(pb.net_pct.reindex(both))}; cell {rng(pm.net_pct.reindex(both))}",
          f"- the coin's net % of capital per fill (month / fills): base {rng(pb.per_fill_pct.reindex(both), 4)}; cell {rng(pm.per_fill_pct.reindex(both), 4)}",
          f"- lower per fill in the cell on {int((pm.per_fill_pct.reindex(both) < pb.per_fill_pct.reindex(both)).sum())} of {len(both)} coins traded by both; month net % lower on {int((pm.net_pct.reindex(both) < pb.net_pct.reindex(both)).sum())} of {len(both)}",
          f"- fills outside UAI: base {int(pb.fills.sum())} on {len(pb)} coins, cell {int(pm.fills.sum())} on {len(pm)} coins",
          f"- (pooled, for the old figure: {bf[bf.sym != UAI].net_bps.mean():.1f} → {M[M.sym != UAI].net.mean():.1f} bps a fill = {bf[bf.sym != UAI].usd.mean():.2f} → {M[M.sym != UAI].usd.mean():.2f} $ a fill; {pb.usd.sum():.0f} → {pm.usd.sum():.0f} $ outside UAI)", ""]
    # 2. rungs of the matched cell against the base
    L += [f"## 2. Rungs, base → {CELL_MATCH}"]
    for lab, sel in (("rung 9 (the deepest)", lambda x: x.rung == 9), ("rungs 0-1 (the nearest two)", lambda x: x.rung <= 1)):
        rb, rm = per_coin(bf, cap, sel(bf)), per_coin(M, cap, sel(M))
        L.append(f"- {lab}: fills base {int(rb.fills.sum())} on {len(rb)} coins → cell {int(rm.fills.sum())} on {len(rm)} coins; net % of capital by coin: base {rng(rb.net_pct)}; cell {rng(rm.net_pct)}; "
                 f"negative on {int((rb.net_pct < 0).sum())} of {len(rb)} coins in the base, {int((rm.net_pct < 0).sum())} of {len(rm)} in the cell (pooled {rb.usd.sum():+.0f} → {rm.usd.sum():+.0f} $)")
    L.append("")
    # 3. UAI in the best cell
    U = B[B.sym == UAI].copy()
    cu = float(cap[UAI])
    U["day"] = pd.to_datetime(U.t_in, unit="ms").dt.strftime("%d.%m")
    day = U.groupby("day").usd.sum().sort_values()
    w = U.loc[U.net.idxmin()]
    L += [f"## 3. UAI in {CELL_BEST} (capital {cu:.0f} $)",
          f"- the month: {U.usd.sum() / cu * 100:+.1f} % of capital ({U.usd.sum():+.0f} $), {len(U)} fills",
          "- the three worst entry days (UTC): " + "; ".join(f"{d} {v / cu * 100:+.1f} % of capital ({v:+.0f} $)" for d, v in day.head(3).items()),
          f"- the worst fill: {w.net / 100:+.1f} % of its position ({w.net:+.0f} bps) = {w.usd / cu * 100:+.1f} % of the coin's capital ({w.usd:+.1f} $)", ""]
    open(out, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(*sys.argv[1:5])
