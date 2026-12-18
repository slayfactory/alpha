#!/usr/bin/env python3
"""TK-1125 G128 tables (glue, Python): the per-cell CSVs of `alpha-wick agg` (every number is computed in Rust: money, % exited, the largest drawdowns) pivoted into the tables of the README; the only things done here are
the pivot, the sign of a difference to the control cell and the count of phases that meet the thesis line.
  tables <entries dir (bases.tsv)> <agg dir> <out dir>      writes exits-long.csv, caps-long.csv, tables.md
Columns of the null (the rule of the record's §1.2) are written EMPTY: the Rust nulls land separately, there are no Python nulls here."""
import csv
import os
import re
import sys

PH = (0, 250, 500, 750)
BASES = (("R2 base: W60, floor 2 % of the price, share 5 / 30 s", "r2:W60-f2-"), ("P8 W120: W120, own p15 floor, share 5 / 30 s", "r2:W120-p15-"))
NULL_COLS = ("null_dd_p5_pct", "null_money_p95_pct")


def rd(path):
    with open(path, encoding="utf-8") as fh:
        return list(csv.DictReader(fh))


def fnum(x):
    return float(x) if x not in ("", "nan", "NaN") else float("nan")


def f1(x):
    return "n/a" if x != x else f"{x:.1f}"


def main(ent, agg, out):
    tags = {}
    with open(os.path.join(ent, "bases.tsv"), encoding="utf-8") as fh:
        next(fh)
        for ln in fh:
            t, b = ln.rstrip("\n").split("\t")
            tags[t] = b
    os.makedirs(out, exist_ok=True)
    exits_long, caps_long, md = [], [], []
    for title, pre in BASES:
        plain = next(t for t, b in tags.items() if b == pre + "a0.33@5/30")
        # ---- exits on the plain fills: one CSV per phase, rows = cells
        per = {}
        for ph in PH:
            per[ph] = {r["cell"]: r for r in rd(os.path.join(agg, f"fills-{plain}-ph{ph}.csv"))}
        cells = list(per[PH[0]].keys())
        ctrl = "ctrl-live"
        for ph in PH:
            for c in cells:
                r = per[ph][c]
                cr = per[ph][ctrl]
                exits_long.append(dict(base=pre.rstrip("-"), phase=ph, cell=c, fills=r["fills"], exited=r["exited"], pct_exited=r["pct_exited"], money_usd=r["money_usd"], money_pct_of_no_exit=r["money_pct_ctrl"],
                                       dd_real_pct=r["dd_real_pct"], dd_real_coin=r["dd_real_coin"], dd_mtm_pct=r["dd_mtm_pct"], dd_mtm_coin=r["dd_mtm_coin"], ctrl_dd_real_pct=cr["dd_real_pct"], ctrl_dd_mtm_pct=cr["dd_mtm_pct"],
                                       coins_no_capital=r["coins_no_capital"], **{k: "" for k in NULL_COLS}))
        md.append(f"### {title} — the exits on the base fills (denominator: the SAME base and phase with no exit rule, the base's own live-centre exit `ctrl-live`)\n")
        md.append("Money = % of the no-exit money of the same phase; largest drawdown = the largest over the coins, % of the coin's one capital; «exited» = % of the base's fills closed by the new rule. Phases +0 / +250 / +500 / +750 ms.\n")
        c0 = per[0][ctrl]
        md.append("| cell | money % of no-exit | largest dd realised % | largest dd at 1-s marks % | % fills exited | phases with dd realised AND marked below no-exit, money ≥ 50 % |")
        md.append("|---|---|---|---|---|---|")
        for c in cells:
            if c == ctrl:
                md.append(f"| **{c}** (no exit: money $ ; dd %) | " + " / ".join(f"${fnum(per[p][c]['money_usd']):.0f}" for p in PH) + " | " + " / ".join(f1(fnum(per[p][c]["dd_real_pct"])) for p in PH) + " | " + " / ".join(f1(fnum(per[p][c]["dd_mtm_pct"])) for p in PH) + " | - | - |")
                continue
            ok_both = ok_real = ok_mtm = ok_money = 0
            for p in PH:
                r, cr = per[p][c], per[p][ctrl]
                money_ok = fnum(r["money_pct_ctrl"]) >= 50.0
                lo_r = fnum(r["dd_real_pct"]) < fnum(cr["dd_real_pct"])
                lo_m = fnum(r["dd_mtm_pct"]) < fnum(cr["dd_mtm_pct"])
                ok_money += money_ok
                ok_real += lo_r and money_ok
                ok_mtm += lo_m and money_ok
                ok_both += lo_r and lo_m and money_ok
            md.append(f"| {c} | " + " / ".join(f1(fnum(per[p][c]["money_pct_ctrl"])) for p in PH) + " | " + " / ".join(f1(fnum(per[p][c]["dd_real_pct"])) for p in PH) + " | " + " / ".join(f1(fnum(per[p][c]["dd_mtm_pct"])) for p in PH)
                      + " | " + " / ".join(f1(fnum(per[p][c]["pct_exited"])) for p in PH) + f" | **{ok_both} of 4** (realised alone {ok_real}, marked alone {ok_mtm}, money ≥ 50 % {ok_money}) |")
        md.append("")
        # ---- caps: the variants of the base
        md.append(f"### {title} — R3's cap × re-entry × arm on the base (mode 1: a refused rung is re-armed; arm = the selector's window, 24 h = the base's own, 12 h = P7b's A3)\n")
        md.append("Money = % of the base with no cap, no re-entry, arm 24 h at the SAME phase (and, for the 12 h arm, also % of the same arm with no cap and no re-entry); drawdowns in % of the coin's capital.\n")
        md.append("| arm | cap | re-entry | fills | money % of base | money % of same-arm no-cap | largest dd realised % | largest dd at 1-s marks % |")
        md.append("|---|---|---|---|---|---|---|---|")
        var = {}
        for t, b in tags.items():
            if b.startswith(pre) and b != pre + "a0.33@5/30" or t == plain:
                m = re.search(r"-cap(none|\d+)-re(on|off)(?:-arm(\d+)m(\d+)k)?$", b)
                if t == plain:
                    cap, re_, arm = "none", "off", "24 h"
                elif m:
                    cap, re_, arm = m.group(1), m.group(2), ("24 h" if not m.group(3) else f"{int(m.group(3)) // 60} h")
                else:
                    m2 = re.search(r"-arm(\d+)m(\d+)k$", b)
                    cap, re_, arm = "none", "off", f"{int(m2.group(1)) // 60} h"
                var[(arm, cap, re_)] = t
        data = {}
        for key, t in var.items():
            for ph in PH:
                path = os.path.join(agg, f"fills-{t}-ph{ph}.csv")
                if os.path.exists(path):
                    r = {x["cell"]: x for x in rd(path)}["ctrl-live"]
                    data[(key, ph)] = r
        base_money = {ph: fnum(data[(("24 h", "none", "off"), ph)]["money_usd"]) for ph in PH}
        arm_money = {(a, ph): fnum(data[((a, "none", "off"), ph)]["money_usd"]) for a in ("24 h", "12 h") for ph in PH if ((a, "none", "off"), ph) in data}
        order = lambda k: (k[0] != "24 h", {"none": 0, "2": 2, "3": 3, "5": 5}[k[1]], k[2] == "on")
        for key in sorted(var, key=order):
            arm, cap, re_ = key
            if any((key, ph) not in data for ph in PH):
                continue
            rows = [data[(key, ph)] for ph in PH]
            mb = [100.0 * fnum(r["money_usd"]) / base_money[ph] for r, ph in zip(rows, PH)]
            ma = [100.0 * fnum(r["money_usd"]) / arm_money[(arm, ph)] for r, ph in zip(rows, PH)]
            md.append(f"| {arm} | {cap} | {re_} | " + " / ".join(r["fills"] for r in rows) + " | " + " / ".join(f1(x) for x in mb) + " | " + " / ".join(f1(x) for x in ma) + " | "
                      + " / ".join(f1(fnum(r["dd_real_pct"])) for r in rows) + " | " + " / ".join(f1(fnum(r["dd_mtm_pct"])) for r in rows) + " |")
            for r, ph, x, y in zip(rows, PH, mb, ma):
                caps_long.append(dict(base=pre.rstrip("-"), phase=ph, arm=arm, cap=cap, reentry=re_, fills=r["fills"], money_usd=r["money_usd"], money_pct_of_base=f"{x:.4f}", money_pct_of_same_arm_no_cap=f"{y:.4f}",
                                      dd_real_pct=r["dd_real_pct"], dd_real_coin=r["dd_real_coin"], dd_mtm_pct=r["dd_mtm_pct"], dd_mtm_coin=r["dd_mtm_coin"], coins_no_capital=r["coins_no_capital"], **{k: "" for k in NULL_COLS}))
        md.append("")
    for name, rows in (("exits-long.csv", exits_long), ("caps-long.csv", caps_long)):
        with open(os.path.join(out, name), "w", encoding="utf-8", newline="") as fh:
            w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()))
            w.writeheader()
            w.writerows(rows)
    with open(os.path.join(out, "tables.md"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(md) + "\n")
    print(f"tables: {len(exits_long)} exit rows, {len(caps_long)} cap rows -> {out}")


if __name__ == "__main__":
    main(*sys.argv[2:5]) if sys.argv[1] == "tables" else sys.exit("usage: tables <entries dir> <agg dir> <out dir>")
