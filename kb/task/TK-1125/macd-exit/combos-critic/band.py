# Critic check (analysis only, no tape pass): rebuilds ret / dd_usd from risk-days.tsv, the day-block bootstrap, equal-risk lines.
import sys, random, statistics as st
from collections import defaultdict

root = sys.argv[1]
host = sys.argv[2]
PH = [0, 250, 500, 750]
D0 = 10000.0


def load(grid, cells):
    out = {}
    for p in PH:
        d = defaultdict(list)
        with open(f"{root}/{grid}/{host}-p{p}/out/risk-days.tsv") as f:
            next(f)
            for ln in f:
                c, _, _, e, up, dn, ddi = ln.rstrip("\n").split("\t")
                c = int(c)
                if c in cells:
                    d[c].append((float(e), float(up), float(dn), float(ddi)))
        out[p] = d
    return out


def compose(days):
    ec = peak = D0
    dd = 0.0
    for e, up, dn, ddi in days:
        dd = max(dd, peak - (ec + dn), ddi)
        peak = max(peak, ec + up)
        ec += e
    return ec - D0, dd


def path(days):
    # returns per-day (ec_end, dd_running, peak) and the day index of the max dd
    ec = peak = D0
    dd = 0.0
    arg = -1
    rows = []
    for i, (e, up, dn, ddi) in enumerate(days):
        cand = max(peak - (ec + dn), ddi)
        if cand > dd:
            dd, arg = cand, i
        peak = max(peak, ec + up)
        ec += e
        rows.append((ec - D0, dd, peak - D0))
    return rows, arg


names = {0: "OFF", 13: "C1b", 26: "C2b", 39: "C3b", 52: "C4b", 65: "C1d", 78: "C2d", 91: "C3d", 104: "C4d"}
g1 = load("combos-grid", set(names))
n = min(len(g1[p][0]) for p in PH)
print("host", host, "days", n)

# 1. whole-window numbers and the day of the max drawdown
for c, nm in names.items():
    r = [compose(g1[p][c]) for p in PH]
    args = [path(g1[p][c])[1] for p in PH]
    print(f"{nm}: ret$ med {st.median(x[0] for x in r):8.0f} dd$ med {st.median(x[1] for x in r):7.0f} "
          f"calmar med {st.median(x[0]/x[1] for x in r):5.2f}  max-dd day idx per phase {args}")

# 2. OFF's day rows around its drawdown (phase 0) and the worst days by dn / dd_in
for p in PH:
    d = g1[p][0]
    worst = sorted(range(n), key=lambda i: min(d[i][2], -d[i][3]))[:5]
    print(f"OFF p{p} worst days (idx: e, dn, dd_in):", [(i, round(d[i][0]), round(d[i][2]), round(d[i][3])) for i in worst])
    c2 = g1[p][26]
    print(f"   C2b same days:", [(i, round(c2[i][0]), round(c2[i][2]), round(c2[i][3])) for i in worst])

# 3. OFF without its k worst days (drop, not resample): how much of the gap is one episode
for k in (0, 1, 2, 3, 5):
    line = []
    for c in (0, 26, 52, 78):
        v = []
        for p in PH:
            d0 = g1[p][0]
            worst = set(sorted(range(n), key=lambda i: min(d0[i][2], -d0[i][3]))[:k])
            dd = [x for i, x in enumerate(g1[p][c][:n]) if i not in worst]
            r, m = compose(dd)
            v.append((r, m))
        line.append(f"{names[c]} ret {st.median(x[0] for x in v):6.0f} dd {st.median(x[1] for x in v):5.0f} cal {st.median(x[0]/x[1] for x in v):5.2f}")
    print(f"drop OFF's {k} worst days ->", " | ".join(line))

# 4. the bootstrap: band of the calmar difference, of the log ratio, of the dd ratio, of return at OFF's dd
random.seed(1125021)
B, L = 2000, 5
idxs = []
for _ in range(B):
    ix = []
    while len(ix) < n:
        s = random.randrange(n)
        ix.extend((s + j) % n for j in range(L))
    idxs.append(ix[:n])


def q(v, a):
    v = sorted(v)
    return v[min(len(v) - 1, int(len(v) * a))]


off_worst = {p: sorted(range(n), key=lambda i: min(g1[p][0][i][2], -g1[p][0][i][3]))[0] for p in PH}
print("OFF worst day per phase", off_worst)
import math
for c in (13, 26, 39, 52, 65, 78, 91, 104):
    diff, lr, ddr, eq, has = [], [], [], [], []
    for ix in idxs:
        dv, lv, rv, ev = [], [], [], []
        for p in PH:
            ro, do = compose([g1[p][0][i] for i in ix])
            rc, dc = compose([g1[p][c][i] for i in ix])
            dv.append(rc / dc - ro / do)
            lv.append(math.log((rc / dc) / (ro / do)) if rc > 0 and ro > 0 else float("nan"))
            rv.append(do / dc)
            ev.append(rc * do / dc - ro)
        diff.append(st.median(dv)); lr.append(st.median(lv)); ddr.append(st.median(rv)); eq.append(st.median(ev))
        has.append(off_worst[0] in ix)
    lr2 = [x for x in lr if x == x]
    pin = sum(has) / len(has)
    d_in = [d for d, h in zip(diff, has) if h]
    d_out = [d for d, h in zip(diff, has) if not h]
    print(f"{names[c]}: calmar diff band {q(diff,.05):6.2f}..{q(diff,.95):6.2f} P(diff>0) {sum(d>0 for d in diff)/B:4.2f} | "
          f"ratio band {math.exp(q(lr2,.05)):4.2f}x..{math.exp(q(lr2,.95)):4.2f}x | dd(OFF)/dd(cell) band {q(ddr,.05):4.2f}..{q(ddr,.95):4.2f} P(>1) {sum(x>1 for x in ddr)/B:4.2f} | "
          f"ret@OFFdd - OFF $ band {q(eq,.05):7.0f}..{q(eq,.95):7.0f} | worst day drawn {pin:4.2f}: P(diff>0|in) {sum(d>0 for d in d_in)/max(1,len(d_in)):4.2f} P(diff>0|out) {sum(d>0 for d in d_out)/max(1,len(d_out)):4.2f}")
