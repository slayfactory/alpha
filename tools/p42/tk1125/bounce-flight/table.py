# Glue: TK-1125 H-582, the markdown tables of `bounce-flight.md` from the stored outputs of `book hold` (rows, stop1s, lots), of cuts.sh and
# of `book stick-share`. Prints markdown. Computes nothing but the unit (% of the 500 $ deposit, $ / 5).
# python -I tools/p42/tk1125/bounce-flight/table.py kb/task/TK-1125/bounce-flight > kb/task/TK-1125/bounce-flight/tables.md
import csv
import sys

D = sys.argv[1]
FLIGHTS = (2, 4, 8, 12, 20)
KINDS = (("b050", "0.5"), ("b100", "1"), ("b150", "1.5"), ("b200", "2 (live's)"), ("b300", "3"))


def rows(path, names=None):
    with open(path, encoding="utf-8") as f:
        r = csv.reader(f, delimiter="\t")
        head = names or next(r)
        return [dict(zip(head, x)) for x in r]


def pct(x, plus=False):
    v = float(x) / 5
    return f"{v:+.0f}" if plus else f"{v:.0f}"


def table(head, body):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(x) + " |" for x in body]
    return "\n".join(out)


def key(x):
    return x["set"], x["side"], x["kind"], int(x["d_ms"])


hold, stops, lots = {}, {}, {}
for d in FLIGHTS:
    for store, name in ((hold, "hold-rows"), (stops, "hold-stop1s"), (lots, "hold-lots")):
        for x in rows(f"{D}/f{d}/{name}.tsv"):
            store[key(x)] = x
place = {(x["set"], x["cell"], x["side"], x["tip"]): x for x in rows(f"{D}/place.tsv")}
with open(f"{D}/f{FLIGHTS[0]}/hold-rows.tsv", encoding="utf-8") as f:
    HEAD = f.readline().rstrip("\n").split("\t")
cuts = {}
for x in rows(f"{D}/cuts.tsv", ["cut", "d", "coins"] + HEAD):
    cuts[x["cut"], x["set"], x["kind"], int(x["d"])] = x

for s, title, place_set in (("fine", "Fine step", "fine"), ("all", "Every contract", "every")):
    main, more, cut, moved = [], [], [], []
    for d in FLIGHTS:
        for k, name in KINDS:
            r = hold[s, "all", k, d]
            base = k == "b200"
            diff = "-" if base else f"{pct(r['d_vs_0'], 1)} [{pct(r['d_lo'], 1)}; {pct(r['d_hi'], 1)}]; [{pct(r['cd_lo'], 1)}; {pct(r['cd_hi'], 1)}]"
            label = f"{name}, {d}"
            main.append([
                label, f"{float(r['trades']):.0f}", pct(r["usd"]), f"{float(r['dd_usd']) / 5:.1f}", pct(r["usd_at_dd_of_0"]),
                f"{float(r['sharpe']):.1f}", f"{100 * float(r['won']):.0f}", f"{float(r['plus_over_minus']):.2f}", f"{float(r['worst_usd']):.1f}",
                f"{pct(hold[s, 'long', k, d]['usd'])}/{pct(hold[s, 'short', k, d]['usd'])}",
                f"{pct(r['oct_usd'])}/{pct(r['nov_usd'])}/{pct(r['dec_usd'])}", diff,
            ])
            cell = "live" if base else k
            shares = []
            for tip in ("half", "whole"):
                p = place[f"{place_set}{d}", cell, "all", tip]
                shares.append("/".join(f"{float(p[c]):.0f}" for c in ("of100_fifth", "of100_quarter", "of100_third")))
            q = stops[s, "all", k, d]
            more.append([
                label, shares[0], shares[1], f"{float(q['stops_1s']):.0f} of {float(q['lots']):.0f}",
                f"{float(r['mfe_r']):.2f}/{float(r['mae_r']):.2f}",
            ])
            eve, best = cuts["eve", s, k, d], cuts[f"best3-{k}", s, k, d]
            line = [label]
            for c in (eve, best):
                line += [pct(c["usd"]), f"{float(c['dd_usd']) / 5:.1f}", pct(c["usd_at_dd_of_0"])]
                line.append("-" if base else f"{pct(c['d_vs_0'], 1)} [{pct(c['d_lo'], 1)}; {pct(c['d_hi'], 1)}]; [{pct(c['cd_lo'], 1)}; {pct(c['cd_hi'], 1)}]")
            line.append(best["coins"].replace("USDT", ""))
            cut.append(line)
            if not base:
                m = lots[s, "all", k, d]
                moved.append([label] + [f"{float(m[c]):.0f}" for c in ("taken", "kept", "new", "lost")] + [f"{float(m[c]):+.0f}" for c in ("kept_r", "kept_r_at_0", "new_r", "lost_r")])
    print(f"## {title}\n")
    print("`%` of one 500 $ deposit, mean of four grids. The difference is to the 2 % bounce at the same flight: points of %, [3-day blocks]; [coin-days].\n")
    print(table(["bounce %, flight ms", "lots", "%", "fall %", "% at live's fall", "Sharpe", "won", "+/-", "worst $", "long/short %", "Oct/Nov/Dec %", "minus 2 % bounce"], main))
    print("\nPlace of the fill (walked lots, before the 500 $ limit): share of fills with 1/5, 1/4, 1/3 of the stick or less left beyond them, of 100.\n")
    print(table(["bounce %, flight ms", "tip A 5th/4th/3rd", "tip B", "lots stopped within 1 s", "MFE/MAE R"], more))
    print("\nWithout the evening 23.10 19:55 - 24.10 01:30 UTC, and without the row's three best coins (the 2 % row loses the same coins).\n")
    print(table(["bounce %, flight ms", "no eve %", "fall %", "at live's", "no eve: minus 2 %", "no 3 coins %", "fall %", "at live's", "no 3 coins: minus 2 %", "the coins"], cut))
    print("\nAgainst the 2 % bounce, lots a grid (one episode = coin, side, fills within 60 s) and R (5 $).\n")
    print(table(["bounce %, flight ms", "lots", "kept", "new", "lost", "kept R", "the same at 2 % R", "new R", "lost R"], moved))
    print()
