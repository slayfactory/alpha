"""TK-1125 MACD on 0.1-s bars + rule P: the labels of the reading rule (PS-1455 s 5, PS-1456 A1 - A4, PS-1457 R1) from the printed tables.

Glue only: every number is read from `combos-cells-<host>.tsv` written by `retune combos-tables` (Rust); this script applies the label rules written before
the run and prints the numbers it used. No new statistic is computed here except the difference of two printed percentages (the 10-point rule).

  python -I tools/p42/tk1125/macd_bar_read.py <result dir>     (<result dir>/tables/<set>/<view>/combos-cells-<host>.tsv, set = main | coinout, view = c0|c1|c2-vs250)
"""
import csv
import sys

ROOT = sys.argv[1]
HOSTS = ("H-J", "H-H")
COMBOS = ("C1", "C2", "C3", "C4", "C2T", "C4T")
RULE = {"C1": "R", "C3": "R", "C2": "P", "C4": "P", "C2T": "T", "C4T": "T"}
XS = (("a", "mw100", "(a) 0.1 s, 2/39/15"), ("b", "mw100x2.5", "(b) 0.1 s, 5/98/38"))


def load(sset, view):
    out = {}
    for h in HOSTS:
        p = "%s/tables/%s/%s-vs250/combos-cells-%s.tsv" % (ROOT, sset, view, h)
        rows = list(csv.DictReader(open(p, encoding="utf-8"), delimiter="\t"))
        d = {}
        for r in rows:
            if r["role"] == "combo0":
                d[(r["combo"], "c")] = r
            elif r["role"] == "combo":
                d[(r["combo"], "a" if r["stop"] == "mw100" else "b")] = r
        out[h] = d
    return out


def f(r, k):
    try:
        return float(r[k])
    except (ValueError, KeyError):
        return float("nan")


def money(d, combo, x):
    """The money label of PS-1455 s 5 for (combo, X) on one host: above / partly / 250ms / band, with the two B1 and D words."""
    r, c = d[(combo, x)], d[(combo, "c")]
    tl = r["twin_label"]
    b1, dd = r["twin_b1"], r["twin_dd"]
    if tl in ("supports", "dd-lower"):
        return "above", tl, b1, dd
    if tl == "partly":
        return "partly", tl, b1, dd
    return "band", tl, b1, dd


def money_combo(L, combo, x):
    """The combo label over both hosts: 250 ms above = B1 worse on both hosts, or D higher on both with X's return not above (c)'s on either host;
    0.1 s above = the twin label supports / dd-lower on both host rows; partly = partly on both; else inside the band (the weaker host)."""
    per = {h: money(L[h], combo, x) for h in HOSTS}
    worse = all(per[h][2] == "worse" for h in HOSTS)
    higher = all(per[h][3] == "higher" for h in HOSTS)
    ret_not_above = all(f(L[h][(combo, x)], "ret_pct") <= f(L[h][(combo, "c")], "ret_pct") for h in HOSTS)
    if worse or (higher and ret_not_above):
        lab = "250ms-above"
    elif all(per[h][0] == "above" for h in HOSTS):
        lab = "0.1s-above"
    elif all(per[h][0] == "partly" for h in HOSTS):
        lab = "0.1s-partly"
    else:
        lab = "band"
    return lab, per


def carry(labs):
    """A4 + PS-1457: a rule carries 0.1 s above for X when one of its two combos is 0.1s-above and neither is 250ms-above; 250 ms above the other way."""
    if any(v == "0.1s-above" for v in labs) and not any(v == "250ms-above" for v in labs):
        return "0.1s-above"
    if any(v == "250ms-above" for v in labs) and not any(v == "0.1s-above" for v in labs):
        return "250ms-above"
    return "open"


def main():
    sets = {}
    for s in ("main", "coinout"):
        for v in ("c0", "c1", "c2"):
            sets[(s, v)] = load(s, v)
    print("# TK-1125 MACD 0.1 s + rule P: readings by the rule written before the run (PS-1455 s 5, PS-1456 A1 - A4, PS-1457 R1)\n")
    print("Labels per combo and X on every cost row and set; `H-J / H-H` = the twin label of the host row (B1 word, D word). Combo label: 250ms-above = B1 worse on both hosts or D higher on both with X's return not above (c)'s;")
    print("0.1s-above = supports / dd-lower on both host rows; 0.1s-partly = partly on both; band = the rest (hosts disagree = the weaker host, our convention, it moves no carry).\n")
    labs = {}
    for (s, v), L in sets.items():
        print("## %s / %s\n" % (s, v))
        print("| combo | rule | X | H-J label (B1, D) | H-H label (B1, D) | ret % (c) H-J / H-H | ret % X H-J / H-H | calmar (c) H-J / H-H | calmar X H-J / H-H | dd % (c) H-J / H-H | dd % X H-J / H-H | combo label |")
        print("|---|---|---|---|---|---|---|---|---|---|---|---|")
        for combo in COMBOS:
            for x, st, nm in XS:
                lab, per = money_combo(L, combo, x)
                labs[(s, v, combo, x)] = lab
                g = lambda h, k, who: "%.2f" % f(L[h][(combo, who)], k)
                print("| %s | %s | %s | %s (%s, %s) | %s (%s, %s) | %s / %s | %s / %s | %s / %s | %s / %s | %s / %s | %s / %s | **%s** |" % (
                    combo, RULE[combo], x, per["H-J"][1], per["H-J"][2], per["H-J"][3], per["H-H"][1], per["H-H"][2], per["H-H"][3],
                    g("H-J", "ret_pct", "c"), g("H-H", "ret_pct", "c"), g("H-J", "ret_pct", x), g("H-H", "ret_pct", x),
                    g("H-J", "calmar", "c"), g("H-H", "calmar", "c"), g("H-J", "calmar", x), g("H-H", "calmar", x),
                    g("H-J", "dd_pct", "c"), g("H-H", "dd_pct", "c"), g("H-J", "dd_pct", x), g("H-H", "dd_pct", x), lab))
        print()
    print("## The decision (A4 with the PS-1457 guard); R = C1, C3; P = C2, C4 (C2T, C4T are the old reading, not in the family)\n")
    print("| X | rule | c1 carry (A4) | guard: main c2 | guard: coin-out c1 | also printed: coin-out c2 / main c0 / coin-out c0 | rule carries after the guard |")
    print("|---|---|---|---|---|---|---|")
    final = {}
    for x, st, nm in XS:
        for rule, cs in (("R", ("C1", "C3")), ("P", ("C2", "C4"))):
            def lv(s, v):
                return [labs[(s, v, c, x)] for c in cs]
            c1 = carry(lv("main", "c1"))
            g_c2 = "VETO" if "250ms-above" in lv("main", "c2") else "ok"
            g_co = "VETO" if "250ms-above" in lv("coinout", "c1") else "ok"
            extra = " / ".join(",".join(lv(s, v)) for s, v in (("coinout", "c2"), ("main", "c0"), ("coinout", "c0")))
            after = c1 if not (c1 == "0.1s-above" and (g_c2 == "VETO" or g_co == "VETO")) else "open"
            final[(x, rule)] = after
            print("| %s | %s | %s (%s) | %s | %s | %s | **%s** |" % (x, rule, c1, ",".join(lv("main", "c1")), g_c2, g_co, extra, after))
    print()
    for x, st, nm in XS:
        r, p = final[(x, "R")], final[(x, "P")]
        if r == "0.1s-above" and p == "0.1s-above":
            res = "0.1 s above"
        elif r == "0.1s-above" or p == "0.1s-above":
            res = "rule-specific (%s)" % ("R" if r == "0.1s-above" else "P")
        elif r == "250ms-above" and p == "250ms-above":
            res = "250 ms above"
        else:
            res = "open (R %s, P %s)" % (r, p)
        print("- money label for X = %s: **%s**" % (nm, res))
    print("\n## Trend breaks at 0.1 s (PS-1456 A1 - A3): p_newhigh_pct (share of P exits after which the trend made a new high), c1 main, median of 4 phases\n")
    L = sets[("main", "c1")]
    print("| combo | X | newhigh % (c) H-J / H-H | newhigh % X H-J / H-H | diff (points) H-J / H-H | label |")
    print("|---|---|---|---|---|---|")
    tl = {}
    for x, st, nm in XS:
        per = []
        for combo in ("C2", "C4"):
            dif = {h: f(L[h][(combo, x)], "p_newhigh_pct") - f(L[h][(combo, "c")], "p_newhigh_pct") for h in HOSTS}
            if all(v >= 10 for v in dif.values()):
                lab = "breaks early"
            elif all(v <= 10 for v in dif.values()):
                lab = "holds the trend"
            else:
                lab = "mixed"
            per.append(lab)
            print("| %s | %s | %.2f / %.2f | %.2f / %.2f | %+.2f / %+.2f | %s |" % (
                combo, x, f(L["H-J"][(combo, "c")], "p_newhigh_pct"), f(L["H-H"][(combo, "c")], "p_newhigh_pct"),
                f(L["H-J"][(combo, x)], "p_newhigh_pct"), f(L["H-H"][(combo, x)], "p_newhigh_pct"), dif["H-J"], dif["H-H"], lab))
        tl[x] = per[0] if per[0] == per[1] else "mixed"
    for x, st, nm in XS:
        print("- trend label for X = %s (C2 and C4 agree or else mixed): **%s**" % (nm, tl[x]))
    sil = {x: [f(L[h][(c, x)], "p_brk_silent_pct") for h in HOSTS for c in ("C2", "C4")] for x in ("c", "a", "b")}
    print("\nLever of `breaks early` / `mixed` (A2): p_brk_silent_pct over both hosts and both P combos, X = a: %s, X = b: %s, (c): %s; above 50 on both hosts -> skip silent bars, at most 50 on both -> confirmation bar." % (
        ", ".join("%.2f" % v for v in sil["a"]), ", ".join("%.2f" % v for v in sil["b"]), ", ".join("%.2f" % v for v in sil["c"])))
    print("\n## Per-lot early-break counts, 0.1 s against 0.25 s, normalised per bar (raw beside), c1 main, P combos\n")
    print("| combo | host | bar | exits | raw breaks / run (p_brk_mean) | run bars | breaks per bar (p_brk_per_bar) | breaks per s | silent-bar break exits % | silent share of breaks % | silent breaks / run | one-bar trend % | newhigh % | dip1 % |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for combo in ("C2", "C4"):
        for h in HOSTS:
            for x, nm in (("c", "250 ms (c) 2/39/15"), ("a", "100 ms (a) 2/39/15"), ("b", "100 ms (b) 5/98/38")):
                r = L[h][(combo, x)]
                print("| %s | %s | %s | %.0f | %.2f | %.2f | %.3f | %.2f | %.2f | %.2f | %.2f | %.2f | %.2f | %.2f |" % (
                    combo, h, nm, f(r, "p_exits"), f(r, "p_brk_mean"), f(r, "p_run_bars"), f(r, "p_brk_per_bar"), f(r, "p_brk_per_s"),
                    f(r, "p_brk_silent_pct"), f(r, "p_brk_silent_share_pct"), f(r, "p_brk_silent_mean"), f(r, "p_trend1_pct"), f(r, "p_newhigh_pct"), f(r, "p_dip1_pct")))
    print("\n## Our two readings counted per lot (A3), c1 main, P combos\n")
    print("| combo | host | bar | lots known | filled in the favourable colour % | left by P, favourable-colour lots % | left by P, opposite-colour lots % | hold med s fav / opp | net med bps fav / opp |")
    print("|---|---|---|---|---|---|---|---|---|")
    for combo in ("C2", "C4"):
        for h in HOSTS:
            for x, nm in (("c", "250 ms (c)"), ("a", "100 ms (a)"), ("b", "100 ms (b)")):
                r = L[h][(combo, x)]
                print("| %s | %s | %s | %.0f | %.2f | %.2f | %.2f | %.2f / %.2f | %.2f / %.2f |" % (
                    combo, h, nm, f(r, "p_lots_known"), f(r, "p_fav_entry_pct"), f(r, "p_fav_pexit_pct"), f(r, "p_opp_pexit_pct"),
                    f(r, "p_fav_hold_med_s"), f(r, "p_opp_hold_med_s"), f(r, "p_fav_net_med_bps"), f(r, "p_opp_net_med_bps")))
    note = [h for h in HOSTS if any(f(L[h][(c, x)], "p_fav_entry_pct") > 50 for c in ("C2", "C4") for x in ("c", "a", "b"))]
    print("\nReading note (A3): p_fav_entry_pct above 50 on %s." % (", ".join(note) if note else "no host (max over rows: %.1f)" % max(f(L[h][(c, x)], "p_fav_entry_pct") for h in HOSTS for c in ("C2", "C4") for x in ("c", "a", "b"))))
    print("\n## P against T (the old reading), same bar, c1 main, median of 4 phases (printed, not a label of this run)\n")
    print("| pair | bar | host | ret % P / T | dd % P / T | calmar P / T | new-high days P / T | lots P / T |")
    print("|---|---|---|---|---|---|---|---|")
    for p, t in (("C2", "C2T"), ("C4", "C4T")):
        for x, nm in (("c", "250 ms"), ("a", "100 ms (a)"), ("b", "100 ms (b)")):
            for h in HOSTS:
                rp, rt = L[h][(p, x)], L[h][(t, x)]
                print("| %s / %s | %s | %s | %.2f / %.2f | %.2f / %.2f | %.2f / %.2f | %.1f / %.1f | %.0f / %.0f |" % (
                    p, t, nm, h, f(rp, "ret_pct"), f(rt, "ret_pct"), f(rp, "dd_pct"), f(rt, "dd_pct"), f(rp, "calmar"), f(rt, "calmar"),
                    f(rp, "hi_days"), f(rt, "hi_days"), f(rp, "lots"), f(rt, "lots")))


main()
