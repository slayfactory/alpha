#!/usr/bin/env python3
"""TK-797 этап В: свод ответов частей (docs/findings/p42-r2-trades-audit/*.csv) — нужна ли сделка, ошибки движка, «тянуть дальше», издержки.
  python tk797_parts.py <каталог csv>"""
import collections, csv, glob, json, os, re, sys

d = sys.argv[1]
rows = []
for p in sorted(glob.glob(os.path.join(d, '*.csv'))):
    rows += list(csv.DictReader(open(p, encoding='utf-8-sig'), delimiter=';'))
num = lambda s: float(s.replace('−', '-').replace(',', '.'))
money = re.compile(r'([+−-]?\d+(?:,\d+)?)\s*\$')


def first_money(s):
    m = money.search(s)
    return num(m.group(1)) if m else None


out = {'n': len(rows), 'ids_dup': [k for k, v in collections.Counter(r['id'] for r in rows).items() if v > 1]}
need = collections.defaultdict(lambda: [0, 0.0, []])
for r in rows:
    a = r['нужна ли сделка'].strip()
    k = 'нет' if a.startswith('нет') else 'спорно' if 'спорно' in a else 'да' if a.startswith('да') else 'прочее'
    need[k][0] += 1; need[k][1] += num(r['P&L $'])
    if k != 'да': need[k][2].append([r['id'], r['монета'], r['P&L $'], a])
out['need'] = {k: [v[0], round(v[1], 2), v[2]] for k, v in need.items()}
eng = collections.defaultdict(list)
for r in rows:
    a = r['ошибка движка'].strip()
    if a.lower().startswith('нет') or not a: continue
    k = 'D1' if 'D1' in a else 'вход за зоной' if 'за зоной' in a else 'стоп' if 'стоп' in a else 'rt' if 'rt' in a else 'прочее'
    eng[k].append([r['id'], r['монета'], r['P&L $'], a])
out['engine'] = {k: {'n': len(v), 'sum_est': round(sum(first_money(x[3]) or 0 for x in v), 2), 'list': v} for k, v in eng.items()}
fur = collections.defaultdict(lambda: [0, 0.0])
for r in rows:
    a = r['тянуть прибыль дальше'].strip()
    if not a.startswith('да'): fur['нет'][0] += 1; continue
    k = r['вид'] + (' риск' if 'риск' in a else '')
    fur[k][0] += 1; fur[k][1] += first_money(a) or 0
out['further'] = {k: [v[0], round(v[1], 2)] for k, v in fur.items()}
cost = collections.defaultdict(lambda: [0, 0.0])
for r in rows:
    a = r['снизить издержки'].strip()
    k = ('D1' if 'D1' in a else 'rf0' if 'rf0' in a else 'rf10' if 'rf10' in a else 'стоп' if 'стоп' in a else 'комиссия' if 'комисси' in a else 'нет' if a.startswith('нет') else 'прочее')
    cost[k][0] += 1; cost[k][1] += (first_money(a) or 0) if k not in ('комиссия', 'нет') else 0
out['costs'] = {k: [v[0], round(v[1], 2)] for k, v in cost.items()}
json.dump(out, sys.stdout, ensure_ascii=False, indent=1)
