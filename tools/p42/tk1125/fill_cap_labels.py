#!/usr/bin/env python
"""TK-1125 fill cap: the reading rule of the design record § 7, printed (glue: reads finished tables, computes no engine number).

Rule (`docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md` § 7, written before any run), applied as written:
  * per book the label is the ratio capped net / uncapped net: >= 0.8 «real at 500 $», 0.5 - 0.8 «partly paper», < 0.5 «mostly paper at this size»;
    a label, not a closure (В-282): the next step under 0.8 is the size axis, not dropping the book;
  * P (cap 100 %) and S1 (cap 25 %) with opposite signs for a book -> «not known without queue data»;
  * LYN and AKE rows for every capped book (lots, filled $, cut $, net with and without); LYN December capped net <= 0 «consistent with his word»,
    > +100 $ «show him those lots»;
  * S2 becomes a rule only on lots >= 20 from >= 3 coins or >= 2 months with a capped net <= 0 (not measured: no S2 row in this pass);
  * a coin is never removed by a pooled statistic: the coin-ban row is a label column only (C1, C2).
The model end is `check.txt` C (the unfilled rest of a maker exit valued at 0): the pessimistic bound beside the engine end.

  python -I tools/p42/tk1125/fill_cap_labels.py [--dir kb/task/TK-1125/fill-cap] [--out <dir>/labels.md]
"""
import argparse
import csv
import re
import sys
from pathlib import Path

BOOKS = ["off", "stop", "c2", "c4"]
# row key -> (name in the rule, what the row is)
ROWS = [
    ("fs", "side rules, no cap", "F1 / F2 of the critic (taker price, side-aware touch); not a cap, same bars for completeness"),
    ("cap100", "P (cap 100 %)", "the capped book of the rule"),
    ("cap25", "S1 (cap 25 %)", "the lower row of the rule; the queue ahead is a convention"),
    ("cap100+P", "cap 100 % + coin ban P", "a coin-removal row: a label column only (C1, C2), not a cap label"),
]
# the first pass (rest of a split exit uncapped, with LYN), README of the fix branch: net $ none -> cap 100 % -> cap 25 %
FIRST_PASS_WITH_LYN = {
    "off": (15338, 13562, 12146),
    "stop": (9800, 8717, 7675),
    "c2": (5964, 5068, 4721),
    "c4": (5608, 4879, 4590),
}


def rows(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def label(r):
    if r >= 0.8:
        return "real at 500 $"
    if r >= 0.5:
        return "partly paper"
    return "mostly paper at this size"


def model_end(check):
    """check.txt C: per book `total: stored +S, engine +E, model +M` -> {book: (S, E, M)}."""
    out = {}
    sec = False
    book = None
    for ln in check.read_text(encoding="utf-8").splitlines():
        if ln.startswith("C. "):
            sec = True
            continue
        if sec and re.match(r"^[A-Z]\d?\. ", ln):
            break
        if not sec:
            continue
        m = re.match(r"^  (\w+):\s*$", ln)
        if m:
            book = m.group(1)
            continue
        m = re.match(r"^\s+total: stored ([+-]\d+), engine ([+-]\d+), model ([+-]\d+)", ln)
        if m and book:
            out[book] = tuple(int(x) for x in m.groups())
    return out


def f2(x):
    return f"{x:.0f}"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dir", default="kb/task/TK-1125/fill-cap")
    ap.add_argument("--out", default=None)
    a = ap.parse_args()
    d = Path(a.dir)
    with_lyn = (d / "books.tsv").parent.name == "with-lyn"
    books = {(r["book"], r["row"]): r for r in rows(d / "books.tsv")}
    coins = {(r["book"], r["row"], r["coin"]): r for r in rows(d / "coins.tsv")}
    cut = {(r["book"], r["row"], r["coin"]): r for r in rows(d / "cut.tsv")}
    mdl = model_end(d / "check.txt")
    net = lambda b, k: float(books[(b, k)]["net_usd"])  # noqa: E731

    out = []
    p = out.append
    where = "WITH LYNUSDT (reference line, В-356)" if with_lyn else "WITHOUT LYNUSDT (primary, В-356)"
    p(f"# TK-1125 fill cap: the § 7 labels, {where}\n")
    p("Printed by `tools/p42/tk1125/fill_cap_labels.py` from `books.tsv`, `coins.tsv`, `cut.tsv`, `check.txt` of this directory; no engine number is new. "
      "Rule: design record `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md` § 7 (written before any run). "
      "Per book the label = capped net / uncapped net: ≥ 0.8 «real at 500 $», 0.5 – 0.8 «partly paper», < 0.5 «mostly paper at this size». "
      "A label, not a closure (В-282): under 0.8 the next step is the size axis (a smaller lot), not dropping the book. Measured (engine's own money, Oct 1 – Dec 18, lot 500 $).\n")

    p("## 1. The ratio label, engine end (capped net / none net)\n")
    p("| book | none net $ | row | rule name | net $ | ratio | label |")
    p("|---|---|---|---|---|---|---|")
    for b in BOOKS:
        n0 = net(b, "none")
        for k, name, _ in ROWS:
            v = net(b, k)
            r = v / n0
            p(f"| {b} | {f2(n0)} | `{k}` | {name} | {f2(v)} | {r:.3f} | {label(r)} |")
    p("")
    for k, name, what in ROWS:
        p(f"- `{k}` = {name}: {what}.")
    p("")

    p("## 2. The sign rule (P against S1, per book)\n")
    p("| book | P net $ | S1 net $ | P sign | S1 sign | reading |")
    p("|---|---|---|---|---|---|")
    for b in BOOKS:
        vp, vs = net(b, "cap100"), net(b, "cap25")
        sp, ss = ("+" if vp > 0 else "−" if vp < 0 else "0"), ("+" if vs > 0 else "−" if vs < 0 else "0")
        rd = "same sign: the sign is known" if sp == ss and sp != "0" else "opposite or zero: «not known without queue data»"
        p(f"| {b} | {f2(vp)} | {f2(vs)} | {sp} | {ss} | {rd} |")
    p("")

    p("## 3. The model end (the unfilled rest of a maker exit valued at 0), cap 100 %: the pessimistic bound\n")
    p("| book | stored (none) $ | engine $ | model $ | model / stored | label at the model end | engine / stored | label at the engine end |")
    p("|---|---|---|---|---|---|---|---|")
    for b in BOOKS:
        if b not in mdl:
            p(f"| {b} | — | — | — | not computed (no `C.` total in check.txt) | — | — | — |")
            continue
        s, e, m = mdl[b]
        p(f"| {b} | {s:+d} | {e:+d} | {m:+d} | {m / s:.3f} | {label(m / s)} | {e / s:.3f} | {label(e / s)} |")
    p("")
    stop_note = (
        "the 448 stop exits over 100 % of the matching $ of their second (1 944 stop exits, −3 688 $, no LYN) carry only losses "
        "(critic record `tk1125-critic-2026-12-21-fill-cap-recheck.md` X2), so slippage on them can only lower the `stop` net: its engine-end label is conditional on that line."
        if not with_lyn
        else "the count of stop exits over 100 % of the matching $ is measured without LYN only (critic record X2); not counted on this reference line."
    )
    p("After the rest cap (the F1 fix) the engine end is the reading for a maker-exit rest; the model end is the lower bound. "
      "The `stop` book's label also depends on its stop exits, which no cap touches (stops are uncapped by design, README «Stops»): " + stop_note + "\n")

    p("## 4. LYNUSDT and AKEUSDT per capped book (rule: lots, lots cut, net, with and without the cap)\n")
    p("Rows `none` (no cap) beside `cap100` / `cap25`. `net cut $` = net of `none` minus net of the row for the coin (`cut.tsv`, `cut_usd`; negative = the row earns more). "
      "Lots part-filled per coin are not tabulated by coin (book level only, `books.tsv`): the cut is read as `lots` and `filled $` falling against `none`.\n")
    p("| book | coin | row | lots | filled $ | net cut $ | net $ | net Dec $ |")
    p("|---|---|---|---|---|---|---|---|")
    for b in BOOKS:
        for coin in ["LYNUSDT", "AKEUSDT"]:
            for k in ["none", "cap100", "cap25"]:
                c = coins.get((b, k, coin))
                if c is None or (int(c["lots"]) == 0 and coin == "LYNUSDT" and not with_lyn):
                    continue
                cu = cut.get((b, k, coin))
                cut_usd = cu["cut_usd"] if cu else "—"
                p(f"| {b} | {coin[:-4]} | `{k}` | {c['lots']} | {c['filled_usd']} | {cut_usd} | {float(c['net_usd']):.2f} | {float(c['net_12']):.2f} |")
    p("")
    if with_lyn:
        p("**LYN December capped net, per the rule** (reference only: LYN is out of the primary universe by В-356, «лин не может быть в выборке. это неторгуемо»):\n")
        p("| book | cap100 Dec $ | label | cap25 Dec $ | label |")
        p("|---|---|---|---|---|")
        for b in BOOKS:
            cells = []
            for k in ["cap100", "cap25"]:
                v = float(coins[(b, k, "LYNUSDT")]["net_12"])
                lab = "≤ 0: consistent with his word" if v <= 0 else "> +100: show him those lots" if v > 100 else "0 – +100: no label in the rule"
                cells.append((v, lab))
            p(f"| {b} | {cells[0][0]:+.2f} | {cells[0][1]} | {cells[1][0]:+.2f} | {cells[1][1]} |")
        p("")
        p("The «show him those lots» rows: the LYN lot extremes under the cap are in the README (lines «LYNUSDT lines»); the December lots of every row are in `top-lots.tsv`.\n")
    else:
        p("LYNUSDT has no lots in the primary pass (В-356: out of the coin list). Its December rule is read on the reference line: `with-lyn/labels.md`.\n")

    p("## 5. S2 and the coin-removal row\n")
    p("- **S2** (rungs not armed when the 5 minutes before the entry traded < 10 k$): not measured in this pass (no S2 row among the 20 cells); "
      "the rule asks lots ≥ 20, from ≥ 3 coins or ≥ 2 months, with a capped net ≤ 0 before it may become a rule — nothing to read.")
    p("- **`cap100+P`** (coin ban by the median traded $ per minute of the 7 days before, 2 000 $, daily block): a pooled statistic by coin, so by C1 / C2 a label column and not a removal; "
      "its ratio is printed in § 1 only for the reader, it is not a book label of the rule.\n")

    if not with_lyn:
        wl = d / "with-lyn" / "books.tsv"
        if wl.exists():
            wb = {(r["book"], r["row"]): float(r["net_usd"]) for r in rows(wl)}
            p("## 6. Why the cap-25 label is above 0.8 here (the move is the LYN exclusion, not the rest-cap fix)\n")
            p("| book | with LYN, first pass (rest uncapped): cap25 / none | with LYN, after the fix: cap25 / none | label | without LYN (this table): cap25 / none | label |")
            p("|---|---|---|---|---|---|")
            for b in BOOKS:
                n0, _, c25 = FIRST_PASS_WITH_LYN[b]
                r1 = c25 / n0
                r2 = wb[(b, "cap25")] / wb[(b, "none")]
                r3 = net(b, "cap25") / net(b, "none")
                p(f"| {b} | {r1:.3f} | {r2:.3f} | {label(r2)} | {r3:.3f} | {label(r3)} |")
            p("")
            with_ly = ", ".join("%s %.3f" % (b, wb[(b, "cap100")] / wb[(b, "none")]) for b in BOOKS)
            no_ly = ", ".join("%s %.3f" % (b, net(b, "cap100") / net(b, "none")) for b in BOOKS)
            p("Cap 100 % / none after the fix: with LYN " + with_ly + "; without LYN " + no_ly + ".\n")

    text = "\n".join(out) + "\n"
    dst = Path(a.out) if a.out else d / "labels.md"
    dst.write_text(text, encoding="utf-8")
    print(f"wrote {dst} ({len(text)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
