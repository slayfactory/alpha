#!/usr/bin/env python3
"""TK-912 (H19 leverage coin): per-trade rows of the K0N / K5N bases and their engine cells with the В-259 lever flags — one year per call.

  python3 dump.py 2026 <gate root> <tables dir> <oi.csv> <prem.csv> <out.csv>     (TK-903 loaders: tools/p42/tk903/matrix.py)
  python3 dump.py 2025 <run root> <oi.csv> <prem.csv> <out.csv>                   (TK-904 loaders: tools/p42/tk904/matrix25.py)

Cells per base (a missing cell is skipped): none (cn / c5n), w (w2 30), l (l2s 2 %), wl (w2 30 + l2s 2 %), p (p = 1), t5 / t75 / t10 / t15 (take ladder top t_high 5 / 7,5 / 10 / 15 NATR).
Flags (TK-903 `flag`, TK-904 `p5`): s1, rep (R30), oiup, oidn, score size, P5 size (before the frozen budget factor); a non-base row takes the flags of the base row with the same key
(signal of the same coin at the same ms), else no flag fires (counted in the log). Money = engine net × 5 (500 $ margin, lev 5), simple P&L.
"""
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ARGV = sys.argv[:]
YEAR = ARGV[1]
sys.argv = [ARGV[0]]
if YEAR == "2026":
    sys.path.insert(0, os.path.join(HERE, "..", "tk903"))
    import matrix as M  # noqa: E402
    T0 = {w: t0 for w, t0, *_ in M.T.WIN}
    T0["fwd"] = M.T.FWD_T0
else:
    sys.path.insert(0, os.path.join(HERE, "..", "tk904"))
    import matrix25 as X  # noqa: E402
    M = X.M
    T0 = {w: t0 for w, t0, *_ in X.WIN}
sys.argv = ARGV
BASES = [("K0N", "cn"), ("K5N", "c5n")]
SUF = ["", "w", "l", "wl", "p", "t5", "t75", "t10", "t15"]
NOFLAG = dict(s1=False, rep=False, oiup=False, oidn=False, size=1.0)


def p5size(v):
    """PS-1179 / PS-1180: ×1,5 when p60 < −25,78, ×0,5 when −5,86 ≤ p60 < −0,22, else ×1 (undefined → ×1)."""
    return 1.5 if v < -25.78 else 0.5 if -5.86 <= v < -0.22 else 1.0


def main():
    if YEAR == "2026":
        root, tdir, oip, premp, out = ARGV[2:7]
        ft, ctx, act = M.tables(tdir)
    else:
        root, oip, premp, out = ARGV[2:6]
        ft, ctx, act = X.tables(root)
    oi = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open(oip))}
    prem = {(r["sym"], int(r["sig_ms"])): (float(r["p60"]) if r["p60"] not in ("", "nan") else float("nan")) for r in csv.DictReader(open(premp))}
    miss = {k: set() for k in ("ctx", "ftab", "oi", "act_h", "w30 entries ≠ base")}
    cols = ["year", "base", "cell", "w", "sym", "sig", "sig_abs", "ent", "ext", "day", "kind", "pnl", "h2", "s1", "rep", "oiup", "oidn", "size", "p60", "p5"]
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=cols)
        wr.writeheader()
        for b, cell in BASES:
            base = M.load(root, cell)
            M.flag(base, ft, ctx, act, oi, miss)
            fb = {r["key"]: r for r in base}
            for suf in SUF:
                rows = base if suf == "" else M.load(root, cell + suf)
                if rows is None:
                    print(f"{b} {cell + suf}: not present", file=sys.stderr)
                    continue
                nof = 0
                for r in rows:
                    src = fb.get(r["key"])
                    if src is None:
                        nof += 1
                    fl = {k: src[k] for k in NOFLAG} if src else NOFLAG
                    sabs = r["sig"] + M.T.ms(T0[r["w"]])
                    v = prem.get((r["sym"], sabs), float("nan"))
                    wr.writerow(dict(year=YEAR, base=b, cell=suf or "none", w=r["w"], sym=r["sym"], sig=r["sig"], sig_abs=sabs, ent=r["ent"], ext=r["ext"], day=r["day"],
                                     kind=r["kind"], pnl=f"{r['pnl']:.10g}", h2=r["h2"], s1=int(fl["s1"]), rep=int(fl["rep"]), oiup=int(fl["oiup"]), oidn=int(fl["oidn"]),
                                     size=fl["size"], p60="" if v != v else v, p5=p5size(v)))
                print(f"{b} {cell + suf}: {len(rows)} rows, {nof} without a base row (no flag)", file=sys.stderr)
    print("flags undefined: " + ", ".join(f"{k} {len(v)}" for k, v in miss.items()), file=sys.stderr)


if __name__ == "__main__":
    main()
