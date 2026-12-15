#!/usr/bin/env python3
"""TK-1111 step 0d: the `rf` titration from the stored RET dumps (R3a K0N, R3b K5N), read with `alpha breakout xnull --titrate`.

usage: titration.py <titration.tsv of r3a> <titration.tsv of r3b> <out dir>
Per exit config (s, t_low, t_high, rk, rf; bm 1, a 2, rr 2 = the base trail and breakeven) the box with the base portfolio keys busy 1, fu 1, p 3:
`flat` when the box stands for 216 variants (the whole numeric rectangle of p 3 / 5, so it holds the base portfolio config c 5, m 3, mm 60, s_glob 4, ww 60), otherwise the
box of the corner (the portfolio keys bind there: rf 0 boxes hold 36 / 72 variants) and the row is labelled so.
Money: % of the 500 $ deposit, one place, no leverage, engine fills E; the 16 monthly buckets 2025-08 ... 2026-11 and the 17th (read days 14.11 - 10.12) apart.
Out: <out>/titration.csv (one row per line and exit config), <out>/titration.md (the tables)."""
import csv
import os
import sys

MONTHS = [f"2025-{m:02d}" for m in range(8, 13)] + [f"2026-{m:02d}" for m in range(1, 12)]
BASE_RF = "0.2"


def rows(path, line):
    out = {}
    for r in csv.DictReader(open(path, encoding="utf-8"), delimiter="\t"):
        d = dict(t.split("=", 1) for t in r["description"].split() if "=" in t)
        if (d.get("busy"), d.get("fu"), d.get("p")) != ("1", "1", "3"):
            continue
        nets = [float(x) for x in r["nets_17"].split(";")]
        key = (d["s"], d["t_low"], d["t_high"], d["rk"], d["rf"])
        if key in out:
            continue  # the first box of the corner (lowest id)
        out[key] = dict(line=line, s=d["s"], t_low=d["t_low"], t_high=d["t_high"], rk=d["rk"], rf=d["rf"], cells=int(r["cells"]), flat=int(r["cells"]) >= 216, id=int(r["id"]),
                        nets=nets, stops=(int(r["stops_n"]), float(r["stops_sum"])), small=(int(r["small_n"]), float(r["small_sum"])), wins=(int(r["wins_n"]), float(r["wins_sum"])),
                        unres=int(r["unres"]))
    return out


def line_stats(x):
    m16 = x["nets"][:16]
    return dict(sum16=sum(m16), pp=sum(m16) / 16.0, worst=min(m16), below0=sum(1 for v in m16 if v < 0), best=max(m16), d17=x["nets"][16])


def main():
    a, b, out = sys.argv[1:4]
    os.makedirs(out, exist_ok=True)
    data = {"K0N": rows(a, "K0N"), "K5N": rows(b, "K5N")}
    with open(os.path.join(out, "titration.csv"), "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["line", "s", "t_low", "t_high", "rk", "rf", "box_cells", "flat_holds_base_portfolio", "variant_id", "pp_a_month_16", "sum16", "worst_month", "months_below_0_of_16", "best_month", "bucket17",
                    "stops_n", "stops_sum", "small_n", "small_sum", "wins_n", "wins_sum", "unres"] + MONTHS)
        for ln, d in data.items():
            for key in sorted(d, key=lambda k: (k[0], k[1], k[2], k[3], float(k[4]))):
                x = d[key]
                st = line_stats(x)
                w.writerow([ln, x["s"], x["t_low"], x["t_high"], x["rk"], x["rf"], x["cells"], int(x["flat"]), x["id"], f"{st['pp']:.2f}", f"{st['sum16']:.2f}", f"{st['worst']:.2f}", st["below0"],
                            f"{st['best']:.2f}", f"{st['d17']:.2f}", x["stops"][0], f"{x['stops'][1]:.2f}", x["small"][0], f"{x['small'][1]:.2f}", x["wins"][0], f"{x['wins'][1]:.2f}", x["unres"]]
                           + [f"{v:.2f}" for v in x["nets"][:16]])
    md = ["# TK-1111 step 0d — the `rf` titration from the stored RET dumps\n",
          "Unit: % of the 500 $ deposit, one place, no leverage, engine fills E (the grid's own sum; E + Δ not in these rows); 16 monthly buckets 2025-08 … 2026-11, the 17th (14.11 – 10.12) apart. "
          "Base trail and breakeven (`bm 1 a 2 rr 2`), base portfolio keys (the box of busy 1, fu 1, p 3; `flat` = the box stands for all 216 variants of p 3 / 5, so it holds the base config). "
          "The first column per block is the pp a month = Σ of the 16 buckets ÷ 16, always beside the monthly list below it. Found on seen data; 16 buckets, one realization each.\n"]
    for ln, d in data.items():
        blocks = sorted({(k[0], k[1], k[2]) for k in d})
        for (s, tl, th) in blocks:
            md.append(f"\n## {ln}: s {s}, t_low {tl}, t_high {th}\n")
            md.append("| rf (rk) | box | pp a month (Σ16) | vs rf 0.2 | worst month | months < 0 of 16 | stops n · Σ | small minuses n · Σ | wins n · Σ | 17th bucket |")
            md.append("|---|---|---|---|---|---|---|---|---|---|")
            ref = d.get((s, tl, th, "1", BASE_RF))
            refs = line_stats(ref)["sum16"] if ref else None
            ks = sorted([k for k in d if (k[0], k[1], k[2]) == (s, tl, th)], key=lambda k: (float(k[4]), k[3]))
            for k in ks:
                x = d[k]
                st = line_stats(x)
                dv = f"{(st['sum16'] - refs) / 16.0:+.2f}" if refs is not None else "nc"
                md.append(f"| {x['rf']} ({x['rk']}) | {'flat' if x['flat'] else 'corner ' + str(x['cells'])} | {st['pp']:.2f} ({st['sum16']:.1f}) | {dv} | {st['worst']:.2f} | {st['below0']} | "
                          f"{x['stops'][0]} · {x['stops'][1]:.2f} | {x['small'][0]} · {x['small'][1]:.2f} | {x['wins'][0]} · {x['wins'][1]:.2f} | {st['d17']:+.2f} |")
            md.append("\nMonthly nets (the 16 buckets), same rows:\n")
            md.append("| rf (rk) | " + " | ".join(m[2:] for m in MONTHS) + " |")
            md.append("|---|" + "---|" * 16)
            for k in ks:
                x = d[k]
                md.append(f"| {x['rf']} ({x['rk']}) | " + " | ".join(f"{v:.2f}" for v in x["nets"][:16]) + " |")
    open(os.path.join(out, "titration.md"), "w", encoding="utf-8", newline="\n").write("\n".join(md) + "\n")
    n = sum(len(v) for v in data.values())
    print(f"rows {n} (K0N {len(data['K0N'])}, K5N {len(data['K5N'])}); flat {sum(1 for v in data.values() for x in v.values() if x['flat'])}")


main()
