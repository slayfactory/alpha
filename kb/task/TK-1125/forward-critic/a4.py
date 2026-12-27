"""Question 2: the borders of a range, the order of the deposit, the fall of one account, the days with no book. usage: a4.py <range tag> <first day> <last day>"""
# Glue: sums of stored finished lots by fw.py; no tape, no book
import sys
from fw import *
tag, a, b = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
L = load(f'lots-{tag}.tsv.gz')
for n, s in (('live', LIVE), ('chosen', CH), ('version 4', V4)):
    v = deal(prep(L, s))
    t = [x[0]['t'] // DAY for x in v]
    e = [max(p[0] for p in x[3]) // DAY for x in v]
    print(n, 'fills on days', min(t), max(t), 'exits', min(e), max(e), '; lots filled on the first two / last two days', sum(x <= a + 1 for x in t), sum(x >= b - 1 for x in t), '; exits after the last day', sum(x > b for x in e),
          '; fills not in time order inside a grid', sum(1 for p, q in zip(v, v[1:]) if p[0]['grid'] == q[0]['grid'] and p[0]['t'] > q[0]['t']))
    # the fall of the four deposits added up as one account, and with a lot's whole result booked at its last exit
    ev = sorted((p[0], p[2] / 4) for x in v for p in x[3])
    c = top = d = 0.0
    for _, y in ev:
        c += y
        top = max(top, c)
        d = max(d, top - c)
    f = [fall([x for x in v if x[0]['grid'] == g]) * 4 for g in (0, 250, 500, 750)]
    print(f'   fall: mean of the grids {fall(v):.1f}, each {[round(x, 1) for x in f]}, the four as one account {d:.1f}')
    # held $ at any fill
    top = 0
    for g in (0, 250, 500, 750):
        held = []
        for x in v:
            if x[0]['grid'] != g:
                continue
            held = [h for h in held if h[0] > x[0]['t']] + [(p[0], p[1]) for p in x[3]]
            top = max(top, sum(h[1] for h in held))
    print(f'   the most $ held at once {top:.1f}')
q = [x[0] for x in prep(L, CH)]
print('still value missing on listed-out longs', sum(1 for l in L[0] if not l['fine'] and l['sd'] > 0 and l['still'][3] is None), 'of', sum(1 for l in L[0] if not l['fine'] and l['sd'] > 0),
      '; line lots on coins without a minute bar', sum(1 for l in q if not l['fine'] and l['ticked']), 'of', sum(1 for l in q if not l['fine']))
print('stick move missing', sum(1 for l in L[0] if l['places'][8] is None), 'of', len(L[0]), '; stopped lots with no sale read', sum(1 for l in L[0] if l['how'] == 4 and not l['stops']), 'of', sum(1 for l in L[0] if l['how'] == 4))
