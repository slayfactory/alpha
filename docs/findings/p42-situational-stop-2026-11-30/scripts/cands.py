"""TK-786 раунд 1: кандидаты ситуационного стопа, what-if по 1-с барам. Решение — на закрытии 1-с бара, исполнение — открытие следующего (≤ 1 с)."""
import json, bisect, sys
import lib
T = lib.load()
def prep(r):
    if '_p' in r: return r['_p']
    s, i0, e1s = lib.hold(r); e = r['e1'] * 1e8; em = r['ent_ms'] // 60000
    m = r['m1']
    H = {L: max([b[2] for b in m if em - L <= b[0] < em] or [e]) for L in (15, 30, 60, 240)}
    pre = [b for b in m if em - 60 <= b[0] < em]
    nb = sum(b[5] for b in pre) / 60; nt = sum(b[5] + b[6] for b in pre) / 60
    ts = [b[0] for b in s]; cb = [0.0]
    for b in s: cb.append(cb[-1] + b[5])
    r['_p'] = p = dict(s=s, i0=i0, end=e1s, e=e, natr=r['natr_bps'], H=H, nb=nb, nt=nt, ts=ts, cb=cb, ent=r['ent_ms'] / 1000,
                       touch=(r['touch_ms'] / 1000 if r['touch_ms'] else 1e18))
    return p
def scan(r, cond):
    p = prep(r); s = p['s']
    for i in range(p['i0'], len(s)):
        if s[i][0] >= p['end']: return None
        if cond(p, i): return lib.fire(r, i)
    return None
bps = lambda p, x: (x / p['e'] - 1) * 1e4
# --- кандидаты ---
def fixed(X): return lambda r: scan(r, lambda p, i: bps(p, p['s'][i][2]) >= X)
def struct(L, mode):
    """1: цена выше максимума L мин до входа (откуда начался подход). mode tick — любой отпечаток; c1 — закрытие минуты (по последнему тику минуты)."""
    def c(p, i):
        b = p['s'][i]
        if mode == 'tick': return b[2] > p['H'][L]
        nxt = p['s'][i + 1][0] if i + 1 < len(p['s']) else b[0] + 60
        return (nxt // 60 != b[0] // 60) and b[4] > p['H'][L]       # последний бар минуты
    return lambda r: scan(r, c)
def stale(N, k):
    """2: прошло ≥ N мин, касания уровня не было, цена (закрытие 1 с) выше входа на ≥ k·NATR."""
    return lambda r: scan(r, lambda p, i: p['s'][i][0] - p['ent'] >= N * 60 and p['s'][i][0] < p['touch'] and bps(p, p['s'][i][4]) >= k * p['natr'])
def aggr(m, a=50, win=60):
    """3: против на ≥ a bps, за последние win с цена выросла ≥ 1 NATR, тейкер-покупки за win с ≥ m × норма монеты (средняя минута за 60 мин до входа)."""
    def c(p, i):
        s = p['s']; b = s[i]
        if bps(p, b[4]) < a: return False
        j = bisect.bisect_left(p['ts'], b[0] - win + 1)
        if (b[4] / s[j][1] - 1) * 1e4 < p['natr']: return False
        return (p['cb'][i + 1] - p['cb'][j]) >= m * p['nb'] * win / 60
    return lambda r: scan(r, c)
def ctx(thr, inner):
    """4: контекст входа — правило inner только у сделок с lo24 ≥ thr % (монета над 24-ч минимумом), остальным — стоп 4 % как в прогоне."""
    return lambda r: inner(r) if r['f']['lo24'] >= thr else None
def r1():
    C = {}
    for X in (100, 150, 200, 300): C['0 фикс %d bps' % X] = fixed(X)
    for L in (15, 60, 240):
        for md in ('tick', 'c1'): C['1 структура H%d %s' % (L, md)] = struct(L, md)
    for N in (15, 30, 60):
        for k in (2, 4): C['2 без касания %d мин, > %d NATR' % (N, k)] = stale(N, k)
    for m in (3, 5, 10): C['3 агрессия покупок ×%d' % m] = aggr(m)
    for X in (150, 200): C['4 lo24 ≥ 10 %% → фикс %d' % X] = ctx(10, fixed(X))
    C['4 lo24 ≥ 10 % → без касания 15 мин > 2 NATR'] = ctx(10, stale(15, 2))
    C['4 lo24 ≥ 5 % → фикс 200'] = ctx(5, fixed(200))
    return C
def report(C, fn, reentry=False):
    out = {}
    for k, f in C.items():
        res = (lib.run_re(T, f) if reentry else lib.run(T, f)); o = lib.summary(T, res); o['cuts'] = [(n, round(p, 2), round((t - next(r for r in T if r['n'] == n)['ent_ms']) / 60000, 1)) for n, p, t, c in res if c]
        out[k] = o
        a, b = o[1], o[2]
        print('%-44s | М1 Δ %+6.2f (спас %+5.2f, задел %+6.2f %s) | М2 Δ %+6.2f (спас %+5.2f, задел %+6.2f %s) | Σ %6.2f DD %5.2f' % (
            k, a['sum'] - a['base'], a['saved'], a['hurt'], a['hurt_n'], b['sum'] - b['base'], b['saved'], b['hurt'], b['hurt_n'], o[0]['sum'], o[0]['dd']))
    json.dump(out, open(lib.W + fn, 'w'), ensure_ascii=False, indent=0)
    return out
if __name__ == '__main__': report(r1(), 'r1.json')
