"""Question 2: the page's own rule (greedy, stop at a band that touches zero) on other cuts of the autumn, and what each choice makes on February - July. usage: a6.py <cut>"""
# Glue: sums of stored finished lots by fw.py; no tape, no book
import sys
import fw
from fw import *
cut = sys.argv[1]
F, G = load('lots-oct.tsv.gz'), load('lots-fj.tsv.gz')
keep = None
if cut == 'usd':
    fw.score = lambda P, want: (usd(deal(P)), 1.0)
    fw.factor = lambda P, want: 1.0
elif cut != 'all':
    k, x = cut.split(':')
    if k == 'no':
        keep = lambda l, name=x: month(l['t']) != name
    elif k == 'coin':
        keep = lambda l, name=x: l['coin'] != name
    elif k == 'days':
        a, b = map(int, x.split('-'))
        keep = lambda l, a=a, b=b: not a <= l['t'] // DAY <= b
want = fall(deal(prep(F, LIVE, keep)))
now, said = LIVE, []
cur, k0 = fw.score(prep(F, LIVE, keep), want)
for _ in range(8):
    best = None
    for slot, v in variants():
        if now[slot] not in (None, 0):
            continue
        s = {**now, slot: v}
        x, k = fw.score(prep(F, s, keep), want)
        if best is None or x > best[0]:
            best = (x, slot, v, s, k)
    if best is None or best[0] <= cur + 1e-6:
        break
    bd = band(deal(prep(F, best[3], keep), best[4]), deal(prep(F, now, keep), k0))
    low = float(bd.split('[')[1].split(',')[0])
    if low <= 0:
        said.append(f'STOP before {best[1]} {best[2]} {bd}')
        break
    said.append(f'{best[1]} {best[2]} {bd}')
    now, cur, k0 = best[3], best[0], best[4]
live = deal(prep(G, LIVE))
v = deal(prep(G, now))
print(f'{cut} | live fall {want:.1f} | ' + ' -> '.join(said))
print(f'   on February - July: {st(v)}  less live {band(v, live)}  score {score(prep(G, now), fall(live))[0]:.0f};  long {st(side(v, 1))};  short {st(side(v, -1))}')
print(f'   on October - December whole: {st(deal(prep(F, now)))}')
