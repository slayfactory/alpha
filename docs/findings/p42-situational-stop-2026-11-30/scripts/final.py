"""TK-786: итоговые числа (Δ по месяцам, Σ, DD, дни под водой) для выбранных строк и картинки."""
import json, datetime as dt
import lib, cands
from cands import T, fixed, struct, stale, aggr, ctx
from cands2 import speed
from cands4 import speedc
by = {r['n']: r for r in T}
def uw(seq):
    """Самый долгий период без нового максимума кривой закрытий, сутки (GMT+4), и доля времени под водой."""
    seq = sorted(seq); eq = 0; pk = 0; pk_t = seq[0][0]; longest = 0
    for t, p in seq:
        eq += p
        if eq >= pk - 1e-9: longest = max(longest, t - pk_t); pk = eq; pk_t = t
    longest = max(longest, seq[-1][0] - pk_t)
    return round(longest / 86400000, 1)
rows = {'база (стоп 4 %)': None, 'фикс 200': fixed(200), 'структура H15 tick': struct(15, 'tick'), 'без касания 15 мин > 2 NATR': stale(15, 2),
        'агрессия ×5': aggr(5), '> 3 NATR за 5 мин (без контекста)': speed(3, 5),
        'lo24 ≥ 10 → закрытие 1 с > 3 NATR за 10 мин': ctx(10, speedc(3, 10)), 'lo24 ≥ 10 → без касания 15 мин > 2 NATR': ctx(10, stale(15, 2))}
out = {}
for k, f in rows.items():
    res = lib.run(T, f if f else (lambda r: None)); o = lib.summary(T, res)
    for m in (0, 1, 2):
        rs = [x for x in res if m == 0 or by[x[0]]['month'] == m]
        o[m]['uw'] = uw([(x[2], x[1]) for x in rs])
    out[k] = o
    print(k, {m: (o[m]['sum'], round(o[m]['sum'] - o[m]['base'], 2), o[m]['dd'], o[m]['uw'], o[m]['hurt_n'], o[m]['saved_n']) for m in (0, 1, 2)})
# фильтр входа для сравнения: не входить при lo24 ≥ 10
res = [(r['n'], 0.0 if r['f']['lo24'] >= 10 else r['pnl'], r['ext_ms'], r['f']['lo24'] >= 10) for r in T]
o = lib.summary(T, res)
for m in (0, 1, 2): o[m]['uw'] = uw([(x[2], x[1]) for x in res if m == 0 or by[x[0]]['month'] == m])
out['фильтр входа lo24 ≥ 10'] = o
print('filter', {m: (o[m]['sum'], o[m]['dd'], o[m]['uw']) for m in (0, 1, 2)})
json.dump(out, open(lib.W + 'final.json', 'w'), ensure_ascii=False, indent=0)
