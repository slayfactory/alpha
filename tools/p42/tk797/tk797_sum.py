#!/usr/bin/env python3
"""TK-797 этап В: свод по фактам (facts/<окно>.jsonl) — по месяцам, концентрация прибыли, стопы, отходы от правил, рычаги D1 / rf / стоп.
  python tk797_sum.py <каталог facts> > sum.json"""
import collections, glob, json, os, sys

M = 250.0
d = sys.argv[1]
F = []
for p in sorted(glob.glob(os.path.join(d, '*.jsonl'))):
    F += [json.loads(l) for l in open(p, encoding='utf-8')]
F.sort(key=lambda f: f.get('entry_ms', 0))
import datetime
for f in F: f['day'] = datetime.datetime.fromtimestamp(f['entry_ms'] / 1000, datetime.timezone.utc).strftime('%Y-%m-%d')   # сутки входа UTC, как tk793_oos
oos = [f for f in F if f['win'] != 'n2']
n2 = [f for f in F if f['win'] == 'n2']


def r2(x): return round(x, 2)


def block(T):
    s = sum(f['pnl'] for f in T)
    pos = sorted([f for f in T if f['pnl'] > 0], key=lambda f: -f['pnl'])
    top10 = sorted(T, key=lambda f: -f['pnl'])[:10]
    coins = collections.defaultdict(float)
    for f in T: coins[f['sym']] += f['pnl']
    tc = sorted(coins.items(), key=lambda x: -x[1])
    st = [f for f in T if f['kind'] == 'stop']
    kinds = collections.Counter(f['kind'] for f in T)
    ksum = collections.defaultdict(float)
    for f in T: ksum[f['kind']] += f['pnl']
    return {'n': len(T), 'sum': r2(s), 'pct': r2(s / M * 100), 'wins': len(pos), 'loss_sum': r2(sum(f['pnl'] for f in T if f['pnl'] < 0)),
            'fees': r2(sum(f['fees'] for f in T)), 'gross': r2(sum(f['gross'] for f in T)),
            'kinds': dict(kinds), 'kind_sum': {k: r2(v) for k, v in ksum.items()},
            'stops': [len(st), r2(sum(f['pnl'] for f in st))],
            'top10_sum': r2(sum(f['pnl'] for f in top10)), 'top10_share': r2(sum(f['pnl'] for f in top10) / s * 100) if s else None,
            'top10': [[f['id'], f['sym'][:-4], f['entry'][:10], f['kind'], r2(f['pnl'])] for f in top10],
            'top5_coins': [[c[:-4], r2(v)] for c, v in tc[:5]], 'bottom3_coins': [[c[:-4], r2(v)] for c, v in tc[-3:]],
            'n_coins': len(coins)}


def levers(T):
    out = {}
    for k in ('rf10', 'rf0', 'd1', 'd1_rf10', 'stop35', 'stop30', 'stop20'):
        clean = dirty = 0.0; n = nd = 0; up = dn = 0
        for f in T:
            w = (f.get('whatif') or {}).get(k)
            if not w: continue
            if abs(f.get('sim_err', 0)) > 0.05: nd += 1; continue        # симулятор не повторил факт — не считаю
            if w[1] > 0: dirty += w[0]; nd += 1; continue                # незакрытые лоты — не считаю
            if w[0] != 0:
                n += 1; clean += w[0]; up += w[0] > 0; dn += w[0] < 0
        out[k] = {'sum': r2(clean), 'pct': r2(clean / M * 100), 'n': n, 'up': up, 'down': dn, 'excluded': nd}
    return out


def rules(T):
    R = collections.Counter(); D1 = []
    rt_bad = []
    for f in T:
        if 'err' in f: R['err'] += 1; continue
        u = f['rule']
        for k in ('main_pierced', 'inner_pierced', 'zakol'):
            if u[k]: R[k] += 1
        if not u['mem_mine']: R['mem_not_mine'] += 1
        if u['min_from_pivot'] > 240 or u['min_from_pivot'] < 0: R['window_out'] += 1
        if u['neigh_pierced']: R['neigh_pierced'] += 1
        bad = [x for x in u['rt_dms'] if x is None or abs(x) > 5]
        if bad: rt_bad.append([f['id'], f['sym'][:-4], bad, r2(f['pnl'])])
        if u['d1']: D1.append([f['id'], f['sym'][:-4], r2(f['pnl']), (f.get('whatif') or {}).get('d1')])
    return {'flags': dict(R), 'rt_lots': sum(f['rule']['rt_lots'] for f in T if 'rule' in f), 'rt_bad': rt_bad, 'd1': D1,
            'sim_err_n': sum(1 for f in T if abs(f.get('sim_err', 0) or 0) > 0.05), 'tick_miss': [f['id'] for f in T if f.get('miss') or f.get('tick_n', 1) == 0]}


def equity(T):
    days = collections.defaultdict(float)
    for f in T: days[f['day']] += f['pnl']
    acc = M; flat = 0.0
    for dd in sorted(days):
        acc *= 1 + days[dd] / M; flat += days[dd]
    return {'compound_pct': r2((acc / M - 1) * 100), 'flat_pct': r2(flat / M * 100)}


res = {'all': block(oos), 'eq': equity(oos), 'months': {}, 'n2': block(n2), 'levers': levers(oos), 'levers_losers': levers([f for f in oos if f['pnl'] < 0]),
       'levers_n2': levers(n2), 'rules': rules(oos), 'rules_n2': rules(n2)}
for m in sorted({f['day'][:7] for f in oos}):
    T = [f for f in oos if f['day'][:7] == m]
    b = block(T); b['levers'] = levers(T); b['eq'] = equity(T)
    res['months'][m] = b
json.dump(res, sys.stdout, ensure_ascii=False, indent=1)
