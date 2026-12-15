#!/usr/bin/env python3
"""TK-1112 part D: the comparisons of null_check.sh.
  null_compare.py digests <stored run> <run>...   top.csv md5 and the sha256 of the sorted dump records of each run (the dump files are the threads' outputs, in any order)
  null_compare.py builtin <run.json> <sweepnull.json>   the null block built into a sweep against the same null made from its stored dump by `xsweepnull`
  null_compare.py stored  <sweepnull.json> <xnull.csv> <panel>   the registered readings against the rows of the stored TK-1111 xnull run (p, folds above 0, the null's 5th / 95th, per month)
"""
import csv, glob, hashlib, json, os, sys

def digests(run):
    top = hashlib.md5(open(os.path.join(run, "top.csv"), "rb").read()).hexdigest()
    recs = []
    for f in sorted(glob.glob(os.path.join(run, "dump", "dump-*.bin"))):
        b = open(f, "rb").read()
        assert len(b) % 112 == 0, f
        recs += [b[i:i + 112] for i in range(0, len(b), 112)]
    recs.sort()
    h = hashlib.sha256()
    for r in recs:
        h.update(r)
    return top, h.hexdigest(), len(recs), len({r[16:] for r in recs})

def main():
    mode = sys.argv[1]
    if mode == "digests":
        ref = digests(sys.argv[2]); ok = True
        print("stored", sys.argv[2], ref[0], ref[1][:16], "boxes", ref[2], "distinct payloads", ref[3])
        for r in sys.argv[3:]:
            d = digests(r); eq = d[:3] == ref[:3]; ok &= eq
            j = json.load(open(os.path.join(r, "run.json")))
            print("%-14s top.csv %s dump %s boxes %d distinct payloads %d  run.json distinct_result_vectors %s  -> %s" % (
                os.path.basename(r.rstrip("/")), d[0], d[1][:16], d[2], d[3], j.get("distinct_result_vectors"),
                "EQUAL to the stored run" if eq else "DIFFERENT"))
            ok &= j.get("distinct_result_vectors") == d[3]
        sys.exit(0 if ok else 1)
    if mode == "builtin":
        a = json.load(open(sys.argv[2]))["null"]; b = json.load(open(sys.argv[3]))
        keys = ["draws", "seed", "panel_rows", "panel_cells", "walk_forward"]
        bk = ["real_best_key_fx", "draws_with_best_key_at_or_above", "null_best_key_lo5_fx", "null_best_key_hi95_fx", "real_best_row_first_variant", "rank"]
        bad = [k for k in keys if a[k] != b[k]] + ["best_row." + k for k in bk if a["best_row"][k] != b["best_row"][k]]
        print("built-in null vs xsweepnull of its dump (base cell evaluated in the sweep vs the stored box r0a:0):", "EQUAL" if not bad else "DIFFERENT " + str(bad))
        sys.exit(0 if not bad else 1)
    if mode == "stored":
        b = json.load(open(sys.argv[2])); rows = {r["procedure"]: r for r in csv.DictReader(open(sys.argv[3])) if r["panel"] == sys.argv[4]}
        bad = 0
        for w in b["walk_forward"]:
            r = rows[w["procedure"]]; f = w["folds"]
            got = ("%.4f" % w["p_sum"], str(w["draws_with_folds_above_0_at_or_above"]), "%.2f" % (w["null_sum_lo5_fx"] / 1e4 / f), "%.2f" % (w["null_sum_hi95_fx"] / 1e4 / f), "%.2f" % (w["real_sum_of_differences_fx"] / 1e4 / f))
            want = (r["p_flip_reselect"], r["folds_above_0_ge_draws"], r["null_sum_lo5_pp_month"], r["null_sum_hi95_pp_month"], r["delta_pp_month"])
            print("%-20s p_reselect %s/%s  folds_above_0_ge %s/%s  lo5 %s/%s  hi95 %s/%s  delta_pp_month %s/%s  -> %s" % (
                w["procedure"], got[0], want[0], got[1], want[1], got[2], want[2], got[3], want[3], got[4], want[4], "EQUAL" if got == want else "DIFFERENT"))
            bad += got != want
        sys.exit(1 if bad else 0)

main()
