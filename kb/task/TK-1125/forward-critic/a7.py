"""Question 1, what to build on: a few sets around version 4 and the autumn's choice on both ranges (seen days, looked at after the page). usage: a7.py <range tag>"""
# Glue: sums of stored finished lots by fw.py; no tape, no book
import sys
from fw import *
L = load(f'lots-{sys.argv[1]}.tsv.gz')
live = deal(prep(L, LIVE))
W = fall(live)
v4 = deal(prep(L, V4))
R = [('live', LIVE), ('the autumn\'s', CH), ('+ near', {**CH, 'near': 1}), ('+ near, + long third 2.5 %', {**CH, 'near': 1, 'long': ('2.5%', 1 / 3)}), ('version 4', V4),
     ('v4, limit .25 % better', {**V4, 'stop': '+.25/100'}), ('v4, limit 1 % better', {**V4, 'stop': '+1/100'}), ('v4, short 1.5R whole', {**V4, 'short': ('1.5R', 1.0)}), ('v4, short 1.5R half', {**V4, 'short': ('1.5R', .5)}),
     ('v4, no life rule', {**V4, 'life': 0}), ('v4, no size rule', {**V4, 'size': 0}), ('v4, neither', {**V4, 'life': 0, 'size': 0}), ('v4 + Ke', {**V4, 'ke': 1}),
     ('v4, neither, .25 %, short 1.5R half', {**V4, 'life': 0, 'size': 0, 'stop': '+.25/100', 'short': ('1.5R', .5)}),
     ('v4, next print', {**V4, 'stop': 'next'}), ('v4, market at the stop', {**V4, 'stop': None}), ('v4, no still line', {**V4, 'still': None}), ('v4, far limit', {**V4, 'near': 0})]
for n, s in R:
    v = deal(prep(L, s))
    print(f'{n:38s} {st(v)}  score {score(prep(L, s), W)[0]:5.0f}  worst {min(t[2] for t in v):.1f}  less v4 {band(v, v4)} | long {st(side(v, 1))} | short {st(side(v, -1))}')
