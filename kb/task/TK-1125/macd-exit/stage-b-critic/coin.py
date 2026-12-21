# one-off critic count: does "this coin is better with the short exit" in Oct+Nov persist in Dec? (common lots with OFF)
import sys, collections
f = sys.argv[1]; want = set(sys.argv[2].split(','))
def rows():
    with open(f) as fh:
        h = fh.readline().rstrip('\n').split('\t'); ix = {n:i for i,n in enumerate(h)}
        c = [ix[n] for n in ('cell','job','coin','sd','rung','t_in_ms','net_usd')]
        for line in fh:
            p = line.split('\t', 21)
            if p[0] == '0' or p[0] in want: yield [p[i] for i in c]
off = {}; D = collections.defaultdict(lambda: collections.defaultdict(lambda: [0.0, 0.0, 0, 0.0, 0.0, 0]))
buf = []
for r in rows():
    if r[0] == '0': off[(r[2], r[3], r[4], r[5])] = (float(r[6]), r[1])
    else: buf.append(r)
for cell, job, coin, sd, rung, ti, usd in buf:
    o = off.get((coin, sd, rung, ti))
    if o is None: continue
    d = D[cell][coin]; usd = float(usd)
    if o[1] == '2026-12': d[3] += usd; d[4] += o[0]; d[5] += 1
    else: d[0] += usd; d[1] += o[0]; d[2] += 1
for cell in sorted(D, key=int):
    sel = [c for c, d in D[cell].items() if d[2] >= 10 and d[0] > d[1]]
    rest = [c for c, d in D[cell].items() if c not in sel]
    s = lambda cs, i: sum(D[cell][c][i] for c in cs)
    pers = sum(1 for c in sel if D[cell][c][5] > 0 and D[cell][c][3] > D[cell][c][4]); act = sum(1 for c in sel if D[cell][c][5] > 0)
    print(f"cell {cell}: coins better with it in Oct+Nov (>=10 lots) {len(sel)} of {len(D[cell])}; on them Oct+Nov cell {s(sel,0):.0f} vs OFF {s(sel,1):.0f} ({s(sel,2)} lots); Dec cell {s(sel,3):.0f} vs OFF {s(sel,4):.0f} ({s(sel,5)} lots), coins still better in Dec {pers} of {act}; mixed Dec book (cell on them, OFF on the rest) {s(sel,3)+s(rest,4):.0f} vs OFF Dec {s(sel,4)+s(rest,4):.0f}")
