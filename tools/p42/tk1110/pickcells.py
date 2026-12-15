#!/usr/bin/env python3
"""TK-1110 stage 2, step 1: the distinct picks of the selection stage -> engine cell lines (`breakout tick --variants`) + the pick list per panel / procedure / fold.

usage: pickcells.py <xselect out dir> <spec dir> <cells out> <picks out (json)>
  xselect out dir : the `alpha breakout xselect --out` dir (one `<PANEL>.txt` per panel; its `pick of fold` lines, in the order of the six procedures of summary.csv)
  spec dir        : kb/task/TK-1110/specs (entry_lines.txt, r0_ref_cells.txt)
A pick = the line of its table (K0N: `x_e25_cn`, K5N: `k5n_e25`, ENTRY: the R7 line of its run) with the listed keys written over it (the other keys stay at the engine's own base values = the table's
base config, protocol §6). A RULE pick (key `xr=`) has no engine cell here (it needs the external-exit file P42_XE): it is listed with `rule` = true and no cell.
A pick whose grid record has `unres` > 0 (lots unresolved at the 72 h horizon) also goes to `<cells out minus .txt>_unres.txt` (with the two bases) for the long-horizon check of §10.
Cell names are `<run>_<id>` (the run dir name and the first variant id of the box), the bases `base_k0n` / `base_k5n`."""
import glob
import json
import os
import re
import sys

PROCS = ["total-expanding", "monthsup-expanding", "total-rolling6", "monthsup-rolling6", "total-reversed", "monthsup-reversed"]
PICK = re.compile(r"^pick of fold (\d+) \(test (\d{4}-\d{2})\): (\S+)#(\d+) \(x(\d+)\) (.*?) \| (.*)$")


def lines(spec):
    out = {}
    for ln in open(os.path.join(spec, "entry_lines.txt"), encoding="utf-8"):
        ln = ln.rstrip("\n")
        if ln and not ln.startswith("#"):
            k, rest = ln.split(" ", 1)
            out[k] = rest
    base = {}
    for ln in open(os.path.join(spec, "r0_ref_cells.txt"), encoding="utf-8"):
        ln = ln.rstrip("\n")
        if ln and not ln.startswith("#"):
            k, rest = ln.split(" ", 1)
            base[k] = rest
    return out, base


def overlay(line, kv):
    toks = line.split()
    keys = [t.split("=", 1)[0] for t in toks]
    for k, v in kv:
        if k in keys:
            toks[keys.index(k)] = f"{k}={v}"
        else:
            toks.append(f"{k}={v}")
            keys.append(k)
    return " ".join(toks)


def main():
    xs, spec, cells_out, picks_out = sys.argv[1:5]
    ent, ref = lines(spec)
    k0n, k5n = ref["x_e25_cn"], ref["k5n_e25"]
    cells = {"base_k0n": k0n, "base_k5n": k5n}
    picks = []
    for f in sorted(glob.glob(os.path.join(xs, "*.txt"))):
        panel = os.path.basename(f)[:-4]
        if panel in ("leads", "join"):
            continue
        block = []
        for ln in open(f, encoding="utf-8"):
            if ln.startswith("walk-forward selection"):
                block.append([])
            m = PICK.match(ln.rstrip("\n"))
            if m and block:
                block[-1].append(m)
        if len(block) != len(PROCS):
            print(f"FAIL {panel}: {len(block)} procedure blocks, expected {len(PROCS)}", file=sys.stderr)
            sys.exit(1)
        for proc, ms in zip(PROCS, block):
            for m in ms:
                fold, mon, run, vid, ncell, keys, tail = m.groups()
                un = re.search(r"unres (\d+)", tail)
                unres = int(un.group(1)) if un else 0
                kv = [tuple(t.split("=", 1)) for t in keys.split()]
                rule = any(k == "xr" for k, _ in kv)
                name = f"{run}_{vid}"
                if not rule:
                    if run.startswith("r7_"):
                        base = ent[run[3:]]
                    elif panel.endswith("K5N"):
                        base = k5n
                    else:
                        base = k0n
                    cells.setdefault(name, overlay(base, kv))
                picks.append(dict(panel=panel, proc=proc, fold=int(fold), month=mon, run=run, id=int(vid), cells=int(ncell), unres=unres, rule=rule, cell=None if rule else name,
                                  base="base_k5n" if panel.endswith("K5N") else "base_k0n"))
    with open(cells_out, "w", encoding="utf-8", newline="\n") as o:
        for k, v in cells.items():
            o.write(f"{k} {v}\n")
    json.dump(picks, open(picks_out, "w", encoding="utf-8"), indent=0)
    long_names = ["base_k0n", "base_k5n"] + sorted({p["cell"] for p in picks if p["cell"] and p["unres"] > 0})
    with open(os.path.splitext(cells_out)[0] + "_unres.txt", "w", encoding="utf-8", newline="\n") as o:
        for k in long_names:
            o.write(f"{k} {cells[k]}\n")
    nr = sum(1 for p in picks if p["rule"])
    print(f"picks {len(picks)} (rule picks without an engine cell: {nr}), engine cells {len(cells)} incl. 2 bases")


main()
