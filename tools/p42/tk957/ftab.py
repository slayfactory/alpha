#!/usr/bin/env python3
"""TK-957 (PS-1233): candidate tables for the engine re-run of the age skips + the pivot age of every candidate.
  python3 ftab.py          (srv; reads /data/tk957/sigsx/<w>/{ftab-live.csv,c0/short-sigsx.csv}; writes /data/tk957/ftab/<w>.csv, /data/tk957/cells-skip.txt,
                            /data/tk957/ftab/piv.csv = sym, abs sig ms, entry age A1, first-pivot age A1, last-pivot ms)
Columns (1 = drop): e<A> entry age A1 < A; p<A> earliest member pivot age A1 < A; b<A> / n<A> entry age < A and a small loss (non-stop ≤ 0 $) of the coin in the base's
own trades (K0 / K5N) with exit in the 7 d before the signal; K5N cells use max(h3n, flag) (k*, q*, m*). h3n copied from the live table (NaN stays NaN).
"""
import bisect, collections, csv, datetime as dt, math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cmp as C

R = "/data/tk957"
LST = "/data/tk947/list"
AS = [5, 10, 20, 30, 40, 50, 60, 90, 180, 365]
DAYMS = 86_400_000
C.NEW = "/data/tk947/run"
os.makedirs(f"{R}/ftab", exist_ok=True)

days = collections.defaultdict(set)
for fn in ("agg-old.tsv", "agg.tsv"):
    for ln in open(f"{LST}/{fn}", encoding="utf-8"):
        s, d, _ = ln.rstrip("\n").split("\t")
        days[s].add(d)
RUNS = {}
for s, ds in days.items():
    ds = sorted(dt.date.fromisoformat(d) for d in ds)
    runs, a, b = [], ds[0], ds[0]
    for d in ds[1:]:
        if (d - b).days > 31:
            runs.append((a, b))
            a = d
        b = d
    runs.append((a, b))
    RUNS[s] = runs


def age(sym, d):
    st = [a for a, b in RUNS.get(sym, []) if a <= d]
    return (d - st[-1]).days if st else 10**6


def dday(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date()


SL = {}
for name, cell in C.CELLS:
    rows, _ = C.load(cell, True)
    h = collections.defaultdict(list)
    for r in rows:
        if r["cl"] == "small":
            h[r["sym"]].append(r["ext"])
    for v in h.values():
        v.sort()
    SL[name] = h


def sl7(name, sym, t):
    v = SL[name][sym]
    i = bisect.bisect_left(v, t)
    return i > 0 and t - v[i - 1] <= 7 * DAYMS


WINS = [w for w, *_ in C.W25 + C.W26 if w != "fwd"]
T0 = {w: t0 for w, t0, *_ in C.W25 + C.W26}
piv = open(f"{R}/ftab/piv.csv", "w", newline="")
pw = csv.writer(piv)
pw.writerow(["w", "sym", "sig_ms", "abs_ms", "age_entry", "age_pivot", "first_piv_ms", "last_piv_ms", "n_members"])
for w in WINS:
    b0 = C.ms(T0[w])
    h3n = {(r["sym"], r["sig_ms"]): r["h3n"] for r in csv.DictReader(open(f"{R}/sigsx/{w}/ftab-live.csv"))}
    mem = {}
    for r in csv.DictReader(open(f"{R}/sigsx/{w}/c0/short-sigsx.csv")):
        bars = [int(x.split(":")[0]) for x in r["members"].split("|") if x]
        mem[(r["sym"], r["sig_ms"])] = bars
    cols = ["sym", "sig_ms", "h3n"] + [f"{p}{A}" for p in "epbnkqm" for A in AS]
    out = csv.writer(open(f"{R}/ftab/{w}.csv", "w", newline=""))
    out.writerow(cols)
    miss = 0
    for (sym, sg), hv in h3n.items():
        t = b0 + int(sg)
        d = dday(t)
        ae = age(sym, d)
        bars = mem.get((sym, sg))
        if not bars:
            miss += 1
            ap, fp, lp = ae, t, t
        else:
            fp, lp = b0 + min(bars) * 1_800_000, b0 + max(bars) * 1_800_000
            ap = age(sym, dday(fp))
        pw.writerow([w, sym, sg, t, ae, ap, fp, lp, len(bars or [])])
        hn = float(hv) if hv not in ("", "nan", "NaN") else math.nan
        k0b, k5b = sl7("K0", sym, t), sl7("K5N", sym, t)
        row = [sym, sg, hv]
        e = [int(ae < A) for A in AS]
        p = [int(ap < A) for A in AS]
        b = [int(ae < A and k0b) for A in AS]
        n = [int(ae < A and k5b) for A in AS]

        def comb(f):
            return [1 if x else (hv if not math.isnan(hn) else "") for x in f]
        row += e + p + b + n + comb(e) + comb(p) + comb(n)
        out.writerow(row)
    print(w, len(h3n), "no members", miss)
piv.close()
base = {ln.split()[0]: ln.rstrip("\n") for ln in open("/data/tk947/code/cells-b.txt") if ln.split() and ln.split()[0] in ("c0", "c5n")}
c0 = base["c0"]
with open(f"{R}/cells-skip.txt", "w") as f:
    f.write(c0 + "\n")
    f.write(base["c5n"].replace("c5n ", "c5g ", 1) + "\n")
    for A in AS:
        for p, q in (("e", "k"), ("p", "q"), ("b", "m")):
            f.write(c0.replace("c0 ", f"c0{p}{A} ", 1) + f" fa={p}{A} fo=hi fv=0.5 fu=1\n")
            f.write(c0.replace("c0 ", f"c5{p}{A} ", 1) + f" fa={q}{A} fo=hi fv=0.5 fu=1\n")
print(open(f"{R}/cells-skip.txt").read().count("\n"), "cells")
