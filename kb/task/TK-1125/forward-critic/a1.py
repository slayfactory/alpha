"""Questions 1, 3, 4: the page's sets recounted, the levers one by one, the still plateau. usage: a1.py <range tag>"""
# Glue: sums of stored finished lots by fw.py; no tape, no book
import sys
from fw import *
tag = sys.argv[1]
L = load(f'lots-{tag}.tsv.gz')
print(tag, 'lots', {k: len(v) for k, v in L.items()})
live = deal(prep(L, LIVE))
W = fall(live)
sets = [('live', LIVE), ('chosen', CH), ('no stop', END), ('mirror', MIR), ('version 4', V4)]
for n, s in sets:
    v = deal(prep(L, s))
    sc, k = score(prep(L, s), W)
    print(f'{n:10s} all   {st(v)}  score {sc:.0f} k {k:.2f}  less live by days {band(v, live)} by coins {band(v, live, "coin")}')
    for sd, nm in ((1, 'long'), (-1, 'short')):
        print(f'{"":10s} {nm:5s} {st(side(v, sd))}  less live by days {band(side(v, sd), side(live, sd))}')
    if n in ('chosen', 'version 4', 'live'):
        a = [t for t in v if not t[4]]
        b = [t for t in v if t[4]]
        print(f'{"":10s} on the line outside the list {st(a)}   list {st(b)}')
        m = defaultdict(float)
        for t in v:
            for p in t[3]:
                m[month(p[0])] += p[2] / 4
        print(f'{"":10s} months', {a: round(b) for a, b in m.items()})
        by = sorted((t[2] / 4 for t in v), reverse=True)
        T = sorted(v, key=lambda t: t[0]['t'])
        last = [t for t in T if t[0]['t'] >= T[0][0]['t'] + .75 * (T[-1][0]['t'] - T[0][0]['t'])]
        ev = defaultdict(float)
        for t in v:
            ev[(t[0]['coin'], t[0]['blow'] // 1000)] += t[2] / 4
        e = sorted(ev.values(), reverse=True)
        print(f'{"":10s} top 10 lots {sum(by[:10]) / usd(v):.1%}, top 10 events {sum(e[:10]) / usd(v):.1%} of {len(e)}; last quarter {usd(last) / usd(v):.1%}; worst event {e[-1]:.1f}')
print('--- one lever at a time from live, and the chosen set less one')
one = {k: CH[k] for k in ('still', 'stop', 'short')}
one2 = {**one, 'near': 1}
base = deal(prep(L, CH))
for k, x in one2.items():
    v = deal(prep(L, S(**{k: x})))
    print(f'live + {k:6s} {st(v)}  score {score(prep(L, S(**{k: x})), W)[0]:.0f}  less live {band(v, live)}')
for k in one:
    s = {**CH, k: None}
    v = deal(prep(L, s))
    print(f'chosen less {k:6s} {st(v)}  score {score(prep(L, s), W)[0]:.0f}  chosen less it {band(base, v)}')
s = {**CH, 'near': 1}
v = deal(prep(L, s))
print(f'chosen + near      {st(v)}  score {score(prep(L, s), W)[0]:.0f}  less chosen {band(v, base)}')
for n, s in (('both ways: still 4h<10, near', S(near=1, still=(4, .10))), ('+ stop 0.5 % better', S(near=1, still=(4, .10), stop='+.5/100')),
             ('+ short 1.5R all', S(near=1, still=(4, .10), stop='+.5/100', short=('1.5R', 1.0))), ('+ short 2R half', S(near=1, still=(4, .10), stop='+.5/100', short=('2R', .5))),
             ('+ short 2.5% third', S(near=1, still=(4, .10), stop='+.5/100', short=('2.5%', 1 / 3)))):
    v = deal(prep(L, s))
    print(f'{n:30s} {st(v)}  score {score(prep(L, s), W)[0]:.0f}')
print('--- every still line inside the chosen set, and alone')
no = deal(prep(L, {**CH, 'still': None}))
print(f'no line         {st(no)}')
for w in HOURS:
    for b in (.05, .10, .15, .20):
        s = {**CH, 'still': (w, b)}
        v = deal(prep(L, s))
        a = [t for t in v if not t[4]]
        al = deal(prep(L, S(still=(w, b))))
        print(f'{w:2d} h < {b:.0%}  {st(v)}  score {score(prep(L, s), W)[0]:5.0f} | the line lots {st(a)} | alone over live {usd(al) - usd(live):+.0f}')
