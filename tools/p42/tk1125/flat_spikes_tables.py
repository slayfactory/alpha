"""TK-1125 flat with spikes: markdown tables for README-run.md from the fsrun CSVs (glue only; all statistics are computed by `alpha-wickfit fsrun`).
Usage: python flat_spikes_tables.py <run dir> <lots A> <lots B> <main|sens>
The «floor» columns (the reachable bar, SPEC § 5.8) are arithmetic on the lot `$`: the random n_F-lot sum has mean n mu and sd sqrt(n s2 (N-n)/(N-1)); the floor = the flagged sum at z = 2.49."""
import csv
import math
import sys

BAR = 2.49


def lots(path):
    with open(path, encoding="utf-8") as f:
        r = csv.DictReader(f, delimiter="\t")
        return [float(x["usd"]) for x in r]


def main():
    d, la, lb, v = sys.argv[1:5]
    u = {"A": lots(la), "B": lots(lb)}
    for m in "AB":
        n = len(u[m])
        mu = sum(u[m]) / n
        s2 = sum((x - mu) ** 2 for x in u[m]) / n
        print(f"\n### Month {m} ({v}): {n} lots, net {sum(u[m]):.2f} $, mean {mu:.3f} $/lot, sd {math.sqrt(s2):.2f} $/lot\n")
        print("| cell | flagged lots (% of lots) | U / R | $ flagged (% of month $) | ratio | z all (p MC) | nested z: half 1 / half 2 | bar floor $ (× random share) | top coin, without it, without top 3 | coins + / − | label |")
        print("|---|---|---|---|---|---|---|---|---|---|---|")
        lab = {}
        for line in open(f"{d}/fsrun-{v}/labels.csv", encoding="utf-8"):
            if line.startswith("#") or line.startswith("cell,") or line.startswith("concept,"):
                continue
            c = line.rstrip("\n").split(",")
            if len(c) >= 8 and c[0].startswith("fs"):
                lab[c[0]] = (c[1], c[3])
        for r in csv.DictReader(open(f"{d}/fsrun-{v}/cells-{m}.csv", encoding="utf-8")):
            if r["role"] != "flag":
                continue
            nf = int(r["flagged"])
            e = nf * mu
            sd = math.sqrt(nf * s2 * (n - nf) / (n - 1))
            floor = e + BAR * sd
            la_, lb_ = lab.get(r["cell"], ("?", "?"))
            label = la_ if m == "A" else lb_
            print(
                f"| `{r['cell']}` | {nf} ({r['pct_lots']} %) | {r['unknown']} / {r['refused']} | {r['usd_flagged']} ({r['pct_usd']} %) | {r['ratio']} | {r['z']} ({r['p_mc']}) | "
                f"{r['half1_z']} / {r['half2_z']} | {floor:.0f} ({floor / e:.1f}×) | {r['top_coin']} {r['top_coin_usd']}, {r['loo1_usd']}, {r['loo3_usd']} | {r['coins_pos']} / {r['coins_neg']} | {label} |"
            )
        print("\n| cell | size-up Δ$ (m = 2), % of month $ | KEEP as walked $ (%) | KEEP flagged only $ (%) | one-fill losers flagged (n, $) | max Jaccard (cell) | source-fail lots flagged |")
        print("|---|---|---|---|---|---|---|")
        for r in csv.DictReader(open(f"{d}/fsrun-{v}/cells-{m}.csv", encoding="utf-8")):
            if r["role"] != "flag":
                continue
            print(
                f"| `{r['cell']}` | {r['sizeup_usd']} ({r['sizeup_pct']} %) | {r['keep_walked_usd']} ({r['keep_walked_pct']} %) | {r['keep_flagged_usd']} ({r['keep_flagged_pct']} %) | "
                f"{r['losers_flagged']}, {r['losers_flagged_usd']} | {r['max_j']} (`{r['max_j_cell']}`) | {r['source_fail_flagged']} |"
            )
        print("\n| reference cell | role | lots kept | $ | % of month $ | ratio | z all |")
        print("|---|---|---|---|---|---|---|")
        for r in csv.DictReader(open(f"{d}/fsrun-{v}/cells-{m}.csv", encoding="utf-8")):
            if r["role"] == "flag":
                continue
            print(f"| `{r['cell']}` | {r['role']} | {r['flagged']} | {r['usd_flagged']} | {r['pct_usd']} % | {r['ratio']} | {r['z']} |")


main()
