# Glue: TK-1125 H-590, the markdown tables of `wait-engine/tables.md` from the stored outputs of `book hold --by-step`. Prints markdown.
# Computes nothing but the unit (% of the 500 $ deposit, $ / 5).
# python -I tools/p42/tk1125/wait-engine/table.py kb/task/TK-1125/wait-engine > kb/task/TK-1125/wait-engine/tables.md
import csv
import sys

D = sys.argv[1]
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
NAMES = {
    "live": "live",
    "w244": "wait 0.244",
    "w100": "wait 0.1",
    "w366": "wait 0.366",
    "w500": "wait 0.5",
    "held4": "0.244 held sends, released by bn=4",
    "hd4": "no mark: hd=4",
    "bn4": "no mark: bn=4",
}
SETS = (("all", "Every contract"), ("fine", "Fine step"), ("coarse", "Coarse step"))


def rows(path):
    with open(path, encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def name(kind):
    if kind.startswith("step-"):
        return "**live fine + " + NAMES[kind[5:]] + " coarse**"
    return NAMES[kind]


def table(head, body):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(x) + " |" for x in body]
    return "\n".join(out)


def money(x, plus=False):
    return f"{float(x):+.0f}" if plus else f"{float(x):.0f}"


def pct(x):
    return f"{float(x) / 5:.0f}"


def main_table(d, set_):
    t = f"{D}/f{d}"
    stops = {(x["set"], x["side"], x["kind"]): x for x in rows(f"{t}/hold-stop1s.tsv")}
    all_rows = rows(f"{t}/hold-rows.tsv")
    side = {(x["set"], x["side"], x["kind"]): x for x in all_rows}
    cuts = {(x["set"], x["kind"], x["cut"]): x for x in rows(f"{t}/hold-cuts.tsv")}
    body = []
    for r in all_rows:
        if r["set"] != set_ or r["side"] != "all":
            continue
        k = r["kind"]
        if set_ != "all" and k.startswith("step-"):
            continue
        q = stops[set_, "all", k]
        diff = "-" if k == "live" else f"{money(r['d_vs_0'], True)} [{money(r['cd_lo'], True)} .. {money(r['cd_hi'], True)}]"
        body.append([
            name(k), money(r["usd"]), pct(r["usd"]), money(r["dd_usd"]), f"{float(r['sharpe']):.1f}", f"{float(r['trades']):.0f}",
            f"{100 * float(r['won']):.0f}", f"{float(r['plus_over_minus']):.2f}", f"{float(r['worst_usd']):.1f}",
            f"{float(q['stops_100ms']):.0f} / {float(q['stops_1s']):.0f}",
            f"{money(r['oct_usd'])} / {money(r['nov_usd'])} / {money(r['dec_usd'])}",
            f"{money(side[set_, 'long', k]['usd'])} / {money(side[set_, 'short', k]['usd'])}",
            money(cuts[set_, k, "best3"]["usd"]), money(cuts[set_, k, "evening"]["usd"]), diff,
        ])
    head = ["row", "$", "% of 500", "fall $", "Sharpe", "trades", "won %", "plus/minus", "worst $", "stopped 0.1 / 1 s",
            "Oct / Nov / Dec $", "long / short $", "without 3 best coins $", "without 23.10 evening $", "less live $ [95 % coin-days]"]
    return table(head, body)


def plain(d, file, cols, keep=lambda x: True):
    body = []
    for x in rows(f"{D}/f{d}/{file}"):
        if not keep(x):
            continue
        out = []
        for c in cols:
            v = x[c]
            if c in ("kind",):
                v = name(v)
            elif c not in ("set", "cut", "coins", "step", "when", "by", "what", "rank", "cell"):
                v = "-" if v == "-" else f"{float(v):.2f}" if "a_lot" in c else f"{float(v):.0f}"
            out.append(v)
        body.append(out)
    return table(cols, body)


print("# H-590 tables (a grid = four grids / 4; $ on one 500 $ deposit; seen days 1 Oct - 18 Dec)\n")
for d in (4, 5, 6):
    for set_, title in SETS:
        print(f"## Flight {d} ms, {title.lower()}\n")
        print(main_table(d, set_) + "\n")
print("## The named row against live on the fine step alone (each on its own deposit)\n")
for d in (4, 5, 6):
    print(f"Flight {d} ms\n")
    print(plain(d, "hold-against-fine.tsv", ["kind", "usd", "pct", "dd_usd", "live_fine_usd", "live_fine_pct", "live_fine_dd", "diff", "cd_lo", "cd_hi", "d_lo", "d_hi"],
                lambda x: x["kind"].startswith("step-") or x["kind"] == "live") + "\n")
print("## The two steps inside one deposit, flight 4 ms\n")
print(plain(4, "hold-parts.tsv", ["kind", "step", "when", "lots", "usd", "r", "model_usd", "usd_a_lot", "model_usd_a_lot"],
            lambda x: x["kind"] in ("live", "step-w244", "step-hd4", "step-bn4", "step-held4")) + "\n")
print("## Lots with no room on the deposit, flight 4 ms\n")
print(plain(4, "hold-refused.tsv", ["set", "kind", "lots", "granted", "refused", "usd_granted", "usd_refused"]) + "\n")
print("## Without the evening and each book's three best coins, live cut the same way (flight 4 ms)\n")
print(plain(4, "hold-cuts.tsv", ["set", "kind", "cut", "usd", "dd_usd", "live_usd", "live_dd", "diff", "cd_lo", "cd_hi", "coins"],
            lambda x: x["kind"] in ("step-w244", "w244", "step-hd4")) + "\n")
print("## Coins and coin-hours behind the named row against live, every contract, flight 4 ms\n")
print(plain(4, "hold-attack.tsv", ["set", "kind", "by", "rank", "what", "usd_diff"], lambda x: x["set"] == "all" and x["kind"] == "step-w244"))
