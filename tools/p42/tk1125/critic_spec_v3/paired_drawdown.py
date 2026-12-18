import sys, csv, gzip, math, collections, datetime as dt
import numpy as np
R = sys.argv[1]
def rd(p):
    op = gzip.open if p.endswith('.gz') else open
    with op(R + '/' + p, 'rt', encoding='utf-8', newline='') as f:
        return list(csv.DictReader(f))
base = {r['coin']: r for r in rd('e1-exit-grid/base-per-coin.csv')}
cap = {c: float(r['capital']) for c, r in base.items()}
r2 = {r['coin']: r for r in rd('r2-depth-window-gate/best-cell-per-coin.csv')}
ge30 = [c for c in base if float(base[c]['trades']) >= 30]
print('E1 coins', len(base), 'R2 coins', len(r2), 'ge30 E1', len(ge30))
def sign_p(a, b):
    n = a + b; k = min(a, b)
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(k + 1)) / 2 ** n)
# 1 paired dd
def paired(coins, tag):
    lo = hi = eq = 0
    for c in coins:
        d0 = float(base[c]['max_dd_pct']); d1 = float(r2[c]['max_dd_pct']) if c in r2 else 0.0
        if d1 < d0 - 1e-9: lo += 1
        elif d1 > d0 + 1e-9: hi += 1
        else: eq += 1
    print(tag, 'dd lower', lo, 'higher', hi, 'equal', eq, 'sign p', round(sign_p(lo, hi), 3))
paired(list(base), 'all E1 coins (absent in R2 = 0 dd)')
paired([c for c in base if c in r2], 'coins in both')
paired(ge30, 'E1 ge30')
paired([c for c in ge30 if c != 'UAIUSDT'], 'E1 ge30 exUAI')
for name, d in (('E1', base), ('R2', r2)):
    dd = sorted(((float(r['max_dd_pct']), c) for c, r in d.items()), reverse=True)
    print(name, 'top6 dd', [(round(x, 1), c[:-4]) for x, c in dd[:6]], 'n>10', sum(x > 10 for x, _ in dd), 'n>5', sum(x > 5 for x, _ in dd), 'median', round(float(np.median([x for x, _ in dd])), 2), 'sum top5', round(sum(x for x, _ in dd[:5]), 1), 'sum top5 exUAI', round(sum(x for x, c in dd if c != 'UAIUSDT')  if False else sum(x for x, c in [t for t in dd if t[1] != 'UAIUSDT'][:5]), 1))
# 2 own-capital dd of R2
own = sorted(((float(r['max_dd_pct']) * float(r['capital']) / float(r['capital_own']), c, float(r['capital']), float(r['capital_own'])) for c, r in r2.items()), reverse=True)
print('R2 dd on own capital top6', [(round(a, 1), c[:-4], int(k), int(o)) for a, c, k, o in own[:6]])
print('R2 coins capital_own < capital', sum(o < k for _, _, k, o in own), '> ', sum(o > k for _, _, k, o in own), '=', sum(o == k for _, _, k, o in own))
# net paired
lo = sum(float(r2[c]['net_pct']) < float(base[c]['net_pct']) for c in base if c in r2); hi = sum(float(r2[c]['net_pct']) > float(base[c]['net_pct']) for c in base if c in r2)
print('net % R2 vs E1 coins in both: higher', hi, 'lower', lo, '; E1 coins absent in R2:', [(c[:-4], base[c]['net_pct'], base[c]['trades']) for c in base if c not in r2])
# 3 phase band of dd
pc = rd('r0-one-capital/per-coin-one-capital.csv.gz')
ph = collections.defaultdict(dict)
for r in pc:
    if r['table'].startswith('P1a') and r['cell'].startswith('step1000-phase'):
        ph[r['cell']][r['coin']] = (float(r['dd']), float(r['net_pct']), float(r['net_usd']))
print('phase cells', sorted(ph))
b_e1 = {r['coin']: float(r['dd']) for r in pc if r['table'] == 'E1 exits' and r['cell'] == 'base'}
print('check E1 base UAI dd in R0 file', b_e1.get('UAIUSDT'))
for cell in sorted(ph):
    d = ph[cell]
    dd = sorted(((v[0], c) for c, v in d.items()), reverse=True)
    ex = [t for t in dd if t[1] != 'UAIUSDT']
    tot = sum(v[2] for c, v in d.items() if c != 'UAIUSDT')
    print(cell, 'coins', len(d), 'largest dd', round(dd[0][0], 1), dd[0][1][:-4], 'exUAI', round(ex[0][0], 1), ex[0][1][:-4], 'n>10', sum(x > 10 for x, _ in dd), 'exUAI money $', round(tot))
below = above = inside = 0; rows = []
for c in base:
    v = [ph[k][c][0] for k in ph if c in ph[k]]
    if len(v) < 2: continue
    d1 = float(r2[c]['max_dd_pct']) if c in r2 else 0.0
    if d1 < min(v) - 1e-9: below += 1; s = 'below'
    elif d1 > max(v) + 1e-9: above += 1; s = 'above'
    else: inside += 1; s = 'inside'
    if c in ge30: rows.append((c[:-4], round(min(v), 1), round(max(v), 1), round(d1, 1), s))
print('R2 dd vs the coin phase range of dd (all coins): below', below, 'inside', inside, 'above', above)
print('ge30:', rows)
print('ge30 below/inside/above', [sum(r[4] == s for r in rows) for s in ('below', 'inside', 'above')])
