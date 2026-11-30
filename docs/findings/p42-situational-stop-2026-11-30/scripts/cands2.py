"""TK-786 раунд 2: BTC, скорость, МПП-прогресс, половина позиции, перезаход."""
import json, bisect
import lib, cands
from cands import T, scan, bps, prep, stale, aggr, struct, fixed, ctx
BT = {b['n']: b['m1'] for b in json.load(open(lib.W + 'btc.json'))}
def btc_ret(r, sec):
    m = BT[r['n']]; ts = [b[0] for b in m]; em = r['ent_ms'] // 60000
    i0 = bisect.bisect_left(ts, em) - 1; i = bisect.bisect_right(ts, sec // 60) - 1   # закрытие предыдущей полной минуты: без заглядывания
    i = min(i, bisect.bisect_left(ts, sec // 60) - 1)
    if i0 < 0 or i < 0: return 0.0
    return (m[i][4] / m[i0][4] - 1) * 1e4
def btcdiv(k, bmax):
    """5: монета против нас на ≥ k NATR, а BTC с входа не вырос (≤ bmax bps): рост своей монеты, не рынка."""
    return lambda r: scan(r, lambda p, i: bps(p, p['s'][i][4]) >= k * p['natr'] and btc_ret(r, p['s'][i][0]) <= bmax)
def speed(k, N):
    """6: против на ≥ k NATR в первые N мин (резкий выход вверх сразу после входа)."""
    return lambda r: scan(r, lambda p, i: p['s'][i][0] - p['ent'] <= N * 60 and bps(p, p['s'][i][2]) >= k * p['natr'])
def noprog(N, x, k):
    """7: за первые N мин ни разу не было ≥ x NATR в нашу сторону, и цена выше входа на ≥ k NATR."""
    def c(p, i):
        s = p['s']
        if s[i][0] - p['ent'] < N * 60: return False
        if 'mf' not in p:
            p['mf'] = max([(1 - b[3] / p['e']) * 1e4 for b in s[p['i0']:] if b[0] - p['ent'] <= N * 60] or [0])
        return p['mf'] < x * p['natr'] and bps(p, s[i][4]) >= k * p['natr']
    return lambda r: scan(r, c)
def half(f):
    """8: выход половиной позиции (вторая половина — путь прогона)."""
    def g(r):
        return f(r)
    g.half = True
    return g
if __name__ == '__main__':
    C = {}
    for k in (2, 4):
        for bm in (0, -30): C['5 монета > %d NATR, BTC ≤ %+d bps' % (k, bm)] = btcdiv(k, bm)
    C['6 > 3 NATR за 5 мин'] = speed(3, 5); C['6 > 4 NATR за 10 мин'] = speed(4, 10)
    C['7 нет 1 NATR за 10 мин, > 3 NATR'] = noprog(10, 1, 3); C['7 нет 1 NATR за 20 мин, > 3 NATR'] = noprog(20, 1, 3)
    o = cands.report(C, 'r2a.json')
    R = {'9 перезаход: ' + k: f for k, f in [('фикс 150', fixed(150)), ('фикс 200', fixed(200)), ('структура H15 tick', struct(15, 'tick')),
          ('без касания 15 мин > 2 NATR', stale(15, 2)), ('агрессия ×3', aggr(3)), ('агрессия ×5', aggr(5)),
          ('lo24 ≥ 10 → без касания 15 мин > 2 NATR', ctx(10, stale(15, 2))), ('lo24 ≥ 10 → фикс 150', ctx(10, fixed(150)))]}
    cands.report(R, 'r2b.json', reentry=True)
