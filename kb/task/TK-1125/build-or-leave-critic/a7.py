# Glue: reads the stored orders of cell 3404 and the stored lots (result tables), a critic's check; no engine, page or later run is built on it
from bl import *
from lib import table, NEW, SEEN
import os, zipfile, bisect, struct
q = sys.argv[1]; O = {"fj": NEW, "od": SEEN}[q]; MIN = 60000; lo, hi = RNG[q]
def funds(sym, memo={}):
    if sym in memo: return memo[sym]
    f = {}
    for m in range(2, 8):
        for d in ("/data/tk1125/fund-month/", "/data/tk1125/build-or-leave/fund-month/"):
            p = f"{d}{sym}-fundingRate-2026-{m:02d}.zip"
            if os.path.exists(p):
                z = zipfile.ZipFile(p)
                for r in z.read(z.namelist()[0]).decode().split("\n")[1:]:
                    x = r.split(",")
                    if x[0].isdigit(): f[int(x[0]) // MIN] = float(x[2]) * 100
                break
    p = f"/data/bars/m42/{sym}.m42"
    if os.path.exists(p):
        with open(p, "rb") as h:
            nd, nf = struct.unpack("<II", h.read(12)[4:]); h.seek(12 + 12 * nd); b = h.read(24 * nf)
        for k in range(nf):
            m, r, _ = struct.unpack("<qqq", b[24 * k:24 * k + 24]); f.setdefault(m, r / 1e6)
    k = sorted(x for x in f if lo * 1440 <= x < (hi + 1) * 1440); memo[sym] = (k, [f[x] for x in k]); return memo[sym]
def s24(sym, t):
    m = t // MIN; k, r = funds(sym); i = bisect.bisect_left(k, m)
    return sum(r[bisect.bisect_left(k, m - 1440):i]) if i and m - k[i - 1] <= 480 and m - 1440 >= lo * 1440 else None
BIN = [(-1e9, -1), (-1, -.3), (-.3, 0), (0, .1), (.1, 1), (1, 1e9)]; st = collections.defaultdict(lambda: collections.Counter())
for g_ in (0, 250, 500, 750):
    for r in table(f"{O}/sn/p{g_}/blow-orders.tsv"):
        if r["cell"] != "3404" or r["coin"] == "LYNUSDT": continue
        s = s24(r["coin"], int(r["t_blow_ms"]))
        if s is None: continue
        b = next(i for i, (a, c) in enumerate(BIN) if a < s <= c); k = (int(r["sd"]), b); st[k]["n"] += 1; st[k][r["gone"]] += 1; st[k]["rej"] += int(r["rejected"]) > 0; st[k]["rej_n"] += int(r["rejected"]); st[k]["filled_rej"] += r["gone"] == "filled" and int(r["rejected"]) > 0
print(q, "orders of the live cell, every contract: how many were refused by the last print")
for sd in (-1, 1):
    for i, (a, c) in enumerate(BIN):
        x = st[(sd, i)]; n = x["n"] or 1; print("  ", "short" if sd < 0 else "long ", f"sum24 {a:g} .. {c:g}: {x['n']:6d} orders, filled {100 * x['filled'] / n:.1f} %, refused once or more {100 * x['rej'] / n:.1f} %, refusals an order {x['rej_n'] / n:.2f}, of the filled {100 * x['filled_rej'] / max(1, x['filled']):.1f} %", {y: z for y, z in x.items() if y not in ("n", "rej", "rej_n", "filled", "filled_rej")})
# lots held over a funding stamp: the payment the stored $ does or does not hold
A = read(q); n = 0; pay = collections.Counter(); w = []
for l in A:
    k, r = funds(l["coin"]); i = bisect.bisect_right(k, l["t_in"] // MIN)
    if i < len(k) and k[i] * MIN <= l["t_out"]: n += 1; v = -l["sd"] * r[i] / 100 * l["size"]; pay["list" if l["fine"] else "outside"] += v / 4; w.append((round(v, 2), l["coin"], round(r[i], 2)))
print("lots over a funding stamp", n, "payment $ a grid (+ ours)", {a: round(b, 1) for a, b in pay.items()}, "largest", sorted(w)[:3], sorted(w)[-3:])
