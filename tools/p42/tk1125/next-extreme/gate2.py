# Glue: TK-1125 PS-1495 gate 2 - the second orders of wx=2 (grid 0, source 5 %) against the reader's first step of E2 (coin, side, ms, price); counts only, no money.
import csv, collections
P = '/data/tk1125/next-extreme'
ours = []
for r in csv.DictReader(open(P + '/run/p0/blow-orders.tsv'), delimiter='\t'):
    if r['cell'] == '1401' and r['wx_blow_pct'] and int(r['t_order_ms']) > 0 and r['gone'] != 'not sent':
        ours.append((r['coin'], int(r['sd']), int(r['t_order_ms']), round(float(r['price']) * 1e8), r['gone']))
them = []
for r in csv.DictReader(open(P + '/reader/e2-first-step.tsv'), delimiter='\t'):
    them.append((r['coin'], int(r['sd']), int(r['t_arrive_ms']), int(r['price_e8']), 'filled' if r['t_fill_ms'] else 'not'))
flip = 1  # the reader's side sign is ours (a buy after a fall = 1)
O = {(c, s, t, p) for c, s, t, p, _ in ours}
T = {(c, s * flip, t, p): f for c, s, t, p, f in them}
both = O & set(T)
print(f'side sign {flip}')
print(f'ours sent {len(O)} reader {len(T)} equal {len(both)} = {100*len(both)/max(1,len(O)):.1f} % of ours, {100*len(both)/max(1,len(T)):.1f} % of the reader')
filled = {(c, s, t, p) for c, s, t, p, g in ours if g == 'filled'}
tf = {k for k, f in T.items() if f == 'filled'}
print(f'filled: ours {len(filled)} reader {len(tf)} same {len(filled & tf)}')
# why the rest differ: the same coin and side within 2 s
def near(k, S):
    return [x for x in S.get((k[0], k[1]), []) if abs(x[2] - k[2]) <= 2000]
def index(keys):
    d = collections.defaultdict(list)
    for k in keys:
        d[(k[0], k[1])].append(k)
    return d
for name, a, b in (('ours', O - set(T), index(T)), ('reader', set(T) - O, index(O))):
    c = collections.Counter()
    out = []
    for k in sorted(a):
        nb = near(k, b)
        kind = 'none within 2 s' if not nb else ('price' if any(x[2] == k[2] for x in nb) else ('ms' if any(x[3] == k[3] for x in nb) else 'ms and price'))
        c[kind] += 1
        out.append(f'{k[0]}\t{k[1]}\t{k[2]}\t{k[3]}\t{kind}')
    print(name, 'only', len(a), dict(c))
    open(f'{P}/gate2-only-{name}.tsv', 'w').write('coin\tsd\tt_arrive_ms\tprice_e8\tkind\n' + '\n'.join(out) + '\n')
