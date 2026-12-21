#!/usr/bin/env python3
"""TK-1125 MACD exit, the stage-B report (pre-registration L-1058): FORMATS ONLY (В-339). Every number is written by `alpha-wickentry retune macd-tables` (cells-<host>.tsv, levels-<host>.tsv, gates-<host>.txt)
and by the passes (pass.log); this script puts them in markdown tables, orders rows by a printed column and counts rows by a printed flag. No statistic is computed here.

  python3 macd_md.py <tables dir> <passes dir> <out.md> [header.md [tail.md]]
"""
import csv
import glob
import os
import sys

HOSTS = [("H-J", "run J's best by S (edge:36 of run I; E6 0.25)"), ("H-H", "run H's best (E6 0.5; the smoke host)")]


def rd(p):
    with open(p, encoding="utf-8") as fh:
        return list(csv.DictReader(fh, delimiter="\t"))


def f(x, d=0):
    try:
        v = float(x)
    except (TypeError, ValueError):
        return str(x)
    if v != v:
        return "n/a"
    return ("{:,.%df}" % d).format(v).replace(",", " ")


def label(r):
    role, mode = r["role"], int(r["mode"])
    m = {1: "m1", 2: "m2"}.get(mode, "-")
    if role == "off":
        return "OFF (the host's own exit)"
    if role in ("lattice", "textbook", "union"):
        rd_ = "intra" if r["intrabar"] == "1" else "closed"
        return "%s %s %s %s/%s/%s" % (r["rule"], m, rd_, r["fast"], r["slow"], r["sig"])
    if role == "timer":
        return "timer k=%s %s" % (r["timer_k"], m)
    if role == "lower":
        return "first lower close %s" % m
    return "target %s %% %s" % (r["target"], m)


def flags(r):
    a = []
    if r["rej_a"] == "1":
        a.append("a")
    if r["rej_e"] == "1":
        a.append("e")
    if r["missing_p"] == "1":
        a.append("p")
    lab = [k for k in ("b", "c", "d", "h") if r["lbl_" + k] == "1"]
    return ("rej " + "".join(a) if a else "-"), ("".join(lab) if lab else "-")


HEAD = "| cell | net $ | % of OFF | vs OFF $ | vs best baseline of its mode $ | $ / position | positions | lots | Oct $ | Nov $ | Dec $ | band $ | S | S_own | rejected by | labels | X-f |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"


def row(r):
    rj, lb = flags(r)
    return "| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |\n" % (
        label(r), f(r["net"]), f(r["share_of_off_pct"], 1), f(r["diff_off"]), f(r["diff_best_base"]), f(r["net_per_pos"], 2), f(r["n_pos"]), f(r["n_lots"]),
        f(r["net_oct"]), f(r["net_nov"]), f(r["net_dec"]), f(r["band"]), f(r["S"], 2), f(r["S_own"], 2), rj, lb,
        "yes" if r["xf"] == "1" else "no")


def table(rows):
    return HEAD + "".join(row(r) for r in rows)


def host_section(host, desc, tdir, pdir):
    cells = rd(os.path.join(tdir, "cells-%s.tsv" % host))
    levels = rd(os.path.join(tdir, "levels-%s.tsv" % host))
    gates = open(os.path.join(tdir, "gates-%s.txt" % host), encoding="utf-8").read().strip().split("\n")
    off = [r for r in cells if r["role"] == "off"][0]
    exitc = [r for r in cells if r["role"] in ("lattice", "textbook", "union")]
    base = [r for r in cells if r["role"] in ("timer", "lower", "target")]
    pre = [r for r in cells if r["pre"] == "1"]
    out = []
    out.append("## %s: %s\n" % (host, desc))
    out.append("**Gates** (`gates-%s.txt`):\n\n```\n%s\n```\n" % (host, "\n".join(gates)))
    walls = []
    for p in sorted(glob.glob(os.path.join(pdir, "%s-p*/pass.log" % host))):
        walls.append(open(p, encoding="utf-8").read().strip().replace("\n", " | "))
    out.append("**Passes** (rows = OFF + 384; wall model 36 + 0.75 x 385 = 325 s a pass, stop rule 650 s):\n\n```\n%s\n```\n" % "\n".join(walls))
    summ = {r["scope"]: r for r in rd(os.path.join(tdir, "summary-%s.tsv" % host))}
    out.append("**Counts** (`summary-%s.tsv`; exit cells = the MACD cells, medians over the 4 phases):\n\n" % host)
    out.append("| scope | exit cells | net >= OFF | X-f | rejected (a) | rejected (e) | best % of OFF | median % of OFF | best baseline | its net $ | exit cells above it | best exit cell | its net $ |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
    for k, lab in (("all", "all (baseline = the best of both modes)"), ("m1", "mode 1: macd only"), ("m2", "mode 2: macd or take")):
        r = summ[k]
        bb = [c for c in cells if c["id"] == r["best_base_id"]]
        be = [c for c in cells if c["id"] == r["best_exit_id"]]
        out.append("| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |\n" % (
            lab, r["n_exit"], r["n_net_ge_off"], r["n_xf"], r["n_rej_a"], r["n_rej_e"], f(r["share_best_pct"], 1), f(r["share_median_pct"], 1),
            label(bb[0]) if bb else "-", f(r["best_base_net"]), r["n_above_best_base"], label(be[0]) if be else "-", f(r["best_exit_net"])))
    out.append("\n")
    n_ex = len(exitc)
    out.append("### %s.1 The host's OFF row and the 12 pre-named cells (the default 2 / 39 / 15; the owner's setting)\n" % host)
    out.append(table([off] + sorted(pre, key=lambda r: (r["rule"], int(r["mode"]), int(r["intrabar"])))))
    out.append("\n### %s.2 Baselines, 32 cells (every one in both modes)\n" % host)
    out.append(table([off] + sorted(base, key=lambda r: -float(r["net"]))))
    fam = []
    for ro in ("timer", "lower", "target"):
        for md in (1, 2):
            c = [r for r in base if r["role"] == ro and int(r["mode"]) == md]
            if c:
                fam.append(max(c, key=lambda r: float(r["net"])))
    out.append("\n### %s.2b The best baseline of each family and mode (by net; the timer is the baseline the owner's brief names, with the first lower close and the fixed target)\n" % host)
    out.append(table([off] + fam))
    out.append("\n### %s.3 The 10 exit cells with the largest net and the 5 with the smallest (by money; best of %d, never a winner: no stage A, no re-deal)\n" % (host, n_ex))
    srt = sorted(exitc, key=lambda r: -float(r["net"]))
    out.append(table([off] + srt[:10] + srt[-5:]))
    out.append("\n### %s.4 By level (exit cells; the periods over the 324 lattice cells, rule / mode / reading over every MACD cell): share of the host's OFF net, median phase\n" % host)
    out.append("| axis | level | cells | median % of OFF | lowest | highest | rejected (a) | X-f |\n|---|---|---|---|---|---|---|---|\n")
    for r in levels:
        out.append("| %s | %s | %s | %s | %s | %s | %s | %s |\n" % (r["axis"], r["level"], r["n_cells"], f(r["share_of_off_med"], 1), f(r["share_of_off_min"], 1), f(r["share_of_off_max"], 1), r["n_rej_a"], r["n_xf"]))
    out.append("\n### %s.5 What changed: the lots against the host's OFF row of the same phase (stage B live ledger; median over the 4 phases)\n" % host)
    out.append("Common = the same coin, side, entry print and rung as in the OFF book; new = taken now, not in OFF; lost = in OFF, not taken now. «Effect on common» = the cell's $ on the common lots minus OFF's $ on them (the exit's own effect on lots both books took; not stage A's Z, which also covers the lots the live book lost). Slot turnover is not exit skill.\n\n")
    out.append("| cell | common lots | effect on common $ | new lots | new $ | new $ / lot | lost lots | lost (OFF's $) | same fill set as OFF |\n|---|---|---|---|---|---|---|---|---|\n")
    for r in sorted(pre, key=lambda r: (r["rule"], int(r["mode"]), int(r["intrabar"]))) + srt[:5]:
        out.append("| %s | %s | %s | %s | %s | %s | %s | %s | %s |\n" % (label(r), f(r["common_n"]), f(r["effect_on_common"]), f(r["new_n"]), f(r["new_net"]), f(r["new_net_per_lot"], 2), f(r["lost_n"]), f(r["lost_off_net"]), "yes" if r["same_fill_set_as_off"] == "1" else "no"))
    out.append("\n### %s.6 Lots by exit kind and by side (median phase; $ in brackets)\n" % host)
    out.append("| cell | take | end of tape | netted | signal / timer / target | long | short |\n|---|---|---|---|---|---|---|\n")
    for r in [off] + sorted(pre, key=lambda r: (r["rule"], int(r["mode"]), int(r["intrabar"]))) + srt[:5] + fam:
        out.append("| %s | %s (%s) | %s (%s) | %s (%s) | %s (%s) | %s (%s) | %s (%s) |\n" % (
            label(r), f(r["take_n"]), f(r["take_net"]), f(r["eot_n"]), f(r["eot_net"]), f(r["netted_n"]), f(r["netted_net"]),
            f(r["sig_n"]), f(r["sig_net"]), f(r["long_n"]), f(r["long_net"]), f(r["short_n"]), f(r["short_net"])))
    out.append("\n### %s.7 By phase and month: net $ at each of the 4 phases (bucket offset paired) and in each month at the median phase\n" % host)
    out.append("| cell | p0 | p250 | p500 | p750 | band $ | Oct $ | Nov $ | Dec $ |\n|---|---|---|---|---|---|---|---|---|\n")
    for r in [off] + sorted(pre, key=lambda r: (r["rule"], int(r["mode"]), int(r["intrabar"]))) + srt[:5] + fam:
        out.append("| %s | %s | %s | %s | %s | %s | %s | %s | %s |\n" % (
            label(r), f(r["net_p0"]), f(r["net_p250"]), f(r["net_p500"]), f(r["net_p750"]), f(r["band"]), f(r["net_oct"]), f(r["net_nov"]), f(r["net_dec"])))
    pp = os.path.join(tdir, "pairs-%s.tsv" % host)
    if os.path.exists(pp):
        out.append(pairs_section(host, rd(pp), off, pre, srt, fam, base))
    return "".join(out)


PAIR_HEAD = "| cell | paired lots | % of OFF's lots | cell $ on them | OFF $ on them | cell - OFF $ | lots above OFF | OFF winners: lots | OFF $ | cell $ | cell - OFF $ | OFF losers: lots | OFF $ | cell $ | cell - OFF $ | hold mean s | hold median s | whole book $ | whole book - OFF's $ |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"


def pair_row(name, q):
    return "| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |\n" % (
        name, f(q["paired_n"]), f(q["paired_pct_of_off"], 1), f(q["cell_net"]), f(q["off_net"]), f(q["diff"]), f(q["better_n"]),
        f(q["win_n"]), f(q["win_off"]), f(q["win_cell"]), f(q["win_diff"]), f(q["los_n"]), f(q["los_off"]), f(q["los_cell"]), f(q["los_diff"]),
        f(q["hold_mean_s"], 1), f(q["hold_med_s"], 1), f(q["book_net"]), f(q["book_diff"]))


def pairs_section(host, pairs, off, pre, srt, fam, base):
    """The paired same-entries tables: every number is a column of pairs-<host>.tsv (Rust); here only rows are picked and printed."""
    by = {(r["id"], r["phase"]): r for r in pairs}
    pre_s = sorted(pre, key=lambda r: (r["rule"], int(r["mode"]), int(r["intrabar"])))
    out = []
    out.append("\n### %s.8 The same entries: every cell's lots paired with the host's OFF lots of the same pass (stage B live ledger; written by `retune macd-tables`, `pairs-%s.tsv`)\n" % (host, host))
    out.append("The key is (coin, side, entry print, rung): a lot of the cell is the same entry as a lot of OFF. «Cell $ / OFF $ on them» are over the paired lots only; OFF's winners / losers are the paired lots whose OFF net is >= 0 / < 0. «cell - OFF» on the losers is what the exit cuts (positive = a smaller loss), on the winners what it gives up (negative). The hold is the cell's, on the paired lots. Not a rule: counts and sums; the lots a live book took only because a slot was free are in `.5`, not here.\n\n")
    out.append("**OFF's whole book by outcome** (all of OFF's lots, paired or not; per pass; duplicate keys are in the gates):\n\n| pass | OFF lots | winners | their $ | losers | their $ |\n|---|---|---|---|---|---|\n")
    for ph in ("p0", "p250", "p500", "p750"):
        q = by.get((off["id"], ph))
        if q:
            out.append("| %s | %s | %s | %s | %s | %s |\n" % (ph, f(q["lots"]), f(q["off_win_n_all"]), f(q["off_win_net_all"]), f(q["off_los_n_all"]), f(q["off_los_net_all"])))
    out.append("\n**Median over the 4 phases** (the cells of `.7`):\n\n" + PAIR_HEAD)
    for r in [off] + pre_s + srt[:5] + fam:
        q = by.get((r["id"], "med"))
        if q:
            out.append(pair_row(label(r), q))
    heads = [srt[0]]
    heads += [r for r in pre if r["rule"] == "R" and r["mode"] == "1" and r["intrabar"] == "0"]
    heads += [r for r in pre if r["rule"] == "T" and r["mode"] == "1" and r["intrabar"] == "0"]
    for k in ("0", "40", "240"):
        heads += [r for r in base if r["role"] == "timer" and r["mode"] == "1" and r["timer_k"] == k]
    heads += [r for r in base if r["role"] == "target" and r["mode"] == "1" and r["target"] == "2"]
    out.append("\n**Per pass** (the headline cells: the best exit cell by net, the owner's default R and T closed in mode 1, the timers k = 0 / 40 / 240 (0 s, 10 s, 60 s), the target 2 %):\n\n" + PAIR_HEAD)
    for ph in ("p0", "p250", "p500", "p750"):
        for r in [off] + heads:
            q = by.get((r["id"], ph))
            if q:
                out.append(pair_row("%s %s" % (ph, label(r)), q))
    return "".join(out)


def main():
    tdir, pdir, outp = sys.argv[1], sys.argv[2], sys.argv[3]
    head = open(sys.argv[4], encoding="utf-8").read() if len(sys.argv) > 4 else ""
    tail = open(sys.argv[5], encoding="utf-8").read() if len(sys.argv) > 5 else ""
    body = "".join(host_section(h, d, tdir, pdir) + "\n" for h, d in HOSTS)
    with open(outp, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(head + "\n" + body + "\n" + tail)


if __name__ == "__main__":
    main()
