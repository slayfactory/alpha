"""Question 2: how much of the fall is luck of the order of days, the lots refused by the deposit, the episode of 7 July. usage: a8.py <range tag>"""
# Glue: sums of stored finished lots by fw.py; no tape, no book
import sys
from fw import *
L = load(f'lots-{sys.argv[1]}.tsv.gz')
r = random.Random(3)


def redrawn(v, draws=1000):
    """the fall of grid 0 and 500 when the 3-day blocks are drawn with return and laid in a random order"""
    out = []
    for g in (0, 500):
        d = defaultdict(list)
        for t in v:
            if t[0]['grid'] == g:
                for p in t[3]:
                    d[p[0] // DAY // 3].append((p[0], p[2]))
        b = [[x[1] for x in sorted(z)] for z in d.values()]
        for _ in range(draws // 2):
            c = top = f = 0.0
            for z in r.choices(b, k=len(b)):
                for x in z:
                    c += x
                    top = max(top, c)
                    f = max(f, top - c)
            out.append(f)
    out.sort()
    return ' .. '.join('%.0f' % out[int(len(out) * q)] for q in (.05, .5, .95))


for n, s in (('live', LIVE), ('the autumn\'s', CH), ('the same, market at the stop', {**CH, 'stop': None}), ('the same, live\'s short', {**CH, 'short': None}), ('version 4', V4), ('v4, limit .25 % better', {**V4, 'stop': '+.25/100'}), ('mirror', MIR)):
    P = prep(L, s)
    v = deal(P)
    took = {id(t[0]) for t in v}
    out = [x for x in P if id(x[0]) not in took]
    print(f'{n:30s} {st(v)} | fall of redrawn blocks {redrawn(v)} | refused by the deposit {len(out) / 4:.1f} lots a grid, {sum(x[1] * x[4] for x in out) / 4:+.0f} $ at their stored or set exit')
    if sys.argv[1] == 'fj':
        w = [t for t in v if not (t[0]['coin'] == 'TACUSDT' and t[0]['t'] // DAY == 20641)]
        print(f'{"":30s} without TACUSDT of 7 July {st(w)}')
    else:
        w = [t for t in v if t[0]['t'] // DAY != 20739]
        print(f'{"":30s} without 13 October {st(w)}')
