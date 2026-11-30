"""TK-786: общий загрузчик — сделки (rows.json TK-780) + бары (bars.json) и what-if выхода."""
import json, datetime as dt
SRC = r'C:/Users/Георгий/.bb/thread-storage/thr_ty6ae9r46y/tr0221-p4/rows.json'
W = r'C:/Users/Георгий/.bb/thread-storage/thr_ui6sujxii4/tk786/'
FEE = 3.15e-4          # тейкер 3,5 bps −10 % (движок breakout, cli.rs)
def ms_of(s, ref_ms):
    if not s: return None
    d = dt.datetime.strptime('2026.' + s, '%Y.%d.%m %H:%M:%S').replace(tzinfo=dt.timezone(dt.timedelta(hours=4)))
    return int(d.timestamp() * 1000)
def load():
    R = json.load(open(SRC, encoding='utf-8')); Bz = {b['n']: b for b in json.load(open(W + 'bars.json'))}
    T = []
    for r in R:
        b = Bz[r['n']]; r = dict(r)
        r['ft_ms'] = ms_of(r['first_take'], r['ent_ms']); r['touch_ms'] = ms_of(r['touch'], r['ent_ms'])
        r['end_ms'] = min(r['ft_ms'] or r['ext_ms'], r['ext_ms'])
        r['s1'] = b['s1']; r['m1'] = b['m1']; r['month'] = 1 if r['ent_ms'] < ms_of('25.10 00:00:00', 0) else 2
        lots = []
        for k, v in r['lots'].items():
            ex = [x for x in r['xfill'] if x[4] == k]
            lots.append({'ms': v[0], 'e': v[1], 'size': v[2], 'x_ms': ms_of(ex[-1][0], 0) if ex else None, 'x_px': ex[-1][1] if ex else None})
        r['L_lots'] = lots
        T.append(r)
    return T
def lot_pnl(l, px):
    return l['size'] * (l['e'] - px) / l['e'] - l['size'] * FEE - l['size'] * px / l['e'] * FEE
def cut(r, t_ms, px):
    """Выход всей открытой позиции в t_ms по px (до первого тейка). Части, вышедшие раньше (rt/стоп без тейка), — как в прогоне; не вошедшие — 0."""
    s = 0.0
    for l in r['L_lots']:
        if l['ms'] > t_ms: continue
        if l['x_ms'] is not None and l['x_ms'] < t_ms: s += lot_pnl(l, l['x_px'])
        else: s += lot_pnl(l, px)
    return s
def run(T, trig):
    """trig(r) -> None | (t_ms, fill_px). Возврат: список (n, pnl_new, exit_ms, cut?)."""
    out = []
    for r in T:
        h = trig(r)
        if h is None or h[0] >= r['end_ms']: out.append((r['n'], r['pnl'], r['ext_ms'], False))
        else: out.append((r['n'], cut(r, h[0], h[1]), h[0], True))
    return out
def dd(seq):
    eq = pk = m = 0.0
    for _, p in sorted(seq): eq += p; pk = max(pk, eq); m = max(m, pk - eq)
    return m
def summary(T, res):
    by = {r['n']: r for r in T}; o = {}
    for mo in (0, 1, 2):
        rs = [x for x in res if mo == 0 or by[x[0]]['month'] == mo]
        cutl = [x for x in rs if x[3]]
        saved = sum(x[1] - by[x[0]]['pnl'] for x in cutl if by[x[0]]['pnl'] < 0)
        hurt = sum(x[1] - by[x[0]]['pnl'] for x in cutl if by[x[0]]['pnl'] >= 0)
        o[mo] = {'cut': len(cutl), 'saved': round(saved, 2), 'hurt': round(hurt, 2), 'sum': round(sum(x[1] for x in rs), 2),
                 'base': round(sum(by[x[0]]['pnl'] for x in rs), 2), 'dd': round(dd([(x[2], x[1]) for x in rs]), 2),
                 'dd_base': round(dd([(by[x[0]]['ext_ms'], by[x[0]]['pnl']) for x in rs]), 2),
                 'hurt_n': [x[0] for x in cutl if by[x[0]]['pnl'] >= 0], 'saved_n': [x[0] for x in cutl if by[x[0]]['pnl'] < 0]}
    return o
def hold(r):
    """1-с бары удержания [ent, end) и бар-следующий (для цены исполнения)."""
    s = r['s1']; e0 = r['ent_ms'] // 1000; e1 = r['end_ms'] // 1000
    i0 = next((i for i, b in enumerate(s) if b[0] >= e0), len(s))
    return s, i0, e1
def fire(r, i):
    """Решение на закрытии 1-с бара i → исполнение по открытию следующего бара."""
    s = r['s1']; j = min(i + 1, len(s) - 1)
    return ((s[i][0] + 1) * 1000, s[j][1] / 1e8)
def fixed(X):
    def f(r):
        s, i0, e1 = hold(r); lim = r['e1'] * 1e8 * (1 + X / 1e4)
        for i in range(i0, len(s)):
            if s[i][0] >= e1: return None
            if s[i][2] >= lim: return fire(r, i)
    return f
def run_re(T, trig):
    """Как run, но после выхода по триггеру заявка на перезаход остаётся по цене входа каждой закрытой части: если цена вернулась к ней до конца
    исходной сделки — часть снова в позиции и дальше идёт путь прогона (её доля исходного P&L), минус убыток выхода и комиссии выхода и перезахода (тейкер, с запасом)."""
    out = []
    for r in T:
        h = trig(r)
        if h is None or h[0] >= r['end_ms']: out.append((r['n'], r['pnl'], r['ext_ms'], False)); continue
        t, F = h; s = r['s1']; tot = 0.0; back_all = True; last = t
        for l in r['L_lots']:
            share = r['pnl'] * l['size'] / r['notional']
            if l['ms'] > t: tot += share; continue                       # не вошла к выходу — как в прогоне
            if l['x_ms'] is not None and l['x_ms'] < t: tot += lot_pnl(l, l['x_px']); continue
            e8 = l['e'] * 1e8
            rb = next((b for b in s if b[0] * 1000 >= t and b[0] * 1000 < r['ext_ms'] and b[3] <= e8), None)
            loss = l['size'] * (l['e'] - F) / l['e'] - l['size'] * F / l['e'] * FEE
            if rb is None: tot += loss - l['size'] * FEE; back_all = False
            else: tot += share + loss - l['size'] * FEE
        out.append((r['n'], tot, r['ext_ms'] if back_all else t, True))
    return out
