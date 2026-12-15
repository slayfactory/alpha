#!/usr/bin/env python3
"""TK-1114 part N, F4: the pools of the critic's null on REAL windows against the engine's own trades.

What the null calls `need` is the set of signals an action changes: for a rule exit, the signals whose outcome under the cell's exit config differs with the rule and without it; for a `from=` filter,
the signals the filter drops. Nothing independent said that this set on real data is what the engine changes. This tool compares, per cell and window, the identity (sym, level, sig_ms) of

  need (the grid's)  with  the engine trades that differ between the cell's run and its twin without the action (the per-trade files `xref-<cell>.csv` the engine writes with `P42_XCELLS`);
  pool (the grid's: the rows the donor timer changes)  with  the engine trades that differ between the donor's run (`xx=<timer column>`) and the twin.

Three classes of engine difference: CHANGED (the same trade in both runs, another exit_ms / kind / takes / net), ONLY-ACTION and ONLY-TWIN (a trade in one run only: a slot taken or freed by another trade — the
portfolio's knock-on, which a signal-level `need` does not count). The like-for-like test is the set equality  need ∩ twin trades == CHANGED ∪ ONLY-TWIN-by-the-action;  a cell-window where it fails is listed with
the identities, never folded into a total.

  pools_vs_engine.py prep    <run.json of the rule run> <grid cells file> <entry cell file> <out dir>      -> <out>/map.tsv, <out>/eng_cells.txt, <out>/xe_cols.txt
  pools_vs_engine.py rule    <map.tsv> <signull-ident.csv> <engine tables root> <report prefix>
  pools_vs_engine.py mask    <run.json of the mask run> <signull-ident.csv> <dir with eng_mask_<entry>/tables/<w>/<entry>/xref-x_<entry>.csv> <report prefix>
"""
import csv
import glob
import json
import os
import re
import sys
from collections import defaultdict


def trades(path):
    out = {}
    with open(path, encoding="utf-8") as f:
        for r in csv.DictReader(f):
            out[(r["sym"], r["level"], r["sig_ms"])] = (r["exit_ms"], r["kind"], r["takes"], r["net"])
    return out


def diff(a, b):
    """a = the run with the action, b = the twin: (changed keys, label-only keys, only in a, only in b). CHANGED: the same trade with another exit_ms, takes or net; LABEL-ONLY: the same exit_ms, takes and net
    and another `kind` (the exit is the rule's `tx` at the very ms of the position's own exit `rt`): no outcome differs, so a signal-level `need` rightly does not count it."""
    same = {k for k in a.keys() & b.keys() if a[k] != b[k]}
    changed = {k for k in same if (a[k][0], a[k][2], a[k][3]) != (b[k][0], b[k][2], b[k][3])}
    return changed, same - changed, set(a.keys() - b.keys()), set(b.keys() - a.keys())


def read_ident(path):
    need, pool = defaultdict(set), defaultdict(set)
    with open(path, encoding="utf-8") as f:
        for r in csv.DictReader(f):
            k = (int(r["key"]), r["window"])
            (need if r["kind"] == "need" else pool)[k].add((r["sym"], r["level"], r["sig_ms"]))
    return need, pool


def cell_name(col):
    return "rl_" + col.replace(".", "p")


def prep(run_json, grid_cells, entry_file, out):
    j = json.load(open(run_json))["signal_null"]
    cells = {c["describe"]: c for c in j["cells"]}
    cols = []  # (cell name, column) in file order
    for line in open(grid_cells):
        tok = line.split()
        if not tok:
            continue
        m = re.search(r"\bxr=(\S+)", line)
        cols.append((tok[0], m.group(1)))
    entry = open(entry_file).read().split("\n")[0].split(None, 1)
    base = entry[1].strip()
    xe_cols = [c for _, c in cols]
    own = set(xe_cols)  # the rule columns of the cells: their engine cells are rl_<column>; the donors outside them are rd_<timer>
    rows, extra = [], []
    for name, col in cols:
        c = cells.get(name)
        if c is None:
            sys.exit(f"cell {name} was not judged: {j.get('status')}")
        m = re.match(r"rule (\S+) ← timer (\S+)", c["action"])
        assert m and m.group(1) == col, c["action"]
        donor = m.group(2)
        if donor in own:
            d_cell = cell_name(donor)
        else:
            if donor not in xe_cols:
                xe_cols.append(donor)
            d_cell = "rd_" + donor.replace(".", "p")
        rows.append((name, col, donor, c["action_key"], name, d_cell, c["label"], c["signals_the_action_changes"], c["signals_in_the_pool"]))
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "map.tsv"), "w") as f:
        f.write("cell\tcolumn\tdonor\tkey\teng_cell\tdonor_eng_cell\tlabel\tgrid_need\tgrid_pool\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")
    with open(os.path.join(out, "eng_cells.txt"), "w") as f:
        f.write(f"rl_none {base}\n")
        done = set()
        for k, c in enumerate(xe_cols, 1):
            name = cell_name(c) if c in own else "rd_" + c.replace(".", "p")
            if name in done:
                continue
            done.add(name)
            f.write(f"{name} {base} xx={k}\n")
    with open(os.path.join(out, "xe_cols.txt"), "w") as f:
        f.write(",".join(xe_cols))
    print(f"{len(rows)} rule cells, {len(xe_cols)} xe columns ({len(xe_cols) - len(cols)} donors not among them), engine cells {len(done) + 1}")


def table_dir(root, w):
    c = glob.glob(os.path.join(root, w, "*", "xref-rl_none.csv")) + glob.glob(os.path.join(root, "tables", w, "*", "xref-rl_none.csv"))
    return os.path.dirname(c[0]) if c else None


def fmt(keys, n=3):
    ks = sorted(keys)
    return ", ".join("/".join(k) for k in ks[:n]) + (f" … (+{len(ks) - n})" if len(ks) > n else "")


def rule(map_tsv, ident, root, prefix):
    need, pool = read_ident(ident)
    windows = sorted({w for (_, w) in need} | {w for (_, w) in pool})
    rows = list(csv.DictReader(open(map_tsv), delimiter="\t"))
    out = open(prefix + "-cells.tsv", "w")
    out.write("cell\twindow\tgrid_need\tgrid_need_traded_by_twin\tengine_changed\tengine_only_action\tengine_only_twin\tneed_equals_changed\tneed_not_traded\tgrid_pool\tpool_traded_by_twin\tengine_donor_changed\tpool_equals_changed\n")
    listed = []
    tot = defaultdict(int)
    per_cell = defaultdict(lambda: defaultdict(int))
    for r in rows:
        key = int(r["key"])
        for w in windows:
            d = table_dir(root, w)
            if d is None:
                continue
            tw = trades(os.path.join(d, "xref-rl_none.csv"))
            ru = trades(os.path.join(d, f"xref-{r['eng_cell']}.csv"))
            dn = trades(os.path.join(d, f"xref-{r['donor_eng_cell']}.csv"))
            n, p = need.get((key, w), set()), pool.get((key, w), set())
            ch, lab, oa, ot = diff(ru, tw)
            chd, _, _, _ = diff(dn, tw)
            n_tr = n & tw.keys()
            p_tr = p & tw.keys()
            eq = n_tr == ch
            eqd = p_tr == chd
            out.write(f"{r['cell']}\t{w}\t{len(n)}\t{len(n_tr)}\t{len(ch)}\t{len(oa)}\t{len(ot)}\t{int(eq)}\t{len(n - tw.keys())}\t{len(p)}\t{len(p_tr)}\t{len(chd)}\t{int(eqd)}\n")
            for k, v in (("cell_windows", 1), ("need", len(n)), ("need_traded", len(n_tr)), ("changed", len(ch)), ("label_only", len(lab)), ("only_action", len(oa)), ("only_twin", len(ot)), ("need_not_traded", len(n - tw.keys())),
                         ("pool", len(p)), ("pool_traded", len(p_tr)), ("donor_changed", len(chd)), ("need_eq", int(eq)), ("pool_eq", int(eqd))):
                tot[k] += v
                per_cell[r["cell"]][k] += v
            if not eq:
                listed.append(f"NEED {r['cell']} {w}: grid need ∩ twin trades {len(n_tr)} vs engine changed {len(ch)}; in grid only: {fmt(n_tr - ch)}; in engine only: {fmt(ch - n_tr)}")
            if not eqd:
                listed.append(f"POOL {r['cell']} {w} (donor {r['donor']}): grid pool ∩ twin trades {len(p_tr)} vs engine changed {len(chd)}; in grid only: {fmt(p_tr - chd)}; in engine only: {fmt(chd - p_tr)}")
    out.close()
    with open(prefix + "-listed.txt", "w") as f:
        f.write("\n".join(listed) + "\n")
    with open(prefix + "-summary.tsv", "w") as f:
        keys = ["cell_windows", "need", "need_traded", "changed", "label_only", "only_action", "only_twin", "need_not_traded", "need_eq", "pool", "pool_traded", "donor_changed", "pool_eq"]
        f.write("cell\tlabel\t" + "\t".join(keys) + "\n")
        lab = {r["cell"]: r["label"] for r in rows}
        for c, d in per_cell.items():
            f.write(f"{c}\t{lab[c]}\t" + "\t".join(str(d[k]) for k in keys) + "\n")
        f.write("TOTAL\t\t" + "\t".join(str(tot[k]) for k in keys) + "\n")
    print(f"{len(rows)} rule cells × {len(windows)} windows = {tot['cell_windows']} cell-windows: need equals the engine's changed trades in {tot['need_eq']}, pool equals the donor's in {tot['pool_eq']}; "
          f"{len(listed)} listed; engine changed {tot['changed']} (grid need ∩ twin {tot['need_traded']}), label-only (same exit, takes and net, another kind) {tot['label_only']}, only-action {tot['only_action']}, only-twin {tot['only_twin']}, need not traded by the twin {tot['need_not_traded']}")


def xref_of(parent, entry, w):
    """The engine's per-trade file of entry config `entry` in window `w`: <parent>/eng_mask_<entry>/tables/<w>/<entry>/xref-x_<entry>.csv (one build per entry config, the config's own cell)."""
    c = glob.glob(os.path.join(parent, f"eng_mask_{entry}", "tables", w, entry, f"xref-x_{entry}.csv"))
    return c[0] if c else None


def mask(run_json, ident, parent, prefix):
    j = json.load(open(run_json))["signal_null"]
    need, pool = read_ident(ident)
    windows = sorted({w for (_, w) in need})
    keys = {}
    for c in j["cells"]:
        m = re.match(r"mask en=(\S+)", c["action"])
        if m:
            keys[m.group(1)] = (c["action_key"], c["label"])
    out = open(prefix + "-cells.tsv", "w")
    out.write("entry\twindow\tgrid_need\tgrid_need_traded_by_base\tengine_only_base\tengine_only_filtered\tengine_changed\tneed_equals_only_base\tneed_not_traded\n")
    listed, tot = [], defaultdict(int)
    for en, (key, label) in sorted(keys.items()):
        eng = en[1:] if en.startswith("d") else en  # entry dyh1 -> the engine's config yh1
        for w in windows:
            fb, ff = xref_of(parent, "a", w), xref_of(parent, eng, w)
            if not fb or not ff:
                continue
            b, f_ = trades(fb), trades(ff)
            n = need.get((key, w), set())
            ch, _, ob, of = diff(b, f_)  # ob = only in the unfiltered run: dropped by the filter (and displaced)
            n_tr = n & b.keys()
            eq = n_tr == ob
            out.write(f"{en}\t{w}\t{len(n)}\t{len(n_tr)}\t{len(ob)}\t{len(of)}\t{len(ch)}\t{int(eq)}\t{len(n - b.keys())}\n")
            for k, v in (("cell_windows", 1), ("need", len(n)), ("need_traded", len(n_tr)), ("only_base", len(ob)), ("only_filtered", len(of)), ("changed", len(ch)), ("eq", int(eq)), ("need_not_traded", len(n - b.keys()))):
                tot[k] += v
            if not eq:
                listed.append(f"MASK {en} {w}: grid need ∩ unfiltered trades {len(n_tr)} vs engine trades only in the unfiltered run {len(ob)}; in grid only: {fmt(n_tr - ob)}; in engine only: {fmt(ob - n_tr)} (the filtered run has {len(of)} trades the unfiltered has not)")
    out.close()
    open(prefix + "-listed.txt", "w").write("\n".join(listed) + "\n")
    print(f"{len(keys)} filter entries, {tot['cell_windows']} entry-windows: need ∩ unfiltered trades equals the engine's only-in-unfiltered in {tot['eq']}; need {tot['need']}, need ∩ unfiltered trades {tot['need_traded']}, engine only-in-unfiltered {tot['only_base']}, "
          f"only-in-filtered {tot['only_filtered']}, changed {tot['changed']}, need not traded by the unfiltered run {tot['need_not_traded']}; {len(listed)} listed")


if __name__ == "__main__":
    c = sys.argv[1]
    if c == "prep":
        prep(*sys.argv[2:6])
    elif c == "rule":
        rule(*sys.argv[2:6])
    elif c == "mask":
        mask(*sys.argv[2:6])
    else:
        sys.exit(__doc__)
