import sys, csv, gzip, math, collections, datetime as dt
import numpy as np
R = sys.argv[1]
def rd(p):
    op = gzip.open if p.endswith('.gz') else open
    with op(R + '/' + p, 'rt', encoding='utf-8', newline='') as f:
        return list(csv.DictReader(f))
base = {r['coin']: r for r in rd('e1-exit-grid/base-per-coin.csv')}
cap = {c: float(r['capital']) for c, r in base.items()}
for r in rd('r2-depth-window-gate/best-cell-per-coin.csv'): cap.setdefault(r['coin'], float(r['capital']))
f4 = rd('r4-return-features/features.csv.gz')
E1 = [(r['coin'], float(r['t_in']), float(r['t_out']), float(r['net_bps']) / 1e4 * 500, float(r['mae_bps']) / 1e4 * 500, r['sd']) for r in f4]
f5 = [r for r in rd('r5-stack-exits/fills-key-cells.csv.gz') if r['cell'] == 'ctrl-live']
R2 = [(r['sym'], float(r['t_in']), float(r['t_out']), float(r['net']) / 1e4 * 500, float(r['mae']) / 1e4 * 500, r['sd']) for r in f5]
U = lambda ms: dt.datetime.fromtimestamp(ms / 1e3, dt.timezone.utc)
print('R2 fills on coins without E1 capital', collections.Counter(x[0] for x in R2 if x[0] not in base), 'ctrl-live rows', len(f5)); print('fills E1', len(E1), 'R2', len(R2), 't range', U(min(x[1] for x in E1)), U(max(x[1] for x in E1)))
def bycoin(F):
    d = collections.defaultdict(list)
    for x in F: d[x[0]].append(x)
    return d
def dd_real(fl):
    fl = sorted(fl, key=lambda x: x[2]); cum = np.cumsum([x[3] for x in fl]); cum = np.concatenate([[0], cum])
    return float((np.maximum.accumulate(cum) - cum).max())
def episodes(fl):
    fl = sorted(fl, key=lambda x: x[1]); eps = []; end = -1
    for x in fl:
        if x[1] >= end: eps.append([x]); end = x[2]
        else: eps[-1].append(x); end = max(end, x[2])
    return eps
def dd_float(fl):
    peak = 0; eq = 0; up = 0; lo = 0
    evs = sorted([(x[2], 1, x) for x in fl] + [(e[0][1], 0, e) for e in episodes(fl)], key=lambda t: (t[0], t[1]))
    for t, k, o in evs:
        if k == 1:
            eq += o[3]; peak = max(peak, eq)
        else:
            sides = collections.defaultdict(float)
            for x in o: sides[x[5]] += x[4]
            up = max(up, peak - (eq + min(sides.values()))); lo = max(lo, peak - (eq + min(x[4] for x in o)))
    return lo, up
def stats(F, tag, show=True):
    d = bycoin(F); out = {c: dd_real(fl) / cap[c] * 100 for c, fl in d.items()}
    s = sorted(((v, c) for c, v in out.items()), reverse=True)
    if show: print(tag, 'largest dd', [(round(v, 1), c[:-4]) for v, c in s[:4]], 'exUAI money $', round(sum(x[3] for x in F if x[0] != 'UAIUSDT')), 'fills', len(F))
    return out
a = stats(E1, 'E1 month'); b = stats(R2, 'R2 month')
for tag, F in (('E1', E1), ('R2', R2)):
    d = bycoin(F); fl = sorted(((dd_float(v)[1] / cap[c] * 100, dd_float(v)[0] / cap[c] * 100, c) for c, v in d.items()), reverse=True)
    print(tag, 'floating dd [upper = stack MAE sum, lower = single fill, coin] top5', [(round(u, 1), round(l, 1), c[:-4]) for u, l, c in fl[:5]], 'n upper>20', sum(u > 20 for u, _, _ in fl), 'n upper>10', sum(u > 10 for u, _, _ in fl))
t0 = dt.datetime(2026, 10, 14, tzinfo=dt.timezone.utc).timestamp() * 1e3; day = 86400e3
g30 = [c for c in base if float(base[c]['trades']) >= 30]
def part(F, lo, hi): return [x for x in F if t0 + lo * day <= x[1] < t0 + hi * day]
for lo, hi in ((0, 15.5), (15.5, 31), (0, 8), (8, 16), (16, 24), (24, 31)):
    e = part(E1, lo, hi); r = part(R2, lo, hi)
    de = stats(e, '', False); dr = stats(r, '', False)
    se = sorted(((v, c[:-4]) for c, v in de.items()), reverse=True); sr = sorted(((v, c[:-4]) for c, v in dr.items()), reverse=True)
    low = sum(dr.get(c, 0) < v - 1e-9 for c, v in de.items()); high = sum(dr.get(c, 0) > v + 1e-9 for c, v in de.items())
    me = sum(x[3] for x in e if x[0] != 'UAIUSDT'); mr = sum(x[3] for x in r if x[0] != 'UAIUSDT')
    l30 = sum(dr.get(c, 0) < de.get(c, 0) - 1e-9 for c in g30); h30 = sum(dr.get(c, 0) > de.get(c, 0) + 1e-9 for c in g30)
    print(f'days {lo}-{hi}: E1 fills {len(e)} top3 {[(round(v,1),c) for v,c in se[:3]]} | R2 fills {len(r)} top3 {[(round(v,1),c) for v,c in sr[:3]]} | dd lower/higher coins {low}/{high}; ge30 {l30}/{h30} | exUAI $ E1 {me:.0f} R2 {mr:.0f} ({mr/me*100 if me else float("nan"):.0f} %)')
def eps_tail(F, tag):
    d = bycoin(F); L = []
    for c, fl in d.items():
        for e in episodes(fl): L.append((sum(x[3] for x in e) / cap[c] * 100, c[:-4], len(e), U(e[0][1]).strftime('%d.%m %H:%M')))
    L.sort()
    print(tag, 'episodes', len(L), 'worst8', [(round(v, 1), c, n, t) for v, c, n, t in L[:8]])
    print('   n eps < -5 %:', sum(v < -5 for v, *_ in L), '< -2 %:', sum(v < -2 for v, *_ in L), '< -1 %:', sum(v < -1 for v, *_ in L), 'coins with an episode < -2 %:', len({c for v, c, *_ in L if v < -2}), 'sum worst10 %:', round(sum(v for v, *_ in L[:10]), 1), 'exUAI sum worst10:', round(sum(v for v, *_ in [t for t in L if t[1] != 'UAI'][:10]), 1))
eps_tail(E1, 'E1'); eps_tail(R2, 'R2')
# vectorised null: per coin arrays in exit order
rng = np.random.default_rng(7); q = 1 - len(R2) / len(E1)
dE = bycoin(E1); coins = sorted(dE)
arr = {}
for c in coins:
    fl = sorted(dE[c], key=lambda x: x[2]); eps = episodes(dE[c]); eid = {}
    for i, e in enumerate(eps):
        for x in e: eid[id(x)] = i
    arr[c] = (np.array([x[3] for x in fl]), np.array([eid[id(x)] for x in fl]), len(eps))
def stat_keep(keepf):
    dd = {}; exL = []; money = 0
    for c in coins:
        usd, ei, ne = arr[c]; k = keepf(c, usd, ei, ne); u = usd * k
        cum = np.concatenate([[0], np.cumsum(u)]); dd[c] = float((np.maximum.accumulate(cum) - cum).max()) / cap[c] * 100
        if c != 'UAIUSDT':
            money += u.sum(); exL.extend((np.bincount(ei, weights=u, minlength=ne) / cap[c] * 100).tolist())
    exL.sort(); s = sorted(dd.values(), reverse=True)
    return (s[0], max(v for c, v in dd.items() if c != 'UAIUSDT'), sum(v < -2 for v in exL), sum(exL[:10]), money, sum(dd[c] < a[c] - 1e-9 for c in g30), sum(s[:5]))
def obs_of(F):
    d = bycoin(F); dd = {c: dd_real(fl) / cap[c] * 100 for c, fl in d.items()}; exL = []
    for c, fl in d.items():
        if c != 'UAIUSDT':
            for e in episodes(fl): exL.append(sum(x[3] for x in e) / cap[c] * 100)
    exL.sort(); s = sorted(dd.values(), reverse=True)
    return (s[0], max(v for c, v in dd.items() if c != 'UAIUSDT'), sum(v < -2 for v in exL), sum(exL[:10]), sum(x[3] for x in F if x[0] != 'UAIUSDT'), sum(dd.get(c, 0) < a[c] - 1e-9 for c in g30), sum(s[:5]))
names = ['largest dd', 'exUAI dd', 'n exUAI eps<-2', 'sum worst10 exUAI eps', 'exUAI $', 'ge30 dd lower', 'sum top5 dd']
obs = obs_of(R2); print('R2 obs', dict(zip(names, [round(v, 1) for v in obs])), 'q', round(q, 3)); print('E1 same', [round(v, 1) for v in obs_of(E1)])
for mode in ('fill', 'episode'):
    if mode == 'fill': kf = lambda c, usd, ei, ne: (rng.random(len(usd)) >= q)
    else: kf = lambda c, usd, ei, ne: (rng.random(ne) >= q)[ei]
    S = np.array([stat_keep(kf) for _ in range(1000)])
    for j, nme in enumerate(names):
        col = S[:, j]
        print(f'null {mode}: {nme}: p5/p50/p95 {np.percentile(col,5):.1f}/{np.percentile(col,50):.1f}/{np.percentile(col,95):.1f}; obs {obs[j]:.1f}; share<=obs {(col <= obs[j]).mean():.3f} share>=obs {(col >= obs[j]).mean():.3f}')
