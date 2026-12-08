#!/usr/bin/env python3
"""TK-965 RL v1 rerun: the post-hoc void list of the RL seeds (critic, 08.12; no run is stopped by it).

A seed is VOID in an arm when, in that arm's calib.csv, |bias| > sd_return or |f_level| > sd_return for at least 3 consecutive rounds. A seed
void in either arm (rl_<seed> or pl_<seed>) is dropped from both. Seeds listed in the preset are void without a check (seed 965: rl_965 is void
already). The RND marginals of the rerun come only from the remaining (good) RL seeds.

Usage: tk965_rl_void.py <out_dir> [preset,void,seeds] [seeds=965,966,967,968,969] > <out_dir>/void.txt
Output lines: per arm `seed N arm: rounds R, longest breach run K (first round F) -> VOID|ok`, then `void=…` and `good=…` (comma lists).
"""
import csv
import os
import sys


def arm_state(path: str):
    """(rounds, longest run of breaching rounds, first round of a 3-run) or None when the arm has no calib.csv."""
    f = os.path.join(path, "calib.csv")
    if not os.path.exists(f):
        return None
    run = best = rounds = 0
    first = None
    with open(f, encoding="utf-8", newline="") as fh:
        for r in csv.DictReader(fh):
            rounds += 1
            sd = float(r["sd_return"])
            if abs(float(r["bias"])) > sd or abs(float(r["f_level"])) > sd:
                run += 1
                if run >= 3 and first is None:
                    first = int(r["round"])
            else:
                run = 0
            best = max(best, run)
    return rounds, best, first


def main(argv) -> int:
    out = argv[1]
    preset = {int(x) for x in (argv[2] if len(argv) > 2 else "").split(",") if x}
    seeds = [int(x) for x in (argv[3] if len(argv) > 3 else "965,966,967,968,969").split(",") if x]
    void = set(preset)
    for s in seeds:
        for pre in ("rl", "pl"):
            st = arm_state(os.path.join(out, f"{pre}_{s}"))
            if st is None:
                print(f"seed {s} {pre}: no calib.csv")
                continue
            rounds, best, first = st
            bad = best >= 3
            if bad:
                void.add(s)
            print(f"seed {s} {pre}: rounds {rounds}, longest breach run {best}" + (f" (first 3-run ends at round {first})" if bad else "")
                  + (" -> VOID" if bad else " -> ok"))
    for s in sorted(preset):
        print(f"seed {s}: void by preset")
    print("void=" + ",".join(str(s) for s in sorted(void)))
    print("good=" + ",".join(str(s) for s in seeds if s not in void))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
