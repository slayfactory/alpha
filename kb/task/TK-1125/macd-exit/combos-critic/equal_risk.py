# Critic check 2 (analysis only): equal-risk lines by month from risk-days.tsv and margin.tsv (isolated liquidation labels).
import sys, statistics as st
from collections import defaultdict

root, host = sys.argv[1], sys.argv[2]
PH = [0, 250, 500, 750]
D0 = 10000.0
MON = [("Oct", 0, 31), ("Nov", 31, 61), ("Dec", 61, 79)]
G1 = {0: "OFF", 13: "C1b", 26: "C2b", 39: "C3b", 52: "C4b", 65: "C1d", 78: "C2d", 91: "C3d", 104: "C4d"}
if host == "H-J":
    G1[27] = "C2b+s2/10"
G2 = {1: "OFF+s0.1/10"} if host == "H-J" else {11: "OFF+s0.1/60"}
med = st.median


def days(grid, cells):
    out = {}
    for p in PH:
        d = defaultdict(list)
        with open(f"{root}/{grid}/{host}-p{p}/out/risk-days.tsv") as f:
            next(f)
            for ln in f:
                x = ln.rstrip("\n").split("\t")
                c = int(x[0])
                if c in cells:
                    d[c].append(tuple(float(v) for v in x[3:7]))
        out[p] = d
    return out


def margin(grid, cells):
    out = {}
    for p in PH:
        d = defaultdict(dict)
        with open(f"{root}/{grid}/{host}-p{p}/out/margin.tsv") as f:
            h = next(f).rstrip("\n").split("\t")
            for ln in f:
                x = dict(zip(h, ln.rstrip("\n").split("\t")))
                c = int(x["cell"])
                if c in cells:
                    d[c][x["block"]] = x
        out[p] = d
    return out


def compose(dd, d0=D0):
    ec = peak = d0
    m = 0.0
    for e, up, dn, ddi in dd:
        m = max(m, peak - (ec + dn), ddi)
        peak = max(peak, ec + up)
        ec += e
    return ec - d0, m


dd1, mg1 = days("combos-grid", set(G1)), margin("combos-grid", set(G1))
cells = [(c, n, dd1, mg1) for c, n in G1.items()]
if G2:
    dd2, mg2 = days("combos-grid2", set(G2)), margin("combos-grid2", set(G2))
    cells += [(c, n, dd2, mg2) for c, n in G2.items()]

print(f"== {host}: by month, median of 4 phases: ret $ / max dd $ (month from 0) / ratio; then cell scaled to OFF's dd of the month: ret $ and x OFF")
off = {m: [compose(dd1[p][0][a:b]) for p in PH] for m, a, b in MON}
off["all"] = [compose(dd1[p][0]) for p in PH]
for c, nm, dd, mg in cells:
    line = [f"{nm:12s}"]
    for m, a, b in MON + [("all", 0, 79)]:
        v = [compose(dd[p][c][a:b]) for p in PH]
        r, x = med(q[0] for q in v), med(q[1] for q in v)
        ro, xo = med(q[0] for q in off[m]), med(q[1] for q in off[m])
        sc = med(q[0] * o[1] / q[1] for q, o in zip(v, off[m]))
        line.append(f"{m} {r:6.0f}/{x:5.0f}/{r/x:5.2f} @OFFdd {sc:6.0f} ({sc/ro:4.2f}x)")
    print(" | ".join(line))

print(f"== {host}: isolated liquidation labels (margin.tsv), median of 4 phases; per L: n liquidated Oct/Nov/Dec, net with liquidations Oct/Nov/Dec/all $, share of the cell's own net kept")
for c, nm, dd, mg in cells:
    blocks = sorted(mg[0][c])
    base = [med(float(mg[p][c][b]["net_usd"]) for p in PH) for b in blocks]
    print(f"{nm:12s} net by month {[round(x) for x in base]} all {sum(base):7.0f}; n_pos {[round(med(float(mg[p][c][b]['n_pos']) for p in PH)) for b in blocks]}")
    for L in ("2", "3", "5", "10"):
        n = [med(float(mg[p][c][b][f"B{L}_n"]) for p in PH) for b in blocks]
        adj_ph = [[float(mg[p][c][b]["net_usd"]) + float(mg[p][c][b][f"B{L}_delta_usd"]) for b in blocks] for p in PH]
        adj = [med(a[i] for a in adj_ph) for i in range(len(blocks))]
        tot = med(sum(a) for a in adj_ph)
        raw = med(sum(float(mg[p][c][b]["net_usd"]) for b in blocks) for p in PH)
        liq = med(sum(float(mg[p][c][b][f"B{L}_liq_usd"]) for b in blocks) for p in PH)
        print(f"    {L:>2}x: n {n} adj net {[round(x) for x in adj]} all {tot:7.0f} ({100*tot/raw:5.1f} % kept); liquidated positions' result at liquidation {liq:8.0f} $")
