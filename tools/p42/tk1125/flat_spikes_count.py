#!/usr/bin/env python3
"""TK-1125 «flat with spikes»: the descriptive count on the stored one-position positions (wk-pa / wk-pb).

Glue only (В-339): set membership and sums over stored files, no new measure. The rule (the flag cells, the statuses, the
tables, the stop conditions) is `kb/task/TK-1125/flat-spikes/SPEC.md` § 8, committed BEFORE the `money` stage was run.

  --stage counts   no `usd` is printed (the file column is not even stored): fills and positions per status
  --stage money    the same statuses with the $ of the positions and of the lots, by coin

Inputs (srv): the gate output of `alpha-wickfit regime --cells count-cells.tsv` for ONE part (`<gate>/<part>/fills-<cell>.tsv`,
`gate-<cell>.csv`), the base fills file of that part, the equity output of the one-position walk (`fills-ctrl-live-onepos.tsv`
with the `ep` column = the position, `episodes-ctrl-live-onepos.tsv`).
"""
import argparse
import csv
import os
import sys
from collections import defaultdict

SPIKE_W = (15, 30)


def flag_table():
    """(name, form, [gate cells that must all keep the fill]) in the printed order; nothing is dropped after the run."""
    out = []
    for w in SPIKE_W:
        for q in (30, 50):
            for s in (1, 3):
                out.append((f"FC-w{w}-q{q}-s{s}", "centre flat + spikes", [f"k1-w{w}-q{q}", f"c8-w{w}-q100-s{s}"]))
    for w in SPIKE_W:
        for s in (1, 3):
            out.append((f"PF-w{w}-q50-s{s}", "price flat + spikes (C8)", [f"c8-w{w}-q50-s{s}"]))
    for w in SPIKE_W:
        for s in (1, 3):
            out.append((f"QF-w{w}-q50-s{s}", "quiet + spikes (C8q)", [f"c8q-w{w}-q50-s{s}"]))
    for w in SPIKE_W:
        for q in (30, 50):
            out.append((f"ref-flat-w{w}-q{q}", "reference: centre flat only", [f"k1-w{w}-q{q}"]))
    for w in SPIKE_W:
        for s in (1, 3):
            out.append((f"ref-spike-w{w}-s{s}", "reference: spikes only (flat test true)", [f"c8-w{w}-q100-s{s}"]))
    for w in SPIKE_W:
        out.append((f"ref-flattrue-w{w}", "reference: the flat test of the spikes-only cell (s0)", [f"c8-w{w}-q100-s0"]))
    return out


DISPLAY = ("FC-w30-q50-s1", "FC-w15-q30-s3")  # the loosest and the strictest centre-form parameters, fixed in SPEC § 8


def read_tsv(path, cols):
    """The rows of a tab file with a header (lines starting with `#meta` skipped): dicts of the named columns."""
    rows = []
    head = None
    with open(path, newline="") as f:
        for line in f:
            if line.startswith("#meta"):
                continue
            parts = line.rstrip("\n").split("\t")
            if head is None:
                head = parts
                idx = {c: head.index(c) for c in cols}
                continue
            rows.append({c: parts[i] for c, i in idx.items()})
    return rows


def key_of(sym, t_in, level):
    """A fill: several rungs can fill at one print (same `sym`, `t_in`), so the entry level is part of the key."""
    return (sym, int(float(t_in)), float(f"{float(level):.10g}"))


def load_cell(gate, part, cell):
    kept = set()
    for r in read_tsv(os.path.join(gate, part, f"fills-{cell}.tsv"), ("sym", "t_in", "level")):
        kept.add(key_of(r["sym"], r["t_in"], r["level"]))
    unknown, fills, refused = {}, 0, 0
    with open(os.path.join(gate, part, f"gate-{cell}.csv"), newline="") as f:
        for r in csv.DictReader(f):
            unknown[r["sym"]] = int(r["unknown"])
            fills += int(r["fills"])
            refused += int(r["refused"])
    if len(kept) != fills - refused:
        sys.exit(f"STOP {cell}: kept rows {len(kept)} != fills {fills} - refused {refused}")
    return kept, unknown, fills


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--stage", choices=("counts", "money"), required=True)
    ap.add_argument("--month", required=True)
    ap.add_argument("--part", required=True)
    ap.add_argument("--gate", required=True)
    ap.add_argument("--base", required=True, help="the base fills file of the part (the gate's input)")
    ap.add_argument("--equity", required=True, help="the equity output dir of the one-position walk")
    ap.add_argument("--source-fail", default="")
    ap.add_argument("--stored", default="", help="the stored v6 gate dir of the month (check C0: the 8 price-form cells of this run against it)")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    money = a.stage == "money"

    # the stored one-position fills: key, position; the $ only in the money stage
    fcols = ("sym", "t_in", "level", "ep") + (("usd",) if money else ())
    fills = read_tsv(os.path.join(a.equity, "fills-ctrl-live-onepos.tsv"), fcols)
    eps = read_tsv(os.path.join(a.equity, "episodes-ctrl-live-onepos.tsv"), ("ep", "sym", "n_fills") + (("usd",) if money else ()))
    keys = [key_of(r["sym"], r["t_in"], r["level"]) for r in fills]
    if len(set(keys)) != len(keys):
        sys.exit("STOP: duplicate (sym, t_in, level) in the stored fills")
    base_rows = read_tsv(a.base, ("sym", "t_in", "level"))
    base = {key_of(r["sym"], r["t_in"], r["level"]) for r in base_rows}
    if len(base) != len(base_rows):
        sys.exit("STOP: duplicate (sym, t_in, level) in the base fills")
    if base != set(keys):
        sys.exit(f"STOP: base fill set {len(base)} != stored one-position fills {len(keys)}")
    ep_of = [int(r["ep"]) for r in fills]
    lots = defaultdict(list)
    for i, e in enumerate(ep_of):
        lots[e].append(i)
    if len(eps) != len(lots) or any(len(lots[int(e["ep"])]) != int(e["n_fills"]) for e in eps):
        sys.exit("STOP: episodes do not match the lots of the fills file")
    sym_of = [r["sym"] for r in fills]
    usd = [float(r["usd"]) for r in fills] if money else None
    pusd = {}
    if money:
        for e in eps:
            tot = sum(usd[i] for i in lots[int(e["ep"])])
            if abs(tot - float(e["usd"])) > 5e-3:
                sys.exit(f"STOP: position {e['ep']} lots {tot:.4f} != episode {e['usd']}")
            pusd[int(e["ep"])] = tot
    src_fail = set(open(a.source_fail).read().split()) if a.source_fail and os.path.exists(a.source_fail) else set()
    print(f"{a.month} {a.part}: fills {len(keys)}, positions {len(eps)}, coins {len(set(sym_of))}, base set equal")

    cells = {}
    need = {c for _, _, comp in flag_table() for c in comp}
    for c in sorted(need):
        cells[c] = load_cell(a.gate, a.part, c)
        if cells[c][2] != len(keys):
            sys.exit(f"STOP {c}: gate fills {cells[c][2]} != {len(keys)}")

    if a.stored:  # check C0: the same cells of the registered v6 gate; this run has no price-unknown list, so only unknown -> known may change
        for w in SPIKE_W:
            for s_ in (1, 3):
                for kind in ("c8", "c8q"):
                    c = f"{kind}-w{w}-q50-s{s_}"
                    old, old_unk, _ = load_cell(a.stored, a.part, c)
                    new = cells[c][0]
                    gone = [k for k in old if k not in new]
                    came = [k for k in new if k not in old]
                    came_in_unknown_coin = sum(1 for k in came if old_unk.get(k[0], 0) > 0)
                    print(f"C0 {c}: stored kept {len(old)}, now {len(new)}, left the kept set {len(gone)} (expected: the listed coins' fills now read), entered {len(came)} (expected 0; on coins unknown in the stored run {came_in_unknown_coin})")

    cnt_rows, money_rows, coin_rows, loser_rows = [], [], {}, []
    tot_usd = sum(pusd.values()) if money else 0.0
    for name, form, comp in flag_table():
        st = []
        for i, k in enumerate(keys):
            if any(k not in cells[c][0] for c in comp):
                st.append("unflagged")
            elif all(cells[c][1].get(sym_of[i], 0) == 0 for c in comp):
                st.append("flagged")
            else:
                st.append("unclear")
        pst = {}
        for e, idx in lots.items():
            s = {st[i] for i in idx}
            if "unclear" in s:
                pst[e] = "unclear"
            elif s == {"flagged"}:
                pst[e] = "all"
            elif s == {"unflagged"}:
                pst[e] = "none"
            else:
                pst[e] = "some"
        fc = {s: st.count(s) for s in ("flagged", "unflagged", "unclear")}
        pc = {s: sum(1 for v in pst.values() if v == s) for s in ("all", "some", "none", "unclear")}
        cf = len({sym_of[i] for i, s in enumerate(st) if s == "flagged"})
        cu = len({sym_of[i] for i, s in enumerate(st) if s == "unclear"})
        cnt_rows.append([a.month, name, form, len(keys), fc["flagged"], fc["unflagged"], fc["unclear"], len(lots),
                         pc["all"], pc["some"], pc["none"], pc["unclear"], cf, cu])
        if not money:
            continue

        def agg(items):
            n = len(items)
            w = [x for x in items if x > 0]
            l = [x for x in items if x < 0]
            return n, sum(items), len(w), sum(w), len(l), sum(l)

        for level, statuses, groups in (
            ("position", ("all", "some", "none", "unclear"), {s: [pusd[e] for e, v in pst.items() if v == s] for s in ("all", "some", "none", "unclear")}),
            ("lot", ("flagged", "unflagged", "unclear"), {s: [usd[i] for i, v in enumerate(st) if v == s] for s in ("flagged", "unflagged", "unclear")}),
        ):
            n_all = sum(len(g) for g in groups.values())
            for s in statuses:
                n, u, nw, uw, nl, ul = agg(groups[s])
                money_rows.append([a.month, name, level, s, n, f"{100 * n / n_all:.2f}", f"{u:.2f}", f"{100 * u / tot_usd:.2f}", nw, f"{uw:.2f}", nl, f"{ul:.2f}"])
        # the one-fill losers (n_fills == 1 and usd < 0), by status
        one = [e for e, idx in lots.items() if len(idx) == 1]
        lose = [e for e in one if pusd[e] < 0]
        row = [a.month, name, len(one), len(lose), f"{sum(pusd[e] for e in lose):.2f}"]
        for s in ("all", "none", "unclear"):
            sel = [e for e in lose if pst[e] == s]
            row += [len(sel), f"{sum(pusd[e] for e in sel):.2f}"]
        loser_rows.append(row)
        # by coin
        by = defaultdict(lambda: defaultdict(lambda: [0, 0.0]))
        for e, v in pst.items():
            sym = sym_of[lots[e][0]]
            by[sym][v][0] += 1
            by[sym][v][1] += pusd[e]
            by[sym]["total"][0] += 1
            by[sym]["total"][1] += pusd[e]
        coin_rows[name] = by

    def w_csv(fn, head, rows):
        with open(os.path.join(a.out, fn), "w", newline="") as f:
            w = csv.writer(f)
            w.writerow(head)
            w.writerows(rows)

    w_csv(f"counts-{a.month}.csv", ["month", "flag", "form", "fills", "fills_flagged", "fills_unflagged", "fills_unclear", "positions",
                                    "pos_all_flagged", "pos_some_flagged", "pos_none_flagged", "pos_unclear", "coins_with_flagged", "coins_unclear"], cnt_rows)
    if not money:
        return
    w_csv(f"money-{a.month}.csv", ["month", "flag", "level", "status", "n", "pct_n", "usd", "pct_of_month_usd", "n_win", "usd_win", "n_lose", "usd_lose"], money_rows)
    w_csv(f"loser-{a.month}.csv", ["month", "flag", "one_fill_positions", "one_fill_losers", "usd_losers", "losers_all_flagged_n", "losers_all_flagged_usd",
                                   "losers_none_n", "losers_none_usd", "losers_unclear_n", "losers_unclear_usd"], loser_rows)
    rows = []
    for name, by in coin_rows.items():
        for sym in sorted(by):
            g = by[sym]
            rows.append([a.month, name, sym, int(sym in src_fail), g["total"][0], f"{g['total'][1]:.2f}"]
                        + [x for s in ("all", "some", "none", "unclear") for x in (g[s][0], f"{g[s][1]:.2f}")])
    w_csv(f"coin-{a.month}.csv", ["month", "flag", "sym", "source_fail", "positions", "usd", "all_n", "all_usd", "some_n", "some_usd", "none_n", "none_usd", "unclear_n", "unclear_usd"], rows)
    print(f"month $ total {tot_usd:.2f}")


if __name__ == "__main__":
    main()
