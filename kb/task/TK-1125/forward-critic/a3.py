"""Question 1: the mechanism of each lever. usage: a3.py <range tag>"""
# Glue: sums of stored finished lots by fw.py; no tape, no book
import sys
from fw import *
tag = sys.argv[1]
L = load(f'lots-{tag}.tsv.gz')
mean = lambda x: sum(x) / len(x) if x else float('nan')
bps = lambda x: 1e4 * mean(x)
print(tag, '--- the sale at the stop, listed and still lots of the chosen set, one a lot, bps of the size')
P = [x[0] for x in prep(L, S(still=(8, .15))) if x[0]['how'] == 4 and x[0]['stops']]
for sd in (1, -1, 0):
    q = [l for l in P if sd in (0, l['sd'])]
    print({1: 'long', -1: 'short', 0: 'both'}[sd], 'stopped lots', len(q), 'net as stored %.1f' % bps([l['net'] for l in q]))
    for i, n in enumerate(STOPS):
        d = [(l['stops'][i][1] - l['net']) if l['stops'][i] else 0.0 for l in q]
        w = [l['size'] for l in q]
        same = sum(1 for l in q if not l['stops'][i])
        print(f'   {n:9s} less the stored sale: mean {bps(d):+6.1f}, by $ {sum(a * b for a, b in zip(d, w)) / 4:+7.1f} $; better {mean([x > 0 for x in d]):.0%} worse {mean([x < 0 for x in d]):.0%}; stored kept {same / len(q):.0%}')
    r = [l['b100'] for l in q if l['b100'] is not None and abs(l['b100']) < 1]
    s = [l['sd'] * (l['wout'] / l['stop'] - 1) for l in q if l['wout']]
    print('   the stored sale from the stop: mean %.1f bps; best print of the next 100 ms at least: the stop %.0f %%, +0.5 %% %.0f %%, +1 %% %.0f %%' % (bps(s), 100 * mean([x >= 0 for x in r]), 100 * mean([x >= .005 for x in r]), 100 * mean([x >= .01 for x in r])))
    full = [l for l in q if l['stops'][5]]
    at = [1e4 * abs(l['stops'][5][1] - (l['sd'] * (l['stop'] * (1 + l['sd'] * .01) / l['p'] - 1) - MK * (1 + l['stop'] * (1 + l['sd'] * .01) / l['p']))) < .01 for l in full]
    print('   of the 1 %% limits: filled whole %.0f %%, the rest goes to the market after 108 ms' % (100 * sum(at) / len(q)))
print('--- the simple wait: every stopped lot sold at the market 28 / 108 / 508 ms after the trigger is not a listed lever; read from the unfilled limits above')
print('--- the early take, by side: how far a lot goes for us and what is left of it')
for near in (0, 1):
    for sd in (1, -1):
        q = [l for l in L[near] if l['fine'] and l['sd'] == sd]
        R = [abs(l['stop'] / l['p'] - 1) for l in q]
        m = [l['mfe'] / 100 / r for l, r in zip(q, R)]
        e = [l['net'] / r for l, r in zip(q, R)]
        for b in (1, 1.5, 2, 3):
            hit = [i for i in range(len(q)) if m[i] >= b]
            print(f'near {near} {"long " if sd > 0 else "short"} reaches {b} R: {len(hit) / len(q):.0%} of {len(q)}; end of those {mean([e[i] for i in hit]):+.2f} R (price {b}), all lots {mean(e):+.3f} R')
print('--- the entry 0.05 % nearer: lots of both cells by blow')
A = {(l['grid'], l['coin'], l['sd'], l['blow']): l for l in L[0] if l['fine']}
B = {(l['grid'], l['coin'], l['sd'], l['blow']): l for l in L[1] if l['fine']}
for sd in (1, -1):
    a = [k for k in A if k[2] == sd]
    b = [k for k in B if k[2] == sd]
    both = [k for k in a if k in B]
    new = [k for k in b if k not in A]
    gone = [k for k in a if k not in B]
    f = lambda D, K: f'{len(K) / 4:.0f} lots a grid, {sum(D[k]["size"] * D[k]["net"] for k in K) / 4:+.0f} $, {mean([D[k]["net"] / abs(D[k]["stop"] / D[k]["p"] - 1) for k in K]):+.3f} R'
    print('long ' if sd > 0 else 'short', '| both cells, far:', f(A, both), '| near:', f(B, both), '| only near:', f(B, new), '| only far:', f(A, gone))
