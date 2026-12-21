"""TK-1125 OFF + tight stop vs MACD (PS-1448 + amendments 1 - 7 = PS-1450 .. PS-1459): the labels of the reading rule, from the printed tables.

Glue only (В-339): every number is read from `combos-cells-<host>.tsv` (`retune combos-tables`) and `offstop-pairs-<host>.tsv` / `offstop-cells-<host>.tsv`
(`retune offstop-tables`), both Rust. This script applies the label rules written BEFORE the run (PS-1448 § 6, A 1 / A 3 / C of PS-1450, PS-1452 N1, PS-1459 § 1,
§ 4) and prints the numbers it used. It computes no statistic: it counts labels and compares printed numbers with printed numbers.

  python -I tools/p42/tk1125/offstop_read.py <result dir> [main|nolyn|scoin|spart]
  main = the registered sample (LYNUSDT in), nolyn = LYNUSDT out of the coin universe (owner order after the registration: «лин не может быть в выборке. это неторгуемо»);
  scoin = the sensitivity row S-coin (LYNUSDT and AKEUSDT out, PS-1452 / PS-1459 § 3), spart = the sensitivity row S-part (LYNUSDT out and the lots with an entry participation above 100 % out, PS-1453 N3);
  the three checks against records that include LYNUSDT (b, the c0 continuity, the c0 repeats of the combos grid) are printed for `main` only.
  The routing guard (§ 7) reads `labels-nolyn.tsv` (the primary), `labels-scoin.tsv` and `labels-spart.tsv` when they exist next to the result dir.
  <result dir>/tables/<cost>-<view>/combos-cells-<host>.tsv, <result dir>/offstop-tables/offstop-{pairs,cells}-<host>.tsv, <result dir>/offstop-tables{,-outside}/offstop.md
Views: <cost>-off, <cost>-sstar, <cost>-<C>-<setting>, C in C2P C4P (rule P: the reading) and C2 C4 (rule T: «old reading», routes nothing).
"""
import csv
import os
import sys

ROOT = sys.argv[1]
SET = sys.argv[2] if len(sys.argv) > 2 else "main"
assert SET in ("main", "nolyn", "scoin", "spart")
SETDESC = {
    "main": "registered sample, includes LYN (owner: untradeable)",
    "nolyn": "LYNUSDT out of the coin universe, the primary numbers (owner order after PS-1459)",
    "scoin": "S-coin sensitivity: LYNUSDT and AKEUSDT out of the coin universe (PS-1452 / PS-1459 § 3)",
    "spart": "S-part sensitivity: LYNUSDT out and the lots with an entry participation above 100 % in the window `fill` out (PS-1453 N3)",
}
HOSTS = ("H-J", "H-H")
COSTS = ("c0", "c1", "c2", "c3")
PRIMARY = "c1"
SSTAR = "ihs=0.1;sg=10"
XS = (0.05, 0.1, 0.3, 0.5, 0.7, 1.0)
GS = (5, 10, 30, 60)
PS1442 = tuple("ihs=%s;sg=%d" % (x, g) for x in ("0.1", "0.3", "0.5", "0.7", "1") for g in (10, 30, 60))  # the 15 tails S* was the best of
REFS = (("C2P", "P"), ("C4P", "P"), ("C2", "T"), ("C4", "T"))
SETTINGS = ("default", "best")
BEST_NOTE = "best = the chart setting (6, 52, 21), T-selected, not tuned on P"
CORRECTION_MIN = 8


def fnum(v):
    try:
        return float(v)
    except (TypeError, ValueError):
        return float("nan")


def tsv(path):
    with open(path, encoding="utf-8", newline="") as fh:
        return list(csv.DictReader(fh, delimiter="\t"))


def tab(view, host):
    return tsv(os.path.join(ROOT, "tables", view, "combos-cells-%s.tsv" % host))


def pairs(host):
    return tsv(os.path.join(ROOT, "offstop-tables", "offstop-pairs-%s.tsv" % host))


def cellrows(host):
    return tsv(os.path.join(ROOT, "offstop-tables", "offstop-cells-%s.tsv" % host))


def stop_key(x, g):
    return "ihs=%s;sg=%d" % (("%g" % x), g)


def e_label(lo, hi):
    """PS-1448 § 6: «stop above» if the 5 % end of E is above 0, «MACD above» if the 95 % end is below 0, else inside the band."""
    if lo > 0:
        return "stop above"
    if hi < 0:
        return "MACD above"
    return "inside"


def addon_label(lo, hi, ref):
    """PS-1452 N1 for a MACD + stop row against a reference R: «add-on above» if the 5 % end > 0, «R above» if the 95 % end < 0, else inside."""
    if lo > 0:
        return "add-on above"
    if hi < 0:
        return "%s above" % ref
    return "inside"


PAIRS = {h: pairs(h) for h in HOSTS}
PAIR = {}
for h in HOSTS:
    for r in PAIRS[h]:
        PAIR[(h, r["cost"], r["cell_name"], r["ref_name"], r["ref_kind"])] = r
CELLS = {h: {(r["cost"], r["name"]): r for r in cellrows(h)} for h in HOSTS}
VIEW = {}


def view(cost, name, host):
    k = (cost, name, host)
    if k not in VIEW:
        VIEW[k] = tab("%s-%s" % (cost, name), host)
    return VIEW[k]


def srow(rows, stop, role="stop"):
    for r in rows:
        if r["role"] == role and r["stop"] == stop:
            return r
    return None


def leg(host, cost, c, setting):
    """S* against C on one host and cost row: the band from the C view, the point and the X / M / new-highs words from the pairs file."""
    rows = view(cost, "%s-%s" % (c, setting), host)
    r = srow(rows, SSTAR)
    p = PAIR.get((host, cost, "OFF + stop " + SSTAR, "%s %s" % (c, setting), "macd"))
    if r is None or p is None:
        return None
    lo, hi = fnum(r["off_eq_lo"]), fnum(r["off_eq_hi"])
    return {
        "E": e_label(lo, hi), "lo": lo, "hi": hi, "e_pt": fnum(p["e_pt_pct"]), "x_side": p["x_side"], "x_e": fnum(p["x_e_pt_pct"]),
        "xc": fnum(p["x_calmar_cell"]), "xr": fnum(p["x_calmar_ref"]), "mc": int(p["months_cell"]), "mr": int(p["months_ref"]), "mt": int(p["months_tie"]),
        "nh": p["new_highs_side"], "nh_vs_e": p["new_highs_vs_e"], "dd": r.get("off_dd", ""), "dd_lower": fnum(r.get("off_dd_lower_pct")),
        "ret": fnum(r["ret_pct"]), "dd_usd": fnum(r["dd_usd"]), "ret_ref": fnum(r.get("off_ref_ret_pct")), "ret_eq": fnum(r.get("off_eq_ret_pct")),
    }


def tails(host, cost, c, setting):
    """The 24 stop tails against C: E-label per tail (the surface lines, the trial correction)."""
    rows = view(cost, "%s-%s" % (c, setting), host)
    out = {}
    for r in rows:
        if r["role"] == "stop":
            out[r["stop"]] = (e_label(fnum(r["off_eq_lo"]), fnum(r["off_eq_hi"])), fnum(r["off_eq_ret_pct"]) - fnum(r["off_ref_ret_pct"]))
    return out


def neighbours(x, g):
    xi, gi = XS.index(x), GS.index(g)
    return [stop_key(XS[a], GS[b]) for a in (xi - 1, xi, xi + 1) for b in (gi - 1, gi, gi + 1)
            if 0 <= a < len(XS) and 0 <= b < len(GS) and (a, b) != (xi, gi)]


def n15_of(c, setting):
    """How many of the 15 PS-1442 tails have E «stop above» against C at c1 on H-J (the trial correction), and how many of the 15 rows exist."""
    t = tails("H-J", PRIMARY, c, setting)
    return sum(1 for k in PS1442 if t.get(k, ("",))[0] == "stop above"), sum(1 for k in PS1442 if k in t)


def label(c, setting, cost, corr):
    """The label of PS-1448 § 6 with A 1 (new highs), A 3 (X, M), C (the H-J trial correction), for one (C, cost row)."""
    L = {h: leg(h, cost, c, setting) for h in HOSTS}
    if any(v is None for v in L.values()):
        return "не посчитано: row missing", L, []
    notes = []
    eff = {}
    capped = False
    for h in HOSTS:
        e = L[h]["E"]
        eff[h] = e
        if h == "H-J" and e == "stop above" and not corr:
            # PS-1450 C: the H-J leg is printed as «selected only» and the label for that C cannot be above «partly» (a cap, not a move of the leg into the band;
            # the critic's F1 of 21.12: the first version read the leg as «inside», which gave «undecided» where the written rule gives «partly, toward the stop»)
            capped = True
            notes.append("H-J leg selected only (%d of the 15 PS-1442 tails have E «stop above» against %s %s at c1, below %d): the label is capped at «partly»" % (n15_of(c, setting)[0], c, setting, CORRECTION_MIN))
    nh_bad = {h: L[h]["nh_vs_e"] == "disagree" for h in HOSTS}
    stop_full = (not capped and all(eff[h] == "stop above" for h in HOSTS) and all(L[h]["mc"] >= 2 for h in HOSTS)
                 and all(L[h]["x_side"] == "cell" for h in HOSTS) and not any(nh_bad.values()))
    macd_full = (all(eff[h] == "MACD above" for h in HOSTS) and all(L[h]["mr"] >= 2 for h in HOSTS)
                 and all(L[h]["x_side"] == "ref" for h in HOSTS) and not any(nh_bad.values()))
    for h in HOSTS:
        if nh_bad[h]:
            notes.append("%s: new highs disagree with E (lowers an «above» label to «partly»)" % h)
    if stop_full:
        return "tight stop above MACD at equal drawdown", L, notes
    if macd_full:
        return "MACD above the tight stop at equal drawdown", L, notes
    es = [eff[h] for h in HOSTS]
    if "stop above" in es and "MACD above" not in es:
        return "partly, toward the stop", L, notes
    if "MACD above" in es and "stop above" not in es:
        return "partly, toward MACD", L, notes
    if "stop above" in es and "MACD above" in es:
        notes.append("the hosts disagree")
    return "undecided on 79 days", L, notes


def fmt(v, d=2):
    return "nan" if v != v else ("%." + str(d) + "f") % v


STOP_ABOVE = "tight stop above MACD at equal drawdown"
MACD_ABOVE = "MACD above the tight stop at equal drawdown"
SHORT = {STOP_ABOVE: "stop above", MACD_ABOVE: "MACD above", "partly, toward the stop": "partly, toward stop", "partly, toward MACD": "partly, toward MACD", "undecided on 79 days": "undecided"}


def opposite(l1, l2):
    """PS-1459 § 3: the opposite label of the carried one."""
    return (l1 == STOP_ABOVE and l2 == MACD_ABOVE) or (l1 == MACD_ABOVE and l2 == STOP_ABOVE)


def load_labels(tag):
    """The label of every (C, setting, cost) of a sensitivity set from `labels-<tag>.tsv` next to the result dir; None when the set was not run."""
    p = os.path.join(ROOT, "..", "labels-%s.tsv" % tag)
    if not os.path.exists(p):
        return None
    return {(r["C"], r["setting"], r["cost"]): r["label"] for r in tsv(p)}


def routing_of(l1, vetoes, missing):
    """PS-1448 § 2 + PS-1459 § 3: what the c1 label routes."""
    if l1 not in (STOP_ABOVE, MACD_ABOVE):
        return "routes nothing (label «%s»)%s" % (SHORT.get(l1, l1), "; § 2 «undecided»: the check month" if l1.startswith("undecided") else "")
    if vetoes:
        return "open (§ 2 «undecided»: the check month, both lines frozen)"
    if "S-coin" in missing:
        return "не посчитано (S-coin not run)"
    base = ("reference of the next MACD variants = OFF + tight stop (§ 2); the check month goes to the frozen line of this row with S* as its reference, not to OFF + stop alone (PS-1450 A 5, PS-1458 § 3)" if l1 == STOP_ABOVE
            else "C at that setting is the exit under which the limit ladder is titrated, the stop its add-on (§ 2)")
    return base + (" [S-part не посчитано, vetoes nothing]" if "S-part" in missing else "")


def main():
    out = []
    w = out.append
    w("# TK-1125 OFF + tight stop vs MACD P / T: the readings (PS-1448 + PS-1450 .. PS-1459), set `%s` (%s), generated by `tools/p42/tk1125/offstop_read.py`" % (
        SET, SETDESC[SET]))
    w("")
    w("Labels per the rule written before the run; a label, never a verdict. `best` for P: " + BEST_NOTE + ". The sensitivity rows are sets of their own, read by this same script and the same rule (PS-1452: the main label stays the reading, a sensitivity label does not replace it): S-coin = `scoin` (LYNUSDT, AKEUSDT out), S-part = `spart` (thin lots out); the routing guard reads them in § 7 of the primary set.")
    w("")
    # 1. acceptance checks of X and the c0 continuity
    w("## 1. Checks before any label")
    w("")
    for tag, d in (("--drop-day 2026-10-23", "offstop-tables"), ("--drop-day 2026-12-31 (a day outside the window)", "offstop-tables-outside")):
        p = os.path.join(ROOT, d, "offstop.md")
        if os.path.exists(p):
            with open(p, encoding="utf-8") as fh:
                txt = fh.read().strip().split("\n")
            w("`%s` (%s/offstop.md):" % (tag, d))
            w("")
            for ln in txt[:14]:
                w("    " + ln)
            w("")
    if SET == "main":
        w("(b) c0 rows after dropping 2026-10-23 (`x_calmar`), record: OFF 6.58 (H-J) / 6.41 (H-H), C2 best (rule T) 7.23 / 5.71, within ±0.01:")
        w("")
        w("| host | OFF x_calmar | record | C2 best x_calmar | record | within 0.01 |")
        w("|---|---|---|---|---|---|")
        rec = {"H-J": (6.58, 7.23), "H-H": (6.41, 5.71)}
        for h in HOSTS:
            a = CELLS[h].get(("c0", "OFF"))
            b = CELLS[h].get(("c0", "C2 best"))
            xa, xb = (fnum(a["x_calmar"]) if a else float("nan")), (fnum(b["x_calmar"]) if b else float("nan"))
            ok = abs(xa - rec[h][0]) <= 0.01 and abs(xb - rec[h][1]) <= 0.01
            w("| %s | %s | %.2f | %s | %.2f | %s |" % (h, fmt(xa, 4), rec[h][0], fmt(xb, 4), rec[h][1], "yes" if ok else "NO"))
        w("")
    if SET != "main":
        w("(b), the c0 continuity and the c0 repeats of the combos grid are checked against records that include LYNUSDT: printed for the registered set (`main`) only; the same code made these tables.")
        w("")
    w("(a) `calmar` = `calmar_days` for every cell in `offstop-tables-outside` (day 2026-12-31 is outside the window): max |difference| over cells per host:")
    w("")
    for h in HOSTS:
        p = os.path.join(ROOT, "offstop-tables-outside", "offstop-cells-%s.tsv" % h)
        if os.path.exists(p):
            rows = tsv(p)
            diffs = [abs(fnum(r["x_calmar"]) - fnum(r["calmar_days"])) for r in rows]
            w("- %s: %d cells, max |x_calmar − calmar_days| = %s" % (h, len(rows), fmt(max(diffs), 6)))
    w("")
    if SET == "main":
        w("c0 continuity (PS-1448 § 6): `ret_at_off_dd_pct` in `c0-off`, H-J, record 500.14 % (S*), 379.15 % (C2 best, rule T), 134.33 % (OFF); the reference is OFF in that view:")
        w("")
        r0 = view("c0", "off", "H-J")
        s_ = srow(r0, SSTAR)
        c2 = next((r for r in r0 if r["role"] == "combo0" and r["combo"] == "C2" and r["setting"] == "best"), None)
        off = next((r for r in r0 if r["role"] == "off"), None)
        for name, r, ref in (("S*", s_, 500.14), ("C2 best (T)", c2, 379.15), ("OFF", off, 134.33)):
            w("- %s: %s (record %.2f)" % (name, fmt(fnum(r["ret_at_off_dd_pct"])) if r else "nan", ref))
        w("")
        # book_key of the c0 repeats of the combos grid
        w("c0 rows that repeat the combos grid (PS-1448 § 4: the book must be the grid's; a difference is a code effect, printed before any reading):")
        w("")
        for h in HOSTS:
            ref = tsv(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kb", "task", "TK-1125", "macd-exit", "combos", "combos-cells-%s.tsv" % h))
            rk = {(r["role"], r["combo"], r["setting"], r["stop"]): r for r in ref}
            n = same = 0
            diff = []
            for r in view("c0", "off", h):
                key = (r["role"], r["combo"], r["setting"], r["stop"])
                if r["role"] in ("combo", "off") or key not in rk:
                    continue
                if r["role"] == "combo0" and r["combo"] not in ("C2", "C4"):
                    continue
                n += 1
                same += r["book_key"] == rk[key]["book_key"]
                if r["book_key"] != rk[key]["book_key"]:
                    diff.append("%s %s %s %s" % key)
            w("- %s: %d rows found in the combos grid, %d with the same `book_key`%s" % (h, n, same, "" if not diff else "; DIFFERENT: " + "; ".join(diff[:8])))
        w("")
    # 1b. the books
    w("## 1b. The books at c1 (each host, median over the 4 phases; `ret_pct` marked, % of D0 = 10 000 $, lot 500 $, 79 UTC days)")
    w("")
    w("| host | row | ret % | dd % | dd $ | calmar | lots | net $ | stop exits |")
    w("|---|---|---|---|---|---|---|---|---|")
    for h in HOSTS:
        for r in view(PRIMARY, "off", h):
            nm = None
            if r["role"] == "off":
                nm = "OFF"
            elif r["role"] == "stop" and r["stop"] in (SSTAR, "ihs=0.05;sg=5"):
                nm = "OFF + stop " + r["stop"]
            elif r["role"] == "combo0" and r["setting"] in SETTINGS:
                nm = "%s %s (rule %s)" % (r["combo"], r["setting"], dict(REFS).get(r["combo"], "?"))
            if nm:
                w("| %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (h, nm, fmt(fnum(r["ret_pct"])), fmt(fnum(r["dd_pct"])), fmt(fnum(r["dd_usd"]), 0), fmt(fnum(r["calmar"])), r["lots"], fmt(fnum(r["net_usd"]), 0), r["stop_exits"]))
    w("")
    # 2. the labels
    w("## 2. Labels on S* = X 0.1 %, G 10 s (primary: c1), per reference C and cost row")
    w("")
    w("Rule P is the reading, rule T is printed as «old reading» and routes nothing. The H-J trial correction (PS-1450 C): the S* leg counts as «stop above» only if ≥ %d of the 15 PS-1442 tails have E «stop above» against the same C at c1; the count at c1 is applied to every cost row of that C." % CORRECTION_MIN)
    w("")
    w("| C | setting | cost | label | E H-J (lo..hi) | E H-H (lo..hi) | M cell/ref/tie H-J | M H-H | X H-J / H-H | new highs H-J / H-H | notes |")
    w("|---|---|---|---|---|---|---|---|---|---|---|")
    LABELS = {}
    for c, rule in REFS:
        for s in SETTINGS:
            t15 = tails("H-J", PRIMARY, c, s)
            n15, found15 = n15_of(c, s)
            assert found15 == 15, "the 15 PS-1442 tails are not all in the C view: %d found" % found15
            corr = n15 >= CORRECTION_MIN
            for cost in COSTS:
                lab, L, notes = label(c, s, cost, corr)
                LABELS[(c, s, cost)] = (lab, L, notes, n15)
                if L.get("H-J") is None:
                    w("| %s | %s | %s | %s | | | | | | | |" % (c, s, cost, lab))
                    continue
                a, b = L["H-J"], L["H-H"]
                w("| %s%s | %s | %s | %s | %s %s..%s | %s %s..%s | %d/%d/%d | %d/%d/%d | %s / %s | %s / %s | %s |" % (
                    c, " (old reading)" if rule == "T" else "", s, cost, lab, a["E"], fmt(a["lo"]), fmt(a["hi"]), b["E"], fmt(b["lo"]), fmt(b["hi"]),
                    a["mc"], a["mr"], a["mt"], b["mc"], b["mr"], b["mt"], a["x_side"], b["x_side"], a["nh_vs_e"], b["nh_vs_e"],
                    "; ".join(notes) + ("; " + BEST_NOTE if rule == "P" and s == "best" else "")))
    w("")
    with open(os.path.join(ROOT, "..", "labels-%s.tsv" % SET), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("set\tC\trule\tsetting\tcost\tlabel\tE_H-J\tE_H-H\tn15_H-J\n")
        for c, rule in REFS:
            for s_ in SETTINGS:
                for cost in COSTS:
                    lab, L, _, n15_ = LABELS[(c, s_, cost)]
                    fh.write("%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%d\n" % (SET, c, rule, s_, cost, lab, L["H-J"]["E"] if L.get("H-J") else "", L["H-H"]["E"] if L.get("H-H") else "", n15_))
    w("«The cost moves the label» (c1 against c0 / c2 / c3):")
    w("")
    for c, rule in REFS:
        for s in SETTINGS:
            labs = {cost: LABELS[(c, s, cost)][0] for cost in COSTS}
            moves = [cost for cost in COSTS if labs[cost] != labs[PRIMARY]]
            w("- %s %s%s: c1 «%s»; %s" % (c, s, " (old reading)" if rule == "T" else "", labs[PRIMARY],
                                        ("the cost moves the label: " + ", ".join("%s «%s»" % (k, labs[k]) for k in moves)) if moves else "no cost row moves it"))
    w("")
    # 3. the points
    w("## 3. S* against C: the numbers behind the primary row (c1)")
    w("")
    w("| C | setting | host | E point % of D0 | band lo..hi | S* ret % | S* dd $ | S* ret at C's dd % | C ret % | D (S* drawdown vs C) | lower share % | X calmar S* / C | x_side | x_e % | months S*/C/tie |")
    w("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for c, rule in REFS:
        for s in SETTINGS:
            for h in HOSTS:
                L = leg(h, PRIMARY, c, s)
                if L is None:
                    continue
                w("| %s%s | %s | %s | %s | %s..%s | %s | %s | %s | %s | %s | %s | %s / %s | %s | %s | %d/%d/%d |" % (
                    c, " (old)" if rule == "T" else "", s, h, fmt(L["e_pt"]), fmt(L["lo"]), fmt(L["hi"]), fmt(L["ret"]), fmt(L["dd_usd"], 0), fmt(L["ret_eq"]),
                    fmt(L["ret_ref"]), L["dd"], fmt(L["dd_lower"], 1), fmt(L["xc"]), fmt(L["xr"]), L["x_side"], fmt(L["x_e"]), L["mc"], L["mr"], L["mt"]))
    w("")
    # 4. surface
    w("## 4. Surface of the 24 tails (c1; printed, not part of the label)")
    w("")
    w("«independence assumed, tails share books»: 1.2 of 24 are expected «stop above» under no effect (5 % one-sided). The tail with the largest E is «best of 24, selected», never an effect.")
    w("")
    w("| C | setting | host | tails «stop above» | tails «MACD above» | S* E-label | S* neighbours with the same label (of 8) | best of 24 (selected) E % | hint tail G 60 s (H-H) |")
    w("|---|---|---|---|---|---|---|---|---|")
    for c, rule in REFS:
        for s in SETTINGS:
            for h in HOSTS:
                t = tails(h, PRIMARY, c, s)
                if not t:
                    continue
                sa = sum(1 for v in t.values() if v[0] == "stop above")
                ma = sum(1 for v in t.values() if v[0] == "MACD above")
                se = t.get(SSTAR, ("n/a",))[0]
                nb = sum(1 for k in neighbours(0.1, 10) if t.get(k, ("",))[0] == se)
                best = max(t.items(), key=lambda kv: kv[1][1])
                hint = t.get("ihs=0.1;sg=60", ("n/a", float("nan")))
                w("| %s%s | %s | %s | %d | %d | %s | %d | %s %s | %s (%s) |" % (c, " (old)" if rule == "T" else "", s, h, sa, ma, se, nb, best[0], fmt(best[1][1]), hint[0], fmt(hint[1])))
    w("")
    # 5. MACD + stop rows
    w("## 5. The 4 MACD + stop rows (rule P, `best`, stop at G 5 s) against their three references (PS-1459 § 1; not primary)")
    w("")
    w("Bands from `<cost>-off` (twin: `twin_eq_*`; OFF + the same stop: `stop_eq_*`) and `<cost>-sstar` (`off_eq_*`). «add-on above» if the 5 % end > 0, «R above» if the 95 % end < 0. Every row is at `best`: " + BEST_NOTE + ".")
    w("")
    w("| cost | host | row | vs twin | vs OFF + same stop | vs S* |")
    w("|---|---|---|---|---|---|")
    for cost in COSTS:
        for h in HOSTS:
            offv = view(cost, "off", h)
            ssv = view(cost, "sstar", h)
            for r in offv:
                if r["role"] != "combo" or r["combo"] not in ("C2P", "C4P"):
                    continue
                same = r.get("same_book_as_twin") == "1"
                tw = "same" if same else addon_label(fnum(r["twin_eq_lo"]), fnum(r["twin_eq_hi"]), "twin")
                st = addon_label(fnum(r["stop_eq_lo"]), fnum(r["stop_eq_hi"]), "OFF+stop")
                sr = next((x for x in ssv if x["role"] == "combo" and x["combo"] == r["combo"] and x["setting"] == r["setting"] and x["stop"] == r["stop"]), None)
                ss = addon_label(fnum(sr["off_eq_lo"]), fnum(sr["off_eq_hi"]), "S*") if sr else "n/a"
                w("| %s | %s | %s %s + stop %s | %s | %s | %s |" % (cost, h, r["combo"], r["setting"], r["stop"], tw, st, ss))
    w("")
    # 6. taker share and slip
    w("## 6. Taker share and realized exit slip against the zero-cost twin (PS-1450 A 4)")
    w("")
    w("| host | cost | row | taker exits | taker % of lots | slip median bps | slip p95 bps |")
    w("|---|---|---|---|---|---|---|")
    for h in HOSTS:
        for cost in COSTS[1:]:
            for nm in ("OFF + stop " + SSTAR, "C2P best", "C4P best", "C2 best", "C4 best"):
                r = CELLS[h].get((cost, nm))
                if r:
                    w("| %s | %s | %s | %s | %s | %s | %s |" % (h, cost, nm, r["taker_n"], r["taker_pct"], r["slip_med_bps"], r["slip_p95_bps"]))
    w("")
    # 7. routing
    w("## 7. Routing (PS-1448 § 2 with the guard of PS-1459 § 3)")
    w("")
    if SET != "nolyn":
        w("This is the set `%s` (%s). The routing is read once, on the primary set: `readings-nolyn.md` § 7 (the guard needs the primary c1 and c2 labels beside the S-coin and the S-part labels)." % (SET, SETDESC[SET]))
        w("")
    else:
        w("The label on S* at c1 routes the next MACD work only if the OPPOSITE label is not read for the same C on S* at c2 (this set), in S-coin (LYNUSDT, AKEUSDT out) and in S-part (thin lots out; PS-1459 § 3). Opposite = «%s» against a c1 «%s», and the reverse. A veto only: a «partly», «undecided» or same-side label neither adds nor removes a carry. If a veto is read the routing of that C is «open» (§ 2 «undecided»: the check month with both lines frozen) and its c1 label stays printed. S-coin and S-part are read at the same cost row as the carried label (c1); the other cost rows are printed. Only the P rows route; the rule-T rows are the old reading." % (MACD_ABOVE, STOP_ABOVE))
        w("")
        side = {}
        for tag in ("scoin", "spart"):
            side[tag] = load_labels(tag)
        w("| C | setting | primary c1 | primary c2 | S-coin c0 / c1 / c2 / c3 | S-part c0 / c1 / c2 / c3 | veto read | routing |")
        w("|---|---|---|---|---|---|---|---|")
        for c, rule in REFS[:2]:
            for s in SETTINGS:
                l1, l2 = LABELS[(c, s, "c1")][0], LABELS[(c, s, "c2")][0]
                cols = []
                for tag in ("scoin", "spart"):
                    d = side[tag]
                    cols.append(" / ".join(SHORT.get(d[(c, s, k)], d[(c, s, k)]) for k in COSTS) if d else "не посчитано")
                vetoes = []
                if opposite(l1, l2):
                    vetoes.append("primary c2 «%s»" % l2)
                for tag, name in (("scoin", "S-coin"), ("spart", "S-part")):
                    d = side[tag]
                    if d and opposite(l1, d[(c, s, "c1")]):
                        vetoes.append("%s c1 «%s»" % (name, d[(c, s, "c1")]))
                missing = [name for tag, name in (("scoin", "S-coin"), ("spart", "S-part")) if not side[tag]]
                w("| %s | %s | %s | %s | %s | %s | %s | %s |" % (c, s, SHORT.get(l1, l1), SHORT.get(l2, l2), cols[0], cols[1],
                                                           "; ".join(vetoes) if vetoes else "none", routing_of(l1, vetoes, missing)))
        w("")
        w("S-part, when its filter did not pass the acceptance checks of PS-1452 / PS-1453 R3 or its list was not made on this run's `fills.tsv`, reads «S-part: не посчитано» and vetoes nothing (PS-1459 § 3); S-coin has no such fallback: without it the routing of an «above» label is «не посчитано».")
        w("")
    # 8. the lots that are out (S-part)
    if SET == "spart":
        w("## 8. The lots that are out, per row (PS-1452: count and net $ per row; the lots with the window unread stay in, their count per row is in the stats)")
        w("")
        w("`lotdrop.tsv` of each pass (the engine's count of the lots taken out of the cell's walk and their stored net, $; entries before 2026-12-19) next to the pass's `drop` stats (`lots`, `unread_nan` = lots whose window could not be read, they stay in; `above_bar_own_row` = lots above 100 % by their own row's participation; `out_by_pass_rule` = lots taken out of the row by the pass-wide rule). Totals per host and cost row (sums over the 4 phases and the 148 rows):")
        w("")
        w("| host | pass | cells | lots | unread (stay in) | lots out | net $ of the lots out |")
        w("|---|---|---|---|---|---|---|")
        for h in HOSTS:
            for ph in (0, 250, 500, 750):
                pid = "%s-p%d" % (h, ph)
                ld = os.path.join(ROOT, pid, "out", "lotdrop.tsv")
                st = os.path.join(ROOT, pid, "drop-stats.tsv")
                if not (os.path.exists(ld) and os.path.exists(st)):
                    w("| %s | %s | | | | | не посчитано: no lotdrop.tsv / drop-stats.tsv |" % (h, pid))
                    continue
                lr, sr = tsv(ld), tsv(st)
                w("| %s | %s | %d | %d | %d | %d | %s |" % (h, pid, len(lr), sum(int(r["lots"]) for r in sr), sum(int(r["unread_nan"]) for r in sr),
                                                          sum(int(r["lots_out"]) for r in lr), fmt(sum(fnum(r["net_usd_out"]) for r in lr), 2)))
        w("")
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print("\n".join(out))


main()
