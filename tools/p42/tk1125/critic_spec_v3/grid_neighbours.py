import sys, csv, gzip, collections
import numpy as np
R = sys.argv[1]
def rd(p):
    op = gzip.open if p.endswith('.gz') else open
    with op(R + '/' + p, 'rt', encoding='utf-8', newline='') as f:
        return list(csv.DictReader(f))
cs = rd('r2-depth-window-gate/cells-summary-final.csv')
f = lambda r, k: float(r[k]) if r[k] not in ('', 'nan') else float('nan')
print('kinds', collections.Counter((r['clock'], r['kind']) for r in cs))
print('--- runs and refs: cell | fills | dd | ddexUAI | exUAI% | ex6% | n>20 | dd_lower/higher | UAI% | out30')
for r in cs:
    if r['kind'] != 'flag': print(r['cell'], '|', r['trades'], '|', round(f(r,'largest_dd_pct'),1), r['largest_dd_coin'][:-4], '|', round(f(r,'largest_dd_exUAI_pct'),1), '|', round(f(r,'exUAI_pct_of_base'),1), '|', round(f(r,'ex6_pct_of_base'),1), '|', r['n_dd_over_20'], '|', r['dd_lower_coins'], '/', r['dd_higher_coins'], '|', round(f(r,'UAI_pct'),1), '|', r['out_above_30'], '/', r['out_below_30'])
g = [r for r in cs if r['clock'] == 'grid' and r['kind'] == 'flag']
print('grid flags', len(g), 'gates', sorted({r['gate'] for r in g}), 'floors', sorted({r['floor'] for r in g}), 'W', sorted({r['W'] for r in g}))
print('--- neighbours of the best cell (grid flags): W60 f2 x gate, then W x f2 a0.33@5/30, then W60 x floor a0.33@5/30')
def show(rows):
    for r in rows: print('  ', r['cell'], '| fills', r['trades'], '| dd', round(f(r,'largest_dd_pct'),1), r['largest_dd_coin'][:-4], '| exUAI dd', round(f(r,'largest_dd_exUAI_pct'),1), '| money', round(f(r,'exUAI_pct_of_base'),1), '| ex6', round(f(r,'ex6_pct_of_base'),1), '| UAI', round(f(r,'UAI_pct'),1), '| ddlo/hi', r['dd_lower_coins'], '/', r['dd_higher_coins'])
best_gate = [r['gate'] for r in g if r['cell'].startswith('grid W60 f2 a0.33@5/30')][0]
show([r for r in g if r['W'] == '60' and r['floor'] in ('2', '2.0', 'f2', '2%') ] or [r for r in g if r['cell'].startswith('grid W60 f2')])
show([r for r in g if r['gate'] == best_gate and r['cell'].split()[2] == 'f2'])
show([r for r in g if r['gate'] == best_gate and r['cell'].split()[1] == 'W60'])
# how many gate cells cut UAI
for gate in sorted({r['gate'] for r in g}):
    rows = [r for r in g if r['gate'] == gate]
    print('gate', gate, 'cells', len(rows), 'UAI month > -15 %:', sum(f(r,'UAI_pct') > -15 for r in rows), 'largest dd<=21:', sum(f(r,'largest_dd_pct') <= 21 for r in rows), 'exUAI dd < 20.6 (below E1 phase range):', sum(f(r,'largest_dd_exUAI_pct') < 20.6 for r in rows), 'money>=90:', sum(f(r,'exUAI_pct_of_base') >= 90 for r in rows), 'ex6>=90:', sum(f(r,'ex6_pct_of_base') >= 90 for r in rows))
ok = [r for r in g if f(r,'exUAI_pct_of_base') >= 90]
dd = np.array([f(r,'largest_dd_pct') for r in ok]); ex = np.array([f(r,'largest_dd_exUAI_pct') for r in ok])
print('grid flags >=90 % money:', len(ok), 'largest dd min/p10/p50', np.round(np.percentile(dd, [0, 10, 50]), 1), 'exUAI dd min/p10/p50/max', np.round(np.percentile(ex, [0, 10, 50, 100]), 1), 'cells with exUAI dd below 20.6:', int((ex < 20.6).sum()), 'both >=90 and ex6>=90:', sum(f(r,'ex6_pct_of_base') >= 90 for r in ok))
# R3 gate cell vs R2 base per coin
r2 = {r['coin']: r for r in rd('r2-depth-window-gate/best-cell-per-coin.csv')}
r3 = {r['coin']: r for r in rd('r3-cap-reentry/per-coin-all-cells.csv.gz') if r['cell'] == 'gate0.33-capnone-reoff'}
base = {r['coin']: r for r in rd('e1-exit-grid/base-per-coin.csv')}
s = sorted(((float(r['max_dd_pct']), c[:-4]) for c, r in r3.items()), reverse=True)
print('R0/R3 gate cell coins', len(r3), 'top6 dd', [(round(v,1), c) for v, c in s[:6]], 'n>10', sum(v > 10 for v, _ in s), 'sum top5', round(sum(v for v, _ in s[:5]), 1))
al = sorted(set(r2) | set(r3))
lo = sum(float(r2[c]['max_dd_pct']) if c in r2 else 0 for c in al); 
l = sum((float(r2[c]['max_dd_pct']) if c in r2 else 0) < (float(r3[c]['max_dd_pct']) if c in r3 else 0) - 1e-9 for c in al); h = sum((float(r2[c]['max_dd_pct']) if c in r2 else 0) > (float(r3[c]['max_dd_pct']) if c in r3 else 0) + 1e-9 for c in al)
print('R2 base dd vs R0 gate cell: lower on', l, 'higher on', h, 'coins of', len(al))
g30 = [c for c in base if float(base[c]['trades']) >= 30]
print('ge30: R2 dd lower', sum(float(r2[c]['max_dd_pct']) < float(r3[c]['max_dd_pct']) for c in g30 if c in r2 and c in r3), 'higher', sum(float(r2[c]['max_dd_pct']) > float(r3[c]['max_dd_pct']) for c in g30 if c in r2 and c in r3))
print('ge30 net: R2 higher', sum(float(r2[c]['net_pct']) > float(r3[c]['net_pct']) for c in g30 if c in r2 and c in r3), 'lower', sum(float(r2[c]['net_pct']) < float(r3[c]['net_pct']) for c in g30 if c in r2 and c in r3))
for c in ('PTBUSDT', 'IRYSUSDT', 'LYNUSDT', 'UAIUSDT', 'AGTUSDT', 'QUSDT', 'ZEREBROUSDT', 'TAGUSDT'):
    print('  ', c[:-4], 'E1 dd', base[c]['max_dd_pct'] if c in base else '-', 'net', base[c]['net_pct'] if c in base else '-', '| R0gate dd', round(float(r3[c]['max_dd_pct']), 1) if c in r3 else '-', 'net', round(float(r3[c]['net_pct']), 1) if c in r3 else '-', '| R2 dd', round(float(r2[c]['max_dd_pct']), 1), 'net', round(float(r2[c]['net_pct']), 1), 'trades', r2[c]['trades'])
# money concentration in R2 base
nu = sorted(((float(r['net_usd']), c[:-4]) for c, r in r2.items()), reverse=True)
tot = sum(v for v, _ in nu); pos = sum(v for v, _ in nu if v > 0)
print('R2 pooled $', round(tot), 'top3', [(round(v), c) for v, c in nu[:3]], 'share of pooled', round(sum(v for v, _ in nu[:3]) / tot * 100), '%; AGT alone', round(nu[0][0] / tot * 100), '%; without top3 $', round(tot - sum(v for v, _ in nu[:3])))
