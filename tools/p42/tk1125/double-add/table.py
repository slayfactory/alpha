# Glue: TK-1125 H-641. Lays out the reader's rows.tsv / months.tsv as markdown; every number is the reader's, none is computed.
# usage: python table.py <dir with rows.tsv and months.tsv> <main | sides | months | control>, or <dir with count.tsv> count
import csv, sys

d, what = sys.argv[1], sys.argv[2]
if what == "count":
    print("| range | point, stops | side | lots that get there (of dealt) | back to entry % | way, % of price [3-day band] | way, stops | net of taker fees | net of fees and book depth | at the engine's book | post-only filled % | post-only net [band] |")
    print("|" + "---|" * 12)
    for r in csv.DictReader(open(d + "/count.tsv", encoding="utf-8"), delimiter="\t"):
        f = lambda k: f"{float(r[k]):+.2f}"
        rg = "Feb-Jul" if r["range"].startswith("2026-02") else "Oct-Dec"
        print(f"| {rg} | +{r['k']} | {r['side']} | {float(r['reach']):.0f} of {float(r['lots_dealt']):.0f} | {float(r['back_to_entry_pct']):.0f} | {f('way_pct')} [{f('way_p5')} .. {f('way_p95')}] | {f('way_stops')} | {f('fees_net_pct')} | {f('slip_net_pct')} | {f('book_net_pct')} | {float(r['post_filled_pct']):.0f} | {f('post_net_pct')} [{f('post_p5')} .. {f('post_p95')}] |")
    sys.exit()
rows = list(csv.DictReader(open(d + "/rows.tsv", encoding="utf-8"), delimiter="\t"))
RANGES = [("February - July", "2026-02-01_2026-07-31"), ("October - December", "2026-10-01_2026-12-18")]


def get(rg, name, side="all"):
    return next((r for r in rows if r["range"].startswith(rg[:10]) and r["row"] == name and r["side"] == side), None)


names = list(dict.fromkeys(r["row"] for r in rows))
plain = [n for n in names if n == "version 4" or (("market |" in n or "post-only |" in n) and "engine" not in n and not n.startswith("control"))]
SHOWN = ["version 4", "+0.5 half | post-only | stop at risk | third sold", "+0.5 half | post-only | stop at entry | third sold",
         "+0.5 half | market | stop at risk | third sold", "+1 half | post-only | stop at risk | third sold"]


def n(x, f="{:.0f}"):
    return f.format(float(x)) if x not in (None, "") else "-"


if what == "main":
    for title, rg in RANGES:
        print(f"\n**{title}** (ruler: the larger version 4 at the row's bad case, deposit held to 500 / 1 000 $; share = redraws the row beats it)\n")
        print("| row | $ | fall % | rr | bad % | won % | worst $ | run | adds | add $ | first part's change $ | most out $ | no top 10 $ | no best coin $ | ruler 500 $ (share %) | ruler 1 000 $ (share %) |")
        print("|" + "---|" * 16)
        for name in plain:
            r = get(rg, name)
            if not r:
                continue
            v4 = name == "version 4"
            r5 = "-" if v4 else f"{n(r['k500_usd'])} ({n(r['paired500'])})"
            r1 = "-" if v4 else f"{n(r['k1000_usd'])} ({n(r['paired1000'])})"
            print(f"| {name.replace(' | ', ', ')} | {n(r['usd'])} | {n(r['fall_pct'], '{:.2f}')} | {n(r['rr'], '{:.2f}')} | {n(r['bad_pct'], '{:.2f}')} | {n(r['won'], '{:.1f}')} | {n(r['worst'])} | {r['losing_run']} | {n(r['adds'])} | {n(r['add_usd'])} | {n(r['first_change_usd'])} | {n(r['most_out'])} | {n(r['no_top10_usd'])} | {n(r['no_best_coin_usd'])} | {r5} | {r1} |")
elif what == "sides":
    print("| row | range | all $ / fall % | long $ / fall % | short $ / fall % | still-coin long $ / fall % |")
    print("|---|---|---|---|---|---|")
    for name in SHOWN:
        for title, rg in RANGES:
            c = []
            for side in ["all", "long", "short", "still long"]:
                r = get(rg, name, side)
                c.append(f"{n(r['usd'])} / {n(r['fall_pct'], '{:.1f}')}" if r else "-")
            print(f"| {name.replace(' | ', ', ')} | {title} | " + " | ".join(c) + " |")
elif what == "months":
    m = list(csv.DictReader(open(d + "/months.tsv", encoding="utf-8"), delimiter="\t"))
    keys = list(dict.fromkeys((r["range"][:10], r["month"]) for r in m))
    print("| row | " + " | ".join(f"month {k[1]}" + (" (Oct range)" if k[0] == "2026-10-01" else "") for k in keys) + " |")
    print("|" + "---|" * (len(keys) + 1))
    for name in SHOWN:
        vals = []
        for k in keys:
            v = next((r["usd"] for r in m if r["row"] == name and r["side"] == "all" and (r["range"][:10], r["month"]) == k), None)
            vals.append(n(v))
        print(f"| {name.replace(' | ', ', ')} | " + " | ".join(vals) + " |")
else:
    print("| row | range | $ | fall % | rr | add $ |")
    print("|---|---|---|---|---|---|")
    for name in names:
        if name.startswith("control") or "engine" in name:
            for title, rg in RANGES:
                r = get(rg, name)
                if r:
                    print(f"| {name.replace(' | ', ', ')} | {title} | {n(r['usd'])} | {n(r['fall_pct'], '{:.1f}')} | {n(r['rr'], '{:.2f}')} | {n(r['add_usd'])} |")
