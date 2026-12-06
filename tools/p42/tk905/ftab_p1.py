#!/usr/bin/env python3
"""TK-905 step 3: the engine proof of the skip P1 (PS-1179) — `--ftab` CSV per window = the K5N column `h3n` of the TK-903 run (`ftab-live.csv`, @hot) + `h3np` = h3n ∨ (p15 < −26,79).

  python3 ftab_p1.py <out dir> <feat-cand.csv> <w>=<t0>=<ftab-live.csv> …     → <out dir>/ftab-<w>.csv + cells-p1.txt (c5n, c5nq)
NaN h3n stays NaN (passes) unless P1 flags; an undefined p15 never flags. Keys = the engine's (sym, sig_ms from the grid start).
"""
import csv
import datetime as dt
import sys

THR = -26.79
C5N = "c5n tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1"


def main(out, fc, specs):
    p15 = {(r["sym"], int(r["sig_ms"])): (float(r["p15"]) if r["p15"] else float("nan")) for r in csv.DictReader(open(fc))}
    for spec in specs:
        w, t0, src = spec.split("=", 2)
        base = int(dt.datetime.fromisoformat(t0).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
        n = flag = miss = 0
        with open(f"{out}/ftab-{w}.csv", "w", newline="") as f:
            wr = csv.writer(f)
            wr.writerow(["sym", "sig_ms", "h3n", "h3np"])
            for r in csv.DictReader(open(src)):
                k = (r["sym"], base + int(r["sig_ms"]))
                if k not in p15:
                    miss += 1
                v = p15.get(k, float("nan"))
                h = r["h3n"]
                hp = "1" if v == v and v < THR else h
                flag += hp == "1" and h != "1"
                n += 1
                wr.writerow([r["sym"], r["sig_ms"], h, hp])
        print(f"{w}: {n} candidates, P1 flips {flag} to skip, no p15 key {miss}")
    open(f"{out}/cells-p1.txt", "w").write(C5N + "\n" + C5N.replace("c5n ", "c5nq ", 1).replace("fa=h3n", "fa=h3np") + "\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3:])
