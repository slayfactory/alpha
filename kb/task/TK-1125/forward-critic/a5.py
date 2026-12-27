"""Questions 1 and 2: the stop's sale and the short's early take inside the chosen set; what the wait costs in the tail. usage: a5.py <range tag> <walk.tsv>"""
# Glue: sums of stored finished lots by fw.py and of the stored later sales; no tape, no book
import sys, datetime
from fw import *
tag, walk = sys.argv[1:3]
L = load(f'lots-{tag}.tsv.gz')
mean = lambda x: sum(x) / len(x) if x else float('nan')
date = lambda t: datetime.datetime.utcfromtimestamp(t / 1000).strftime('%d.%m %H:%M:%S')
W = fall(deal(prep(L, LIVE)))
NO = deal(prep(L, {**CH, 'stop': None}))
print(tag, '--- the stop\'s sale inside the chosen set')
print('  market, as the engine', st(NO), 'score %.0f' % score(prep(L, {**CH, 'stop': None}), W)[0])
for n in STOPS:
    s = {**CH, 'stop': n}
    v = deal(prep(L, s))
    print(f'  {n:9s}', st(v), 'score %.0f' % score(prep(L, s), W)[0], 'worst lot %.1f' % min(t[2] for t in v), ' less market', band(v, NO))
print('--- the short\'s part inside the chosen set')
for p in (None, ('1R', 1.), ('1.5R', 1.), ('1.5R', .5), ('1.5R', 1 / 3), ('2R', 1.), ('2R', .5), ('3R', 1.), ('2%', 1.), ('2.5%', 1.), ('2.5%', .5), ('2.5%', 1 / 3), ('3%', 1.), ('st2', 1.), ('st3', 1.)):
    s = {**CH, 'short': p}
    v = deal(prep(L, s))
    print(f'  {str(p):28s}', st(v), 'score %.0f' % score(prep(L, s), W)[0], ' short', st(side(v, -1)))
print('--- and the same part for the long\'s listed lots beside it')
for p in (('1.5R', 1.), ('1.5R', .5), ('2.5%', 1 / 3), ('3R', 1.), ('st1', 1.)):
    v = deal(prep(L, {**CH, 'long': p}))
    print(f'  {str(p):28s}', st(v), ' long', st(side(v, 1)))
print('--- what a filled take did, one lot a line, all listed lots, engine\'s stop')
for sd in (1, -1):
    for pl in ('1.5R', '2R', '2.5%'):
        with_, wo = prep(L, S(**{'long' if sd > 0 else 'short': (pl, 1.0)})), prep(L, LIVE)
        g, l_, n, u, at = [], [], 0, 0.0, []
        for a, b in zip(with_, wo):
            if a[0]['sd'] != sd or not a[2]:
                continue
            n += 1
            x, y = deal([a])[0], deal([b])[0]
            got = 1 - x[3][-1][1] / x[1]
            if got > .5:
                at.append(x[3][0][0] - a[0]['t'])
                (g if x[2] > y[2] else l_).append((x[2] - y[2]) / 4)
        at.sort()
        k = len(at)
        print(f'  {"long " if sd > 0 else "short"} {pl:5s} lots with more than half sold early {k / n:.0%} of {n}; better than waiting {len(g) / max(k, 1):.0%}: {sum(g):+.0f} $, worse: {sum(l_):+.0f} $, net {sum(g) + sum(l_):+.0f}; ms from the fill, quarter / half / three quarters {[at[int(k * q)] for q in (.25, .5, .75)]}')
print('--- the worst fall of each grid')
for nm, v in (('live', deal(prep(L, LIVE))), ('chosen', deal(prep(L, CH))), ('chosen, market at the stop', NO)):
    for g in (0, 500):
        e = sorted((p[0], p[2], t[0]['coin'], t[0]['sd'], t[4]) for t in v if t[0]['grid'] == g for p in t[3])
        c = top = d = 0.0
        i0, a, b = -1, 0, 0
        for i, x in enumerate(e):
            c += x[1]
            if c > top:
                top, i0 = c, i
            if top - c > d:
                d, a, b = top - c, i0 + 1, i
        big = sorted(e[a:b + 1], key=lambda x: x[1])[:4]
        print(f'  {nm}, grid {g}: {d:.1f} $ {date(e[a][0])} - {date(e[b][0])}, {b - a + 1} exits; ', [(x[2], x[3], 'list' if x[4] else 'line', round(x[1], 1), date(x[0])) for x in big])
print('--- the wait in the tail: stopped lots (list and line) where the 1 % limit is worse than the market by most, $ a lot')
P = [x for x in prep(L, S(still=(8, .15))) if x[0]['stops'] and x[0]['grid'] == 0]
d = sorted(((x[0]['stops'][5][1] - x[0]['net']) * x[0]['size'], x[0]['coin'], x[0]['sd'], date(x[0]['t'])) for x in P if x[0]['stops'][5])
print('  worst', [(round(a, 1), *b) for a, *b in d[:6]])
print('  best ', [(round(a, 1), *b) for a, *b in d[-6:]])
print(f'  grid 0: sum {sum(x[0] for x in d):+.1f}; the ten best {sum(x[0] for x in d[-10:]):+.1f}, the ten worst {sum(x[0] for x in d[:10]):+.1f}, lots {len(d)}')
print('--- all stopped lots of the list sold at the market later, no limit at all, bps of the size less the stored sale')
f = open(walk)
h = {c: i for i, c in enumerate(f.readline().rstrip('\n').split('\t'))}
keys = {(l['grid'], l['coin'], l['sd'], l['t']): l for l in L[0] if l['fine'] and l['stops']}
got = defaultdict(list)
for line in f:
    r = line.rstrip('\n').split('\t')
    if r[h['cell']] != '3404' or r[h['how']] != '4':
        continue
    l = keys.get((int(r[h['phase']]), r[h['coin']], 1 if float(r[h['sd']]) > 0 else -1, int(r[h['t_in_ms']])))
    if not l:
        continue
    q = lambda n: float(r[h[f's{n}_real_bps']] or r[h[f's{n}_model_bps']] or 'nan')
    for n in (0, 1, 28, 108, 508):
        x = q(n) - q(4)
        if x == x:
            got[(l['sd'], n)].append((x, l['size']))
        got[(l['sd'], n, 'kind')].append(bool(r[h[f's{n}_real_bps']]) == bool(r[h['s4_real_bps']]))
for sd in (1, -1):
    print('  ', 'long ' if sd > 0 else 'short', {n: f'{mean([a for a, _ in got[(sd, n)]]):+.1f} bps, {sum(a * 1e-4 * b for a, b in got[(sd, n)]) / 4:+.0f} $, same source {mean(got[(sd, n, "kind")]):.1%}' for n in (0, 1, 28, 108, 508)})
