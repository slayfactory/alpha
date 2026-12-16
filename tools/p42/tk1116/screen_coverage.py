#!/usr/bin/env python3
"""TK-1116: the coverage table of the full screen pass: of the 105 build keys, how many have a screen line (the level set and the cell the key names) on all 16 windows.

  screen_coverage.py --keys build-keys-398.tsv --run main=<dirA>,<dirB> --run evar=<dirA>,<dirB> --run long=<dirA>,<dirB> --out <coverage.tsv> [--windows y08,…]

Each <dir> is the output dir of one `screen_pass.py` invocation (`plan.json`, `screen-cells.tsv`, `screen-walls.tsv`, `<window>/<block>/grid.log`); the two halves of one invocation are listed together.
A key is answered by `(invocation, level set id, cell values)`: a B1-LS / B1-SIG / B2 key by its `V_…` line at the base cell, a B1-CA key by the base line of its grid (`B_<grid>_<side>`) at the base cell with the key's value
(`screen_lib.key_cell`); invocation `long` for the long side (TK-493 L), `evar` for an `e` value off the main e axis, else `main`. A key is FULL when every window has BOTH segments of that cell.
Also checked, per invocation: every task rc 0; per task log `готово: наборов N, клеток M` equals the plan (N sets, M cells); every expected cell present on every window and segment; the engine's own outcome-memory
cross-check `расхождений` summed over the logs (must be 0); the base cell of a base line is equal in `main` and `evar` (the same cell through two e axes).
Reads presence and the plain equality of two cell records only: NO trading number is read, ranked or printed (no Σ net, no picks).
Exit 1 when any key is not FULL or any check fails.
"""
import argparse
import csv
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import screen_lib as sl  # noqa: E402
import screen_values_398 as sv  # noqa: E402

READY = re.compile(r"готово: наборов (\d+), клеток (\d+)")
MISMATCH = re.compile(r"расхождений (\d+)")
CLASSES = ("B1-LS", "B1-SIG", "B2", "B1-CA")


def key_rows(path):
    """The distinct build keys (one row each) of build-keys-398.tsv."""
    seen, out = set(), []
    for r in csv.DictReader(open(path, encoding="utf-8"), delimiter="\t"):
        if r["cls"] in CLASSES and r["build"] not in seen:
            seen.add(r["build"])
            out.append(r)
    return out


def answer_of(r):
    """(invocation, set id, cell values (5), window variant) a build key row is answered by."""
    inv = sl.inv_of_key(r["side"], r["keys"], r["cls"])
    axes = sl.INVOCATIONS[inv]["axes"]
    if r["cls"] == "B1-CA":
        sid = sv.base_id(f"{r['grid']}:{r['side']}")
        ix = sl.key_cell(r["keys"], axes)
    else:
        sid = sv.variant_line(r)[0]
        ix = axes.base_cell()
    return inv, sid, axes.values(ix), ix[5]


def load_run(dirs):
    """Merge the halves of one invocation: have[(window, set)][(5 values, win)] = {segment: record text}; plus plan facts and problems."""
    have, problems, facts = {}, [], dict(tasks=0, cells_expected=0, cells_have=0, mismatches=0, windows=set(), sets=0)
    for d in dirs:
        plan = json.load(open(f"{d}/plan.json"))
        axes = sl.Axes(e=plan["axes"]["e"], natr_min=plan["axes"]["natr_min"], t1h=plan["axes"]["t1h"], t24=plan["axes"]["t24"])
        facts["sets"] = len(plan["sets"])
        for ln in list(csv.DictReader(open(f"{d}/screen-walls.tsv"), delimiter="\t")):
            facts["tasks"] += 1
            if ln["rc"] != "0":
                problems.append(f"{d}: task {ln['window']} {ln['block']} rc {ln['rc']}")
        for ln in csv.DictReader(open(f"{d}/screen-cells.tsv"), delimiter="\t"):
            k = (ln["window"], ln["set"])
            cell = (tuple(round(float(ln[c]), 9) for c in ("e_v", "e2_v", "natr_v", "t1h_v", "t24_v")), int(ln["win"]))
            have.setdefault(k, {}).setdefault(cell, {})[int(ln["seg"])] = "|".join(ln[c] for c in ("n", "nt", "sum", "peak", "trough", "dd", "sq"))
        # per task log: ready line and the cross-check counter
        for w in plan["windows"]:
            facts["windows"].add(w)
            for blk, ids in plan["blocks"].items():
                lg = f"{d}/{w}/{blk}/grid.log"
                if not os.path.exists(lg):
                    problems.append(f"{lg}: missing")
                    continue
                txt = open(lg, errors="replace").read()
                m = READY.search(txt)
                want_cells = sum(len(plan["expected_cells"][sid]) for sid in ids) if plan.get("expected_cells") else None
                if not m:
                    problems.append(f"{lg}: no «готово» line")
                elif int(m.group(1)) != len(ids) or (want_cells is not None and int(m.group(2)) != want_cells):
                    problems.append(f"{lg}: готово sets {m.group(1)} cells {m.group(2)}, plan {len(ids)} sets {want_cells} cells")
                facts["mismatches"] += sum(int(x) for x in MISMATCH.findall(txt))
        # every expected cell on every window and both segments
        for sid, cells in (plan.get("expected_cells") or {}).items():
            for w in plan["windows"]:
                for c in cells:
                    key = (tuple(round(float(x), 9) for x in axes.values(c)), c[5])
                    facts["cells_expected"] += 1
                    if set(have.get((w, sid), {}).get(key, {})) == {0, 1}:
                        facts["cells_have"] += 1
                    elif len(problems) < 40:
                        problems.append(f"{d}: missing cell window {w} set {sid} cell {key}")
    return have, problems, facts


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--keys", required=True)
    ap.add_argument("--run", action="append", default=[], help="name=dir1,dir2")
    ap.add_argument("--out", required=True)
    ap.add_argument("--windows")
    a = ap.parse_args(argv)
    wins = a.windows.split(",") if a.windows else sl.WINDOWS
    runs, problems, facts = {}, [], {}
    for spec in a.run:
        name, ds = spec.split("=")
        runs[name], pr, facts[name] = load_run(ds.split(","))
        problems += pr
    rows = key_rows(a.keys)
    out, counts = [], {}
    for r in rows:
        inv, sid, vals, wv = answer_of(r)
        got = runs.get(inv, {})
        ok = [w for w in wins if set(got.get((w, sid), {}).get((tuple(round(x, 9) for x in vals), wv), {})) == {0, 1}]
        miss = [w for w in wins if w not in ok]
        status = "FULL" if not miss else ("NONE" if not ok else "PARTIAL")
        out.append(dict(build=r["build"], cls=r["cls"], grid=r["grid"], side=r["side"], keys=r["keys"], invocation=inv, set=sid, cell=" ".join(f"{x:g}" for x in vals) + f" win{wv}",
                        windows=len(ok), missing=",".join(miss), status=status))
        c = counts.setdefault(r["cls"], dict(keys=0, full=0))
        c["keys"] += 1
        c["full"] += status == "FULL"
    # the same cell through two e axes (main / evar): the record must be identical (a tool equality; the values are not printed)
    cons = dict(compared=0, differ=0)
    if "main" in runs and "evar" in runs:
        for (w, sid), cells in runs["evar"].items():
            other = runs["main"].get((w, sid))
            if other is None:
                continue
            for cell, segs in cells.items():
                if cell in other:
                    cons["compared"] += 1
                    cons["differ"] += segs != other[cell]
    with open(a.out, "w", encoding="utf-8", newline="\n") as f:
        f.write("build\tcls\tgrid\tside\tkeys\tinvocation\tset\tcell\twindows\tmissing\tstatus\n")
        for o in out:
            f.write("\t".join(str(o[k]) for k in ("build", "cls", "grid", "side", "keys", "invocation", "set", "cell", "windows", "missing", "status")) + "\n")
    full = sum(1 for o in out if o["status"] == "FULL")
    print(f"COVERAGE: {full} of {len(out)} build keys have a screen line on all {len(wins)} windows (both segments)")
    for cl in CLASSES:
        c = counts.get(cl, dict(keys=0, full=0))
        print(f"  {cl}: {c['full']} of {c['keys']}")
    for name, fa in facts.items():
        print(f"  run {name}: tasks {fa['tasks']}, windows {len(fa['windows'])}, sets {fa['sets']}, expected cell-windows {fa['cells_expected']}, present {fa['cells_have']}, engine outcome-memory mismatches {fa['mismatches']}")
    print(f"  same cell through two e axes (main vs evar): {cons['compared']} records compared, {cons['differ']} differ")
    nfull = [o for o in out if o["status"] != "FULL"]
    for o in nfull[:30]:
        print(f"  NOT FULL {o['status']}: {o['cls']} {o['grid']}:{o['side']} {o['keys']} ({o['invocation']} {o['set']}) windows {o['windows']}/{len(wins)} missing {o['missing']}")
    for p in problems[:40]:
        print("  PROBLEM:", p)
    bad = bool(nfull or problems or any(fa["mismatches"] for fa in facts.values()) or any(fa["cells_have"] != fa["cells_expected"] for fa in facts.values()) or cons["differ"])
    print("RESULT:", "FAIL" if bad else "OK")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
