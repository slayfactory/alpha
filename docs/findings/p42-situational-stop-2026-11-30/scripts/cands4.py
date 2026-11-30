"""TK-786 раунд 3б: скорость по закрытию 1-с бара (не по одиночному отпечатку)."""
import cands
from cands import scan, bps, ctx
def speedc(k, N):
    return lambda r: scan(r, lambda p, i: p['s'][i][0] - p['ent'] <= N * 60 and bps(p, p['s'][i][4]) >= k * p['natr'])
if __name__ == '__main__':
    C = {}
    for k in (2, 3, 4):
        for N in (5, 10, 15): C['12 lo24 ≥ 10 → закрытие 1 с > %d NATR за %d мин' % (k, N)] = ctx(10, speedc(k, N))
    for N in (5, 10): C['12 без контекста: закрытие 1 с > 3 NATR за %d мин' % N] = speedc(3, N)
    cands.report(C, 'r3b.json')
