import sys, collections
W = "/data/tk1125/win"
IN, OUT = sys.argv[1], sys.argv[2]
T14 = 1794614400000.0
def tsv(p):
    L = open(p).read().split("\n"); h = L[0].split("\t")
    return [dict(zip(h, map(float, r.split("\t")))) for r in L[1:] if r]
A = tsv(f"{IN}/attrs.tsv")
by = collections.defaultdict(list)
for r in A: by[int(r["coin"])].append(r["t_first"])
for c in by: by[c].sort()
tot = {}
for name in ("frozen", "skipped"):
    rows = [r for r in tsv(f"{OUT}/{name}.tsv") if r["D"] >= T14]
    low = [r for r in rows if r["nk"] < 6]
    after = [r for r in low if len(by[int(r["coin"])]) >= 6 and by[int(r["coin"])][5] > r["D"]]
    tot[name] = (len(rows), len(low), len(after))
    print(f"{name}: D>=14.11 {len(rows)}, nk<6 {len(low)} (nk values {dict(collections.Counter(int(r['nk']) for r in low))}), 6th burst starts after D {len(after)}")
print("nk<6 total", sum(v[1] for v in tot.values()), "; 6th after D total", sum(v[2] for v in tot.values()))
# the stored A/B windows: any with nk < 6 (frozen/skipped, all D)
