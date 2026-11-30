"""TK-786 раунд 3: контекст lo24 × скорость хода против (поверхность), контекст × «без касания»."""
import json
import lib, cands
from cands import T, stale, ctx
from cands2 import speed
if __name__ == '__main__':
    C = {}
    for thr in (5, 8, 10, 12):
        for k in (2, 3, 4):
            for N in (5, 10, 15): C['10 lo24 ≥ %d → > %d NATR за %d мин' % (thr, k, N)] = ctx(thr, speed(k, N))
    for thr in (5, 8, 12): C['11 lo24 ≥ %d → без касания 15 мин > 2 NATR' % thr] = ctx(thr, stale(15, 2))
    cands.report(C, 'r3.json')
