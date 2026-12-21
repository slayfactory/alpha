#!/usr/bin/env python3
"""TK-1125 retune run M: the report `run-m.md` from the TSVs that `alpha-wickentry retune ladder-tables --run m` wrote. FORMAT ONLY: no arithmetic here (В-339): every number is read from a TSV and printed as it is.
usage: md_m.py <ladder-tables dir> <out run-m.md>
"""
import csv
import os
import sys

d = sys.argv[1].rstrip("/") + "/"
out = sys.argv[2]
md = []


def rd(name):
    p = d + name
    if not os.path.exists(p):
        return None
    with open(p, newline="", encoding="utf-8") as f:
        return [r for r in csv.reader(f, delimiter="\t") if r]


def P(s=""):
    md.append(s)


def table(name, title, note=""):
    t = rd(name)
    P("### " + title + " (`" + name + "`)")
    if note:
        P(note)
    if not t:
        P("(no file)")
        P("")
        return
    P("| " + " | ".join(t[0]) + " |")
    P("|" + "---|" * len(t[0]))
    for r in t[1:]:
        P("| " + " | ".join(r) + " |")
    P("")


P("# TK-1125 retune run M: the limit ladder past the edges of run L (tables M1 - M6 of PS-1437 / PS-1438)")
P("")
P("Format only: every number is a column of a TSV written by `alpha-wickentry retune ladder-tables --run m`.")
P("")
table("m-reading.tsv", "The reading by the rule written in advance (a label, no winner)")
table("m-summary.tsv", "Counts")
table("checks.tsv", "Checks")
table("equality.tsv", "Equality of the re-run rows with run J / K / L (PS-1437 «Equality»)")
table("bars.tsv", "Bars")
table("m1.tsv", "M1 gain over run L's 373 and 245, WITH and WITHOUT (e)")
table("m1-refs.tsv", "M1 control rows (centre, re-run 373 / 245, 183, 2874)")
table("m2.tsv", "M2 plateau reading (gain > Y)")
table("m2-neighbours.tsv", "M2 the one-step neighbours of M*")
table("m2-refs.tsv", "M2 Y of 373 on this grid")
table("m3.tsv", "M3 paired ln 13 / 15 against 11")
table("m3-deep.tsv", "M3 lots filled at rung index >= 11 per phase (F6)")
table("m3-triples.tsv", "M3 per triple (ls, lr, cap), with the ln cells that (e) removes")
table("m4.tsv", "M4 top 5 distinct books by S_own")
table("m4-edges.tsv", "M4 edge rule (cap order none - 12 - 8)")
table("m4-cap.tsv", "M4 where the cap binds and the cap twins")
table("m5.tsv", "M5 marked drawdown and margin labels (dump pass)")
table("m6.tsv", "M6 month concentration")
table("m6-gain.tsv", "M6 gain by month")
table("m6-counts.tsv", "M6 counts and the label")
table("top-s.tsv", "Top distinct books by S (WITH the bars)")
table("top-own.tsv", "Top distinct books by S_own")
table("pair-ls-lr.tsv", "Best S by ls x lr (eligible)")
table("pair-ln-cap.tsv", "Best S by ln x cap (eligible)")
table("levels.tsv", "S by level of each axis")
table("speed.tsv", "Speed")
with open(out, "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(md) + "\n")
print("wrote", out, len(md), "lines")
