#!/usr/bin/env python3
"""TK-1125 refusal counters: the counters table of a retune book (schema v3) per cell and calendar block, read straight from `book.tsv`.

Glue only, no computation of its own beyond sums and shares. It is the independent second reading of the reducer's table (`alpha-wick retune-report`, `retunereport::drops_md`): same lines, same bases.
Usage: retune_drops_table.py BOOK.tsv CELLS.tsv [PHASE|all]   (PHASE = the clock phase, default 0; `all` = pooled over the phases)
Also prints the identity checks of `book-schema.md` (« Refusal counters ») over every row of the book; exit 1 on a break.
"""
import csv
import sys

BLOCKS = [("2026-10", "October"), ("2026-11", "November"), ("2026-12", "December 1-18")]
VISITS = ["rs_unit", "rs_floor", "rs_depth", "rs_thru", "rs_touch", "rs_far", "rs_none", "att"]
# (label, plus counters, base = (name, plus, minus) or None)
LINES = [
    ("windows run through the cell", ["calls"], None),
    ("· no armed second: the selector arms none", ["st5_sel"], ("calls", ["calls"], [])),
    ("· no armed second: the 1-s range gate leaves none (F3)", ["st5_rg"], ("calls", ["calls"], [])),
    ("· no armed second: the R2 share mask leaves none (F4)", ["st5_sh"], ("calls", ["calls"], [])),
    ("· arrays disagree (status 6, R4; expected 0)", ["st6"], ("calls", ["calls"], [])),
    ("seconds armed by the selector (every second of the grid, a print or not)", ["sel_s"], None),
    ("· refused by the 1-s range gate (F3)", ["rg_s"], ("all selector seconds", ["sel_s"], [])),
    ("· refused by the R2 approach-share mask (F4)", ["sh_s"], ("all selector seconds less the range gate's", ["sel_s"], ["rg_s"])),
    ("· left armed", ["arm_s"], ("all selector seconds", ["sel_s"], [])),
    ("selector seconds that hold a print (the seconds where an entry could happen)", ["sel_pr"], ("all selector seconds", ["sel_s"], [])),
    ("· refused by the 1-s range gate (F3)", ["rg_pr"], ("selector seconds that hold a print", ["sel_pr"], [])),
    ("· refused by the R2 approach-share mask (F4)", ["sh_pr"], ("selector seconds that hold a print, less the range gate's", ["sel_pr"], ["rg_pr"])),
    ("· left armed", ["arm_pr"], ("selector seconds that hold a print", ["sel_pr"], [])),
    ("rung-seconds with a print (the lines below)", VISITS, None),
    ("· no unit / base / sigma: thin tape (G1)", ["rs_unit"], ("rung-seconds", VISITS, [])),
    ("· rung shallower than the coin's floor (G2)", ["rs_floor"], ("rung-seconds", VISITS, [])),
    ("· rung beyond the depth gate (G3)", ["rs_depth"], ("rung-seconds", VISITS, [])),
    ("· last print already through the level (G4)", ["rs_thru"], ("rung-seconds", VISITS, [])),
    ("· touch, no print through the level (G5)", ["rs_touch"], ("rung-seconds", VISITS, [])),
    ("· no print reaches the level", ["rs_far"], ("rung-seconds", VISITS, [])),
    ("· passed every gate, no print through the level (a restarted rung)", ["rs_none"], ("rung-seconds", VISITS, [])),
    ("· an entry print (a fill attempt)", ["att"], ("rung-seconds", VISITS, [])),
    ("fill attempts", ["att"], None),
    ("· refused: target guard (H1)", ["rej_target"], ("attempts", ["att"], [])),
    ("· refused: approach-share gate at the fill, rung dead (H2, R3)", ["rej_gate"], ("attempts", ["att"], [])),
    ("· refused: one order per price (H3)", ["rej_price"], ("attempts", ["att"], [])),
    ("· refused: same-side cap (H4)", ["rej_cap"], ("attempts", ["att"], [])),
    ("· no exit walked, rung closed (H6; expected 0)", ["noexit"], ("attempts", ["att"], [])),
    ("· filled", ["acc"], ("attempts", ["att"], [])),
    ("rungs dead after a gate refusal (H2)", ["dead_gate"], None),
    ("rungs dead after a cap refusal, cap mode 0 (H4)", ["dead_cap"], None),
    ("grid seconds the dead rungs stay closed", ["dead_s"], None),
    ("filled rungs not re-armed (H5)", ["spent"], ("fills", ["acc"], [])),
]


def load(book):
    with open(book, encoding="utf-8") as f:
        lines = [ln for ln in f if not ln.startswith("#")]
    rows = list(csv.DictReader(lines, delimiter="\t"))
    names = [k[2:] for k in rows[0] if k.startswith("d_")]
    return rows, names


def cell_names(cells):
    with open(cells, encoding="utf-8") as f:
        return {int(r["cell"]): r["name"] if r.get("name") else r["group"] for r in csv.DictReader(f, delimiter="\t")}


def s(d, names):
    return sum(d[n] for n in names)


def identities(rows, cname):
    bad = 0
    for r in rows:
        d = {k[2:]: int(v) for k, v in r.items() if k.startswith("d_")}
        base = cname.get(int(r["cell"]), "?")
        chk = [
            ("sel_s = rg_s + sh_s + arm_s", d["st6"] != 0 or d["sel_s"] == d["rg_s"] + d["sh_s"] + d["arm_s"]),
            ("sel_pr = rg_pr + sh_pr + arm_pr", d["st6"] != 0 or d["sel_pr"] == d["rg_pr"] + d["sh_pr"] + d["arm_pr"]),
            ("*_pr <= *_s", d["sel_pr"] <= d["sel_s"] and d["rg_pr"] <= d["rg_s"] and d["sh_pr"] <= d["sh_s"] and d["arm_pr"] <= d["arm_s"]),
            ("att = rej_* + noexit + acc", d["att"] == d["rej_target"] + d["rej_gate"] + d["rej_price"] + d["rej_cap"] + d["noexit"] + d["acc"]),
            ("dead_gate = rej_gate", d["dead_gate"] == d["rej_gate"]),
            ("calls >= st5_* + st6", d["calls"] >= d["st5_sel"] + d["st5_rg"] + d["st5_sh"] + d["st6"]),
        ]
        if base.startswith("r2") or "r2" in base:
            chk.append(("R2: rej_gate = 0", d["rej_gate"] == 0))
        else:
            chk.append(("R3: sh_s = 0", d["sh_s"] == 0))
        for name, ok in chk:
            if not ok:
                bad += 1
                print(f"IDENTITY BREAK cell {r['cell']} part {r['part']} {r['block']}: {name}")
    return bad


def fmt(x, den):
    if den is None:
        return f"{x:,}".replace(",", " ")
    if den > 0:
        return f"{x:,} ({100.0 * x / den:.1f} %)".replace(",", " ")
    return f"{x:,} (n/a)".replace(",", " ")


def table(rows, cell, phase):
    per = []
    for blk, _ in BLOCKS:
        d = {}
        for r in rows:
            if int(r["cell"]) == cell and r["block"] == blk and (phase == "all" or r["part"] == phase):
                for k, v in r.items():
                    if k.startswith("d_"):
                        d[k[2:]] = d.get(k[2:], 0) + int(v)
        per.append(d)
    tot = {k: sum(p.get(k, 0) for p in per) for k in per[0]}
    out = ["| counter | " + " | ".join(n for _, n in BLOCKS) + " | tune, pooled |", "|---|" + "---|" * (len(BLOCKS) + 1)]
    for label, plus, base in LINES:
        cols = []
        for d in per + [tot]:
            x = s(d, plus)
            den = None if base is None else s(d, base[1]) - s(d, base[2])
            cols.append(fmt(x, den))
        out.append(f"| {label}{'' if base is None else ' — of ' + base[0]} | " + " | ".join(cols) + " |")
    return "\n".join(out)


def main(book, cells, phase="0"):
    rows, _ = load(book)
    cname = cell_names(cells)
    bad = identities(rows, cname)
    print(f"identity checks over {len(rows)} book rows: {bad} breaks\n")
    for c in sorted(cname):
        print(f"### cell {c} `{cname[c]}` — phase {phase}\n")
        print(table(rows, c, phase) + "\n")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:4]))
