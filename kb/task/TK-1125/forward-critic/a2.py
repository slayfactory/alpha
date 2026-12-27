"""Question 2: does the choice hang on one episode, and what the path takes on other cuts of the same autumn. usage: a2.py <range tag> <cut>"""
# Glue: sums of stored finished lots by fw.py; no tape, no book
import sys
from fw import *
tag, cut = sys.argv[1:3]
L = load(f'lots-{tag}.tsv.gz')
live = deal(prep(L, LIVE))


def worst(v):
    """the falls of the four grids: from, to, the lots that made them"""
    for g in (0, 250, 500, 750):
        e = sorted((p[0], p[2], t[0]['coin'], t[0]['sd']) for t in v if t[0]['grid'] == g for p in t[3])
        c = top = d = 0.0
        i0 = s0 = a = b = 0
        for i, x in enumerate(e):
            c += x[1]
            if c > top:
                top, i0 = c, i
            if top - c > d:
                d, a, b = top - c, i0 + 1, i
        big = sorted(e[a:b + 1], key=lambda x: x[1])[:3]
        print(f'  grid {g}: {d:.1f} $ from day {e[a][0] // DAY - 20727 + 1} to {e[b][0] // DAY - 20727 + 1} of October; the largest minuses', [(x[2], x[3], round(x[1], 1), x[0] // DAY - 20726) for x in big])


if cut == 'worst':
    print('live'), worst(live)
    print('chosen'), worst(deal(prep(L, CH)))
    print('chosen without the limit'), worst(deal(prep(L, {**CH, 'stop': None})))
elif cut == 'all':
    path(L, steps=4)
else:
    # e.g. "no:Oct", "coin:IRYSUSDT", "days:20748-20750"
    k, x = cut.split(':')
    if k == 'no':
        keep = lambda l: month(l['t']) != x
    elif k == 'coin':
        keep = lambda l: l['coin'] != x
    else:
        a, b = map(int, x.split('-'))
        keep = lambda l: not a <= l['t'] // DAY <= b
    print(tag, cut)
    path(L, keep, steps=4)
