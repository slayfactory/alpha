"""TK-1125 offstop: the label of each (C, setting) without LYN (the primary) next to the registered label with LYN, from `labels-<set>.tsv` written by offstop_read.py.

Glue only: it reads two label files and prints them side by side; «the label moves without LYN» is written when they differ (owner order after PS-1459: «лин не может быть в выборке. это неторгуемо»).
  python -I tools/p42/tk1125/offstop_compare.py <dir holding labels-main.tsv and labels-nolyn.tsv>
"""
import csv
import os
import sys

D = sys.argv[1]
SHORT = {"tight stop above MACD at equal drawdown": "stop above", "MACD above the tight stop at equal drawdown": "MACD above", "partly, toward the stop": "partly, toward stop",
         "partly, toward MACD": "partly, toward MACD", "undecided on 79 days": "undecided"}


def load(name):
    with open(os.path.join(D, name), encoding="utf-8", newline="") as fh:
        return {(r["C"], r["setting"], r["cost"]): r for r in csv.DictReader(fh, delimiter="\t")}


m, n = load("labels-main.tsv"), load("labels-nolyn.tsv")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
print("| C | setting | c1 without LYN (primary) | c1 registered sample, includes LYN (owner: untradeable) | c0 / c2 / c3 without LYN | c0 / c2 / c3 with LYN | the label moves without LYN |")
print("|---|---|---|---|---|---|---|")
for c, rule in (("C2P", "P"), ("C4P", "P"), ("C2", "T"), ("C4", "T")):
    for s in ("default", "best"):
        a, b = n[(c, s, "c1")]["label"], m[(c, s, "c1")]["label"]
        oa = " / ".join(SHORT[n[(c, s, k)]["label"]] for k in ("c0", "c2", "c3"))
        ob = " / ".join(SHORT[m[(c, s, k)]["label"]] for k in ("c0", "c2", "c3"))
        moved = [k for k in ("c0", "c1", "c2", "c3") if n[(c, s, k)]["label"] != m[(c, s, k)]["label"]]
        print("| %s%s | %s | %s | %s | %s | %s | %s |" % (c, " (old reading)" if rule == "T" else "", s, SHORT[a], SHORT[b], oa, ob, ("yes: " + ", ".join(moved)) if moved else "no"))

# the sensitivity rows (PS-1452 / PS-1459 § 3): the primary (LYN out) beside S-coin (LYN, AKE out) and S-part (LYN out and the thin lots out); «the label moves» is written when a sensitivity label differs from the primary of the same (C, cost row)
sens = [(t, load("labels-%s.tsv" % t)) for t in ("scoin", "spart") if os.path.exists(os.path.join(D, "labels-%s.tsv" % t))]
if sens:
    print()
    print("| C | setting | c1 primary (LYN out) | " + " | ".join("c1 %s | c0 / c2 / c3 %s | moves vs primary" % (t, t) for t, _ in sens) + " |")
    print("|---|---|---|" + "---|---|---|" * len(sens))
    for c, rule in (("C2P", "P"), ("C4P", "P"), ("C2", "T"), ("C4", "T")):
        for s in ("default", "best"):
            cells = ["%s%s" % (c, " (old reading)" if rule == "T" else ""), s, SHORT[n[(c, s, "c1")]["label"]]]
            for t, d in sens:
                moved = [k for k in ("c0", "c1", "c2", "c3") if d[(c, s, k)]["label"] != n[(c, s, k)]["label"]]
                cells += [SHORT[d[(c, s, "c1")]["label"]], " / ".join(SHORT[d[(c, s, k)]["label"]] for k in ("c0", "c2", "c3")), ("yes: " + ", ".join(moved)) if moved else "no"]
            print("| " + " | ".join(cells) + " |")
