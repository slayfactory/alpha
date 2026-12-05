#!/usr/bin/env python3
"""TK-863 phase 3 (static, no engine P&L): N4 (true higher-timeframe level at L) and N5 (room below L) on the base trades of A (01.01–24.11), split A1 = m01–m06, A2 = wa wb wc n1.

  python3 phase3.py <features.csv (fixed dissect)> <cells dir with ftab_<w>.csv> > phase3.md       (srv)

Joins every A trade (sym, signal ms − window base) to its candidate row of the ftab (the same code computes the features for the engine cells), gates the ftab features against the
dissect features of the same trades, then prints the N4 / N5 tables. «found on this data»: nothing here is a test; a cell is added only by the written criterion below.

Criterion for an N4 engine cell (written before the numbers were read): the set WITHOUT a true HTF level (n4_any_t5 = 0) has Σ $ < 0 and n ≥ 20 in A1 AND in A2, and for every tolerance tier
(t2 / t5 / t10) the mean per trade of the set WITH a level is above the mean of the set without, in A1 AND in A2.
"""
import csv
import sys

import numpy as np

sys.path.insert(0, __file__.rsplit("/", 1)[0] if "/" in __file__ else ".")
import dissect as D  # noqa: E402

A1 = ["m01", "m02", "m03", "m04", "m05", "m06"]
A2 = ["wa", "wb", "wc", "n1"]
BASE = {w: D.ms(t0) for w, t0, *_ in D.WIN}


def fnum(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return float("nan")


def load(feat_csv, cells):
    tabs = {}
    rows = []
    for r in csv.DictReader(open(feat_csv)):
        w = r["src"]
        if w not in BASE:
            continue
        if w not in tabs:
            tabs[w] = {(t["sym"], int(t["sig_ms"])): t for t in csv.DictReader(open(f"{cells}/ftab_{w}.csv"))}
        rel = int(float(r["sig_ms"])) - BASE[w]
        t = tabs[w].get((r["sym"], rel))
        rows.append((r, t, w))
    return rows


def grp(rows):
    p = np.array([fnum(r["pnl5"]) for r, _, _ in rows])
    st = [r["kind"] == "stop" for r, _, _ in rows]
    return dict(n=len(p), tot=p.sum() if len(p) else 0.0, mean=p.mean() if len(p) else float("nan"), ns=sum(st), ss=p[np.array(st, bool)].sum() if sum(st) else 0.0,
                nw=int((p > 0).sum()), aw=p[p > 0].mean() if (p > 0).any() else float("nan"))


def cell(g):
    return f"{g['n']} · {g['tot']:+.1f} · {g['mean']:+.2f} · {g['ns']}/{g['ss']:+.0f}" if g["n"] else "0"


def table(title, rows, keyf, order):
    print(f"\n**{title}**\n\n| group | A1 n · Σ $ · mean · stops n/$ | A2 n · Σ $ · mean · stops n/$ | A n · Σ $ · mean · stops n/$ |\n|---|---|---|---|")
    for k in order:
        a1 = [x for x in rows if x[2] in A1 and keyf(x) == k]
        a2 = [x for x in rows if x[2] in A2 and keyf(x) == k]
        print(f"| {k} | {cell(grp(a1))} | {cell(grp(a2))} | {cell(grp(a1 + a2))} |")


def main(feat_csv, cells):
    rows = load(feat_csv, cells)
    miss = [x for x in rows if x[1] is None]
    rows = [x for x in rows if x[1] is not None]
    print(f"A trades {len(rows) + len(miss)} (A1 {sum(1 for x in rows + miss if x[2] in A1)}, A2 {sum(1 for x in rows + miss if x[2] in A2)}); joined to a candidate row {len(rows)}, missing {len(miss)}\n")
    # gate ftab vs dissect
    for a, b in (("age_last_min", "age_last_min"), ("age_first_min", "age_first_min"), ("span_min", "span_min"), ("gap1_min", "gap1_min"), ("n_mem", "n_mem"), ("natr30", "natr30"),
                 ("n4_any_t5", "n4_any_t5"), ("n4_4h_t5", "n4_4h_t5"), ("n4_1d_t5", "n4_1d_t5")):
        ok = sum(1 for r, t, _ in rows if (np.isnan(fnum(r[b])) and np.isnan(fnum(t[a]))) or abs(fnum(r[b]) - fnum(t[a])) <= 1e-4 * max(1.0, abs(fnum(r[b]))))
        print(f"- gate ftab vs dissect, {a}: {ok}/{len(rows)} equal")
    # N4
    def n4(tier):
        return lambda x: ("NA" if np.isnan(fnum(x[1][f"n4_any_{tier}"])) else ("level" if fnum(x[1][f"n4_any_{tier}"]) > 0 else "no level"))
    for tier, tol in (("t2", "0.2 %"), ("t5", "0.5 %"), ("t10", "1.0 %")):
        table(f"N4 true HTF swing low (4h or 1d, k=1) within {tol} of L, closed before the first pivot", rows, n4(tier), ["level", "no level", "NA"])
    for nm, col in (("4h only", "n4_4h_t5"), ("1d only", "n4_1d_t5")):
        table(f"N4 {nm}, 0.5 %", rows, lambda x, col=col: "NA" if np.isnan(fnum(x[1][col])) else ("level" if fnum(x[1][col]) > 0 else "no level"), ["level", "no level", "NA"])
    # criterion
    ok = True
    for tier in ("t2", "t5", "t10"):
        for half, ws in (("A1", A1), ("A2", A2)):
            yes = grp([x for x in rows if x[2] in ws and n4(tier)(x) == "level"])
            no = grp([x for x in rows if x[2] in ws and n4(tier)(x) == "no level"])
            good = yes["n"] > 0 and no["n"] > 0 and yes["mean"] > no["mean"]
            ok &= good
            print(f"- criterion {tier} {half}: mean with level {yes['mean']:+.2f} (n {yes['n']}) vs without {no['mean']:+.2f} (n {no['n']}) -> {'ok' if good else 'NOT ok'}")
    for half, ws in (("A1", A1), ("A2", A2)):
        no = grp([x for x in rows if x[2] in ws and n4("t5")(x) == "no level"])
        good = no["n"] >= 20 and no["tot"] < 0
        ok &= good
        print(f"- criterion no-level set t5 {half}: n {no['n']} Σ {no['tot']:+.1f} -> {'ok' if good else 'NOT ok'}")
    print(f"\n**N4 engine cell: {'ADD' if ok else 'NOT added'}** (the written criterion)\n")
    # N5
    def room(x):
        v = fnum(x[1]["room7_take"])
        if np.isnan(v):
            return "NA"
        return "0 (L is the 7 d floor)" if x[1]["room7_pct"] in ("0", "0.0") else ("(0, 1) take" if v < 1 else "[1, 2) takes" if v < 2 else "[2, 4) takes" if v < 4 else ">= 4 takes")
    table("N5 as written: room = (L − lowest 30m low of the last 7 d) / L, in first takes (1 take = 1 × engine NATR of minute t−1); members' own lows included", rows, room,
          ["0 (L is the 7 d floor)", "(0, 1) take", "[1, 2) takes", "[2, 4) takes", ">= 4 takes", "NA"])

    def roomx(x):
        v = fnum(x[1]["room7x_take"]) if "room7x_take" in x[1] else float("nan")
        if np.isnan(v):
            return "NA"
        return "< 0 (no older low below L)" if v < 0 else "[0, 1) take" if v < 1 else "[1, 2) takes" if v < 2 else "[2, 4) takes" if v < 4 else ">= 4 takes"
    table("N5x: the same with the members' 30m bars (±2 bars) EXCLUDED from the 7 d floor — an OLDER low below the support", rows, roomx,
          ["< 0 (no older low below L)", "[0, 1) take", "[1, 2) takes", "[2, 4) takes", ">= 4 takes", "NA"])
    tot = grp(rows)
    print(f"\nA total: {cell(tot)}  (n · Σ $ · mean · stops n/$)")


if __name__ == "__main__":
    main(*sys.argv[1:3])
