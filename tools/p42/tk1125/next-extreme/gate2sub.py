# Glue: gate 2 split by what the two flight rules (the cell's bx=2, the reader's take-back) can differ on: a resting order of an older extreme (old_ext) or a rejection; counts only.
import csv, collections
P = '/data/tk1125/next-extreme'
ev = {}
for r in csv.DictReader(open(P + '/reader/events.tsv'), delimiter='\t'):
    ev[(r['sym'], int(r['sd']), int(r['t_blow']))] = r
rd = collections.defaultdict(set)
for r in csv.DictReader(open(P + '/reader/e2-first-step.tsv'), delimiter='\t'):
    rd[(r['coin'], int(r['sd']))].add((int(r['t_arrive_ms']), int(r['price_e8'])))
rows = [r for r in csv.DictReader(open(P + '/run/p0/blow-orders.tsv'), delimiter='\t') if r['cell'] == '1401']
passed = {(r['coin'], r['sd'], r['t_blow_ms']): r for r in rows if not r['wx_blow_pct'] and r['gone'] == 'passed'}
tab = collections.defaultdict(lambda: [0, 0])
ediff = collections.Counter()
for o in rows:
    if not o['wx_blow_pct'] or int(o['t_order_ms']) == 0 or o['gone'] == 'not sent':
        continue
    k = (o['coin'], int(o['sd']))
    f = passed[(o['coin'], o['sd'], o['t_blow_ms'])]
    hit = (int(o['t_order_ms']), round(float(o['price']) * 1e8)) in rd[k]
    plain1 = f['old_ext'] == '0' and f['rejected'] == '0'
    plain2 = o['old_ext'] == '0' and o['rejected'] == '0'
    g = ('first plain' if plain1 else 'first old_ext/rejected') + ', ' + ('second plain' if plain2 else 'second old_ext/rejected')
    tab[g][0] += 1
    tab[g][1] += hit
    e = ev.get((o['coin'], int(o['sd']), int(o['t_blow_ms'])))
    if e and int(e['e_e8']) != round(float(f['price']) * 1e8):
        ediff['ours old_ext' if f['old_ext'] == '1' else ('ours rejected' if f['rejected'] != '0' else 'ours plain')] += 1
for g, (n, h) in sorted(tab.items()):
    print(f'{g}: {h} of {n} equal = {100*h/n:.1f} %')
print('E differs by our first order:', dict(ediff))
# how often the reader reproduces the CELL's own orders (wx=1, cell 401): E of its event against the cell's order price
cell = [r for r in csv.DictReader(open(P + '/run/p0/blow-orders.tsv'), delimiter='\t') if r['cell'] == '401']
n = h = 0; pl = [0, 0]
for r in cell:
    e = ev.get((r['coin'], int(r['sd']), int(r['t_blow_ms'])))
    if not e or int(r['t_order_ms']) == 0 or r['gone'] == 'not sent':
        continue
    same = (int(e['e0_t_order'] or 0), int(e['e0_price_e8'] or 0)) == (int(r['t_order_ms']), round(float(r['price']) * 1e8))
    n += 1; h += same
    if r['old_ext'] == '0' and r['rejected'] == '0':
        pl[0] += 1; pl[1] += same
print(f'reader E0 = the cell order (ms, price): {h} of {n} = {100*h/n:.1f} %; where the cell order is plain {pl[1]} of {pl[0]} = {100*pl[1]/max(1,pl[0]):.1f} %')
