#!/usr/bin/env python3
"""TK-798: разбор каждой минусовой сделки R2 (638 = 549 TK-797 + 89 TK-795), P&L — с исправлением исполнения выходов TK-797 (side_exit_d; поправка входов отменена проверкой TK-797).
Вход — каталог с facts/*.jsonl (TK-797 + TK-798), fills797.json, fills798.json, feat/*.jsonl (tk798_feat.py).
  PYTHONUTF8=1 python tk798_losers.py <dir>   → <dir>/rows.json; печать — сводные таблицы
Классы (основной механизм — один на сделку, по порядку): S1 стоп без касания L · S2 стоп после касания · F минус только от исправления
исполнения (у движка ≥ 0) · D1 тейк лота 1, лот 2 вышел по L+20 · T прочие с тейками · R1 `rt`, валовый ≥ 0 (убыток = комиссия) ·
R2 `rt`, минус от лота 2 (лот 1 валовый ≥ 0) · R3 `rt`, лот 1 вошёл ниже порога L+20 · R4 `rt`, лот 1 вошёл выше L+20, выход выше входа.
Метки (несколько на сделку) — функция tags().
"""
import collections, glob, json, os, sys

D = sys.argv[1]
F = {}
for fp in sorted(glob.glob(os.path.join(D, 'facts', '*.jsonl'))):
    for x in open(fp, encoding='utf-8'):
        f = json.loads(x); F[f['id']] = f
FL = {}
for fp in ('fills797.json', 'fills798.json'):
    for t in json.load(open(os.path.join(D, fp)))['trades']: FL[t['id']] = t
G = {}
for fp in glob.glob(os.path.join(D, 'feat', '*.jsonl')):
    for x in open(fp, encoding='utf-8'):
        g = json.loads(x); G.setdefault(g['id'], {}).update(g)
FEAT = ('r5', 'r15', 'r60', 'r240', 'hi60_L', 'rng1m60', 'rng_last', 'rng_max5', 'natr30', 'pre_zone_min', 'pre_min_L',
        'v5', 'v60', 'sell5', 'tps60', 'btc15', 'btc60', 'btc240', 'hi1s', 'hi3s', 'hi10s', 'hi60s')


def per(f):
    w = f['win']
    return 'P1' if w in ('m01', 'm02', 'm03', 'm04', 'm05', 'm06', 'wa', 'wb') else ('P2' if w in ('wc', 'n1') else 'P3')


ids = sorted(F, key=lambda i: F[i]['entry_ms'])
prev, last_by_sym = {}, {}
for i in ids:
    prev[i] = last_by_sym.get(F[i]['sym']); last_by_sym[F[i]['sym']] = i


def cls(f):
    lots = f['lots']; l1 = lots[0]; l2 = lots[1] if len(lots) > 1 else None
    if f['kind'] == 'stop':
        return 'S1' if all(l.get('touch_s') is None for l in lots) else 'S2'
    if f['pnl'] >= 0: return 'F'
    if f['rule'].get('d1'): return 'D1'
    if f['takes'] > 0 or f['kind'] == 'trail': return 'T'
    if all(l['gross'] >= 0 for l in lots): return 'R1'
    if l2 and l1['gross'] >= 0 and l2['gross'] < 0: return 'R2'
    if l1['e_L'] < 20: return 'R3'
    return 'R4'


def tags(i):
    f = F[i]; fl = FL[i]; g = G.get(i, {})
    t = []
    sd = f.get('sigdist'); e1 = f['lots'][0]['e_L']
    if sd is not None and sd - e1 > 15: t.append('свип')
    if sd is not None and e1 > sd + 20: t.append('за зоной')
    if g.get('r5') is not None and g['r5'] <= -150: t.append('подход ≥ 1,5 % за 5 мин')
    p = prev[i]
    if p:
        pf = F[p]; dt = (f['entry_ms'] - pf['exit_ms']) / 3600_000
        same = abs(pf['L'] / f['L'] - 1) <= 0.005
        if pf['kind'] == 'stop' and dt <= 24 and same: t.append('после своего стопа')
        elif dt <= 1: t.append('перезаход ≤ 60 мин')
    if f['rule'].get('neigh_pierced'): t.append('проколотые соседи')
    if (g.get('pre_zone_min') or 0) > 0: t.append('зона до сигнала')
    if (f['rule'].get('min_from_pivot') or 0) >= 200: t.append('поздно в окне')
    if fl['late_rt']: t.append('rt не взведён')
    if fl['outside']: t.append('цена вне тиков')
    if f['rule'].get('d1'): t.append('D1')
    return t


ROWS = []
for i in ids:
    f = F[i]; fl = FL[i]; g = G.get(i, {})
    cor = f['pnl'] + fl['side_exit_d']     # только выход: вход движка уже по стороне продавца (проверка TK-797, eb9795893)
    lots = f['lots']
    r = {'id': i, 'per': per(f), 'sym': f['sym'][:-4] if f['sym'].endswith('USDT') else f['sym'], 'entry': f['entry'], 'kind': f['kind'], 'takes': f['takes'],
         'pnl': round(f['pnl'], 3), 'cor': round(cor, 3), 'side_d': fl['side_exit_d'], 'fees': f['fees'], 'gross': f['gross'],
         'e1': lots[0]['e_L'], 'e2': lots[1]['e_L'] if len(lots) > 1 else None, 'nl': len(lots),
         'sig': f.get('sigdist'), 'touch': lots[0].get('touch_s'), 'mae': lots[0].get('mae'), 'mfe': lots[0].get('mfe'),
         'mfp': f['rule'].get('min_from_pivot'), 'mfs': f['rule'].get('min_from_set'), 'age': f['rule'].get('age_d'), 'nmem': f['rule'].get('n_mem'),
         'neigh': f['rule'].get('neigh'), 'neighp': f['rule'].get('neigh_pierced'), 'hour': int(f['entry'][11:13]),
         'p60lo': (f.get('post') or {}).get('post60_lo_L'), 'p60hi': (f.get('post') or {}).get('post60_hi_L'),
         'l1g': lots[0]['gross'], 'l2g': lots[1]['gross'] if len(lots) > 1 else None,
         'l1n': lots[0]['net'], 'l2n': lots[1]['net'] if len(lots) > 1 else None,
         'x1': lots[0]['exits'][-1][2] if lots[0]['exits'] else None, 'x2': lots[1]['exits'][-1][2] if len(lots) > 1 and lots[1]['exits'] else None,
         'hold': f['hold_s'], 'late_rt': fl['late_rt'], 'outside': fl['outside'], 'wi': f.get('whatif'), 'd1': f['rule'].get('d1'),
         'exits1': lots[0]['exits'], 'exits2': lots[1]['exits'] if len(lots) > 1 else None}
    for k in FEAT: r[k] = g.get(k)
    p = prev[i]
    r['prev_h'] = round((f['entry_ms'] - F[p]['exit_ms']) / 3600_000, 2) if p else None
    r['prev_kind'] = F[p]['kind'] if p else None
    r['prev_id'] = p
    r['conc30'] = sum(1 for j in ids if 0 < f['entry_ms'] - F[j]['entry_ms'] <= 1800_000)
    r['tags'] = tags(i)
    if cor < 0: r['cls'] = cls(f)
    ROWS.append(r)
json.dump(ROWS, open(os.path.join(D, 'rows.json'), 'w', encoding='utf-8'), ensure_ascii=False)


def fm(x): return '%+.2f' % x


L_ = [r for r in ROWS if r['cor'] < 0]
print('всего', len(ROWS), fm(sum(r['cor'] for r in ROWS)), 'движок', fm(sum(r['pnl'] for r in ROWS)), '| минусовых', len(L_), fm(sum(r['cor'] for r in L_)))
for pp in ('P1', 'P2', 'P3'):
    a = [r for r in ROWS if r['per'] == pp]; b = [r for r in a if r['cor'] < 0]
    print(pp, len(a), fm(sum(r['cor'] for r in a)), len(b), fm(sum(r['cor'] for r in b)))
print('\nКЛАССЫ')
C = collections.defaultdict(list)
for r in L_: C[r['cls']].append(r)
for k in ('S1', 'S2', 'F', 'D1', 'T', 'R1', 'R2', 'R3', 'R4'):
    a = C.get(k, [])
    if not a: continue
    print(k, len(a), fm(sum(r['cor'] for r in a)), 'движок', fm(sum(r['pnl'] for r in a)), 'комиссия', fm(sum(r['fees'] for r in a)),
          'P1/P2/P3', [len([r for r in a if r['per'] == p]) for p in ('P1', 'P2', 'P3')])
print('\nМЕТКИ: минусовые | плюсовые | все (ср. на сделку)')
T_ = collections.defaultdict(list)
for r in ROWS:
    for t in r['tags']: T_[t].append(r)
for t in sorted(T_, key=lambda t: sum(r['cor'] for r in T_[t])):
    a = [r for r in T_[t] if r['cor'] < 0]; w = [r for r in T_[t] if r['cor'] >= 0]; allr = T_[t]
    print('%-22s %3d %8s | %3d %8s | %3d %8s ср %+.3f' % (t, len(a), fm(sum(r['cor'] for r in a)), len(w), fm(sum(r['cor'] for r in w)),
                                                       len(allr), fm(sum(r['cor'] for r in allr)), sum(r['cor'] for r in allr) / len(allr)))

# ── стопы против трейл-победителей: что видно ДО входа (описательно; найдено на этих данных)
import random  # noqa: E402
PRE = ('e1', 'sig', 'hi1s', 'hi3s', 'hi10s', 'hi60s', 'r5', 'r15', 'r60', 'r240', 'hi60_L', 'rng1m60', 'rng_last', 'rng_max5', 'natr30', 'pre_zone_min', 'pre_min_L', 'v5', 'v60',
       'sell5', 'tps60', 'btc15', 'btc60', 'btc240', 'mfp', 'mfs', 'age', 'nmem', 'neigh', 'neighp', 'hour', 'conc30', 'prev_h')
ST = [r for r in ROWS if r['kind'] == 'stop']
TW = [r for r in ROWS if r['kind'] == 'trail' and r['cor'] > 0]
RT = [r for r in ROWS if r['kind'] == 'rt']


def q(a, p):
    a = sorted(a); return a[min(len(a) - 1, int(p * (len(a) - 1) + 0.5))] if a else None


def auc(a, b):
    """P(стоп > трейл) + ½ P(=)"""
    if not a or not b: return None
    s = 0.0
    for x in a:
        for y in b: s += 1 if x > y else (0.5 if x == y else 0)
    return s / len(a) / len(b)


def vals(rs, k):
    v = [r[k] for r in rs if r[k] is not None]
    if k == 'prev_h': v = [r[k] if r[k] is not None else 999 for r in rs]
    return v


print('\nСТОПЫ %d (%s) против ТРЕЙЛ-ПОБЕДИТЕЛЕЙ %d (%s); rt %d' % (len(ST), fm(sum(r['cor'] for r in ST)), len(TW), fm(sum(r['cor'] for r in TW)), len(RT)))
out = {}
for k in PRE:
    a, b, c = vals(ST, k), vals(TW, k), vals(RT, k)
    A = auc(a, b)
    out[k] = A
    print('%-13s стоп %7.1f [%6.1f %6.1f %6.1f] | трейл %7.1f [%6.1f %6.1f %6.1f] | rt %7.1f | AUC %.2f' % (
        k, sum(a) / len(a), q(a, .25), q(a, .5), q(a, .75), sum(b) / len(b), q(b, .25), q(b, .5), q(b, .75), sum(c) / len(c), A))
# перестановочный ноль: максимум |AUC − 0,5| по всем признакам при перемешанных метках
random.seed(798)
pool = ST + TW; ns = len(ST); mx = []
obs = max(abs(v - 0.5) for v in out.values())
for _ in range(300):
    random.shuffle(pool)
    a_, b_ = pool[:ns], pool[ns:]
    mx.append(max(abs(auc(vals(a_, k), vals(b_, k)) - 0.5) for k in PRE))
mx.sort()
print('признаков %d; наибольшее |AUC−0,5| = %.3f; ноль перестановок (300): p50 %.3f p95 %.3f; доля ноля ≥ набл. %.3f' % (
    len(PRE), obs, mx[150], mx[284], sum(1 for x in mx if x >= obs) / len(mx)))
json.dump({'auc': out, 'null_p50': mx[150], 'null_p95': mx[284], 'obs': obs}, open(os.path.join(D, 'auc.json'), 'w'))

# стопы против всех остальных
OT = [r for r in ROWS if r['kind'] != 'stop']
out2 = {k: auc(vals(ST, k), vals(OT, k)) for k in PRE}
pool = ST + OT; mx2 = []
for _ in range(300):
    random.shuffle(pool)
    mx2.append(max(abs(auc(vals(pool[:ns], k), vals(pool[ns:], k)) - 0.5) for k in PRE))
mx2.sort(); obs2 = max(abs(v - 0.5) for v in out2.values())
print('стопы против всех %d: наибольшее |AUC−0,5| = %.3f (%s); ноль p95 %.3f; доля ноля ≥ набл. %.3f' % (
    len(OT), obs2, max(out2, key=lambda k: abs(out2[k] - 0.5)), mx2[284], sum(1 for x in mx2 if x >= obs2) / len(mx2)))
print({k: round(v, 2) for k, v in out2.items()})


def bucket(name, key, edges):
    print('\n' + name)
    for lo, hi in zip(edges, edges[1:]):
        a = [r for r in ROWS if r[key] is not None and lo <= r[key] < hi]
        if a: print('  %s…%s: %d сд. %s, ср %+.3f, стопов %d, минусовых %d' % (lo, hi, len(a), fm(sum(r['cor'] for r in a)), sum(r['cor'] for r in a) / len(a),
                                                                         sum(r['kind'] == 'stop' for r in a), sum(r['cor'] < 0 for r in a)))


bucket('e1 (все 638)', 'e1', [-99, 10, 20, 26.3, 30, 45, 999])
bucket('hi3s — максимум цены за 3 с до сигнала (все 638)', 'hi3s', [-99, 40, 60, 100, 200, 400, 1e9])
bucket('r5 (все 638)', 'r5', [-1e9, -600, -400, -250, -150, -75, 1e9])

# ── по каждой минусовой: механизм, вердикт, «дурацкая»
NAME = {'S1': 'стоп без касания L', 'S2': 'стоп: лот 2 вошёл после касания, rt не взведён', 'F': 'плюс только по исполнению движка',
        'D1': 'D1: лот 2 вышел по L+20 после тейка лота 1', 'T': 'с тейками, минус', 'R1': 'rt, убыток = комиссия',
        'R2': 'rt, минус от лота 2 (e2 у L, порог L+20)', 'R3': 'rt, лот 1 вошёл ниже порога L+20', 'R4': 'rt, выход выше входа (проскальзывание возврата)'}


def verdict(r):
    if r['cls'] in ('F', 'S2', 'D1') or 'цена вне тиков' in r['tags'] or any(x[4] >= 0.3 for x in r['late_rt']): v = 'движок'
    elif 'за зоной' in r['tags']: v = 'правило не взяло бы'
    elif r['cls'] in ('R1', 'R2', 'R3'): v = 'по построению'
    else: v = 'рынок'
    return v


def why(r):
    c = r['cls']; e1, e2, x1 = r['e1'], r['e2'], r['x1']
    if c == 'S1':
        return 'без касания: ближе всего L%+.0f, стоп через %.0f мин, p60 L%+.0f…L%+.0f' % (e1 - (r['mfe'] or 0), r['hold'] / 60, r['p60lo'] or 0, r['p60hi'] or 0)
    if c == 'S2':
        return 'лот 1 rt L%+.0f; лот 2 (e2 L%+.0f) вошёл после касания — стоп' % (x1, e2)
    if c == 'F':
        return 'движок %+.2f, исполнение по своей стороне %+.2f' % (r['pnl'], r['side_d'])
    if c == 'D1':
        return 'лот 1 тейк → L%+.0f; лот 2 (e2 L%+.0f) вышел L%+.0f' % (x1, e2 or 0, r['x2'] or 0)
    if c == 'R1':
        return 'e1 L%+.0f → rt L%+.0f: валовый %+.2f < комиссии %.2f' % (e1, x1, r['gross'], r['fees'])
    if c == 'R2':
        return 'лот 1 e1 L%+.0f → L%+.0f %+.2f; лот 2 e2 L%+.0f → L%+.0f %+.2f' % (e1, x1, r['l1n'], e2, r['x2'], r['l2n'])
    if c == 'R3':
        return 'сигнал L%+.0f, вход L%+.0f (ниже порога) → rt L%+.0f' % (r['sig'] or 0, e1, x1)
    if c == 'R4':
        return 'вход L%+.0f → rt L%+.0f (выше входа)' % (e1, x1)
    return 'тейков %d, e1 L%+.0f, последний выход лота 1 L%+.0f' % (r['takes'], e1, x1 or 0)


DUMB = []
for r in ROWS:
    w = []
    if 'за зоной' in r['tags']: w.append('вход за зоной: сигнал L%+.0f, вход L%+.0f' % (r['sig'] or 0, r['e1']))
    if 'цена вне тиков' in r['tags'] or r['id'] == 'm06-005': w.append('цена исполнения вне тиков')
    if any(x[3] is None and x[2] < 0 for x in r['late_rt']): w.append('лот вошёл после касания, rt не взведён')
    if r['r5'] is not None and r['r5'] <= -600: w.append('пролив: %.0f bps за 5 мин до сигнала (порог найден на этих данных)' % r['r5'])
    if r['pnl'] >= 0 > r['cor']: w.append('плюс только по исполнению движка (%+.2f → %+.2f)' % (r['pnl'], r['cor']))
    if w: DUMB.append((r, w))


def wcsv(path, head, rows):
    with open(path, 'w', encoding='utf-8') as fo:
        fo.write(';'.join(head) + chr(10))
        for row in rows: fo.write(';'.join(str(x).replace(';', ',') for x in row) + chr(10))


def dc(x): return ('%.2f' % x).replace('.', ',')


dm = {r['id']: w for r, w in DUMB}
wcsv(os.path.join(D, 'losers.csv'), ['id', 'монета', 'вход', 'вид', 'P&L движка $', 'P&L испр. $', '% маржи', 'класс', 'механизм', 'вердикт', 'метки', 'дурацкая'],
     [[r['id'], r['sym'], r['entry'][:16], r['kind'], dc(r['pnl']), dc(r['cor']), dc(r['cor'] / 2.5), r['cls'] + ' ' + NAME[r['cls']], why(r), verdict(r),
       ', '.join(r['tags']) or '—', '; '.join(dm.get(r['id'], [])).replace(';', ' /') or '—'] for r in sorted(L_, key=lambda r: r['cor'])])
wcsv(os.path.join(D, 'dumb.csv'), ['id', 'монета', 'вход', 'вид', 'P&L движка $', 'P&L испр. $', 'почему'],
     [[r['id'], r['sym'], r['entry'][:16], r['kind'], dc(r['pnl']), dc(r['cor']), ' / '.join(w)] for r, w in sorted(DUMB, key=lambda x: x[0]['cor'])])
V = collections.defaultdict(list)
for r in L_: V[verdict(r)].append(r)
print('\nВЕРДИКТЫ минусовых:', {k: (len(a), round(sum(r['cor'] for r in a), 2)) for k, a in V.items()})
for k in ('S1', 'S2', 'F', 'D1', 'T', 'R1', 'R2', 'R3', 'R4'):
    vv = collections.Counter(verdict(r) for r in C.get(k, []))
    print(' ', k, dict(vv))
print('ДУРАЦКИЕ:', len(DUMB), fm(sum(r['cor'] for r, _ in DUMB)), 'из них минусовых', sum(1 for r, _ in DUMB if r['cor'] < 0), fm(sum(r['cor'] for r, _ in DUMB if r['cor'] < 0)))
cc = collections.Counter(w.split(':')[0].split(' (')[0] for _, ws in DUMB for w in ws)
for k, n in cc.items():
    a = [r for r, ws in DUMB if any(w.startswith(k) for w in ws)]
    print('  ', k, n, fm(sum(r['cor'] for r in a)))
