import csv
import collections
import statistics

C539 = set(open('/data/p42-tk621/universe/symbols-crypto.txt').read().replace(',', ' ').split())
mp = {}
for line in open('/data/spot/list/map.tsv'):
    a = line.rstrip('\n').split('\t')
    if len(a) >= 3:
        mp[a[0]] = (a[1], a[2])
con = {}
for r in csv.DictReader(open('/data/p42-tk621/universe/contracts.csv')):
    con[r['symbol']] = r
kinds = collections.Counter(mp[s][1] for s in C539 if s in mp)
print('c539', len(C539), 'in map', sum(1 for s in C539 if s in mp), kinds)
none = sorted(s for s in C539 if s in mp and mp[s][1] == 'none')
withs = sorted(s for s in C539 if s in mp and mp[s][1] != 'none')
notmap = sorted(s for s in C539 if s not in mp)
print('none', len(none), 'with', len(withs), 'not in map', len(notmap), notmap[:10])


def prof(lst, name):
    ob = [con[s]['onboard_date'] for s in lst if s in con and con[s]['onboard_date']]
    late = sum(1 for d in ob if d >= '2025-06-01')
    late2 = sum(1 for d in ob if d >= '2026-01-01')
    st = collections.Counter(con[s]['status'] for s in lst if s in con)
    dl = sum(1 for s in lst if s in con and con[s]['delisted_in_window'] == '1')
    ut = collections.Counter(con[s]['underlying_sub_type'].split('|')[0] if con[s]['underlying_sub_type'] else '-' for s in lst if s in con)
    gb = [float(con[s]['agg_gb']) for s in lst if s in con and con[s]['agg_gb']]
    pref = sum(1 for s in lst if s.startswith('1000'))
    nonascii = sum(1 for s in lst if not s.isascii())
    print(name, len(lst), 'onboard >= 2025-06-01:', late, ' >= 2026-01-01:', late2, ' of', len(ob), ' status', dict(st), ' delisted_in_window', dl)
    print('   sub_type top', ut.most_common(8))
    print('   agg_gb median', round(statistics.median(gb), 3), 'p25/p75', round(sorted(gb)[len(gb) // 4], 3), round(sorted(gb)[3 * len(gb) // 4], 3), ' 1000-prefix', pref, ' non-ascii', nonascii)


prof(none, 'NONE')
prof(withs, 'WITH')

# store rows per coin-day by month, perp vs spot, for pairs
def scan(path, symset, key):
    rows = collections.defaultdict(list)
    size = collections.defaultdict(int)
    cnt = collections.Counter()
    tot_rows = 0
    tot_size = 0
    days = 0
    for r in csv.DictReader(open(path)):
        s = r['sym']
        if s not in symset:
            continue
        if r['usable'] != '1':
            continue
        m = r['date'][:7]
        n = int(r['rows'])
        rows[(m, s)].append(n)
        size[m] += int(r['size'])
        cnt[m] += 1
        tot_rows += n
        tot_size += int(r['size'])
        days += 1
    return rows, size, cnt, tot_rows, tot_size, days


spot_syms = {mp[s][0] for s in withs}
rs, ss, cs, tr, tsz, nd = scan('/data/tk986/out/store_scan_spot.csv', spot_syms, 'spot')
print('SPOT c539 coin-days', nd, 'rows', tr, 'bytes', tsz, 'B/row', round(tsz / tr, 3))
months = sorted(cs)
print('month coin-days size_GB')
for m in months:
    print(m, cs[m], round(ss[m] / 1e9, 2))
# perp rows per coin-day vs spot, matching by month, median over coins of the median daily rows
perp_rows, psize, pcnt, ptr, ptsz, pnd = scan('/data/tk986/out/store_scan.csv', set(withs), 'perp')
print('PERP (coins with spot pair) coin-days', pnd, 'rows', ptr, 'bytes', ptsz)
inv = {mp[s][0]: s for s in withs}
for m in months:
    ratios = []
    sp_med = []
    pp_med = []
    for (mm, s), v in rs.items():
        if mm != m:
            continue
        f = inv.get(s)
        pv = perp_rows.get((m, f))
        if pv:
            a = statistics.median(v); b = statistics.median(pv)
            ratios.append(a / b); sp_med.append(a); pp_med.append(b)
    if ratios:
        ratios.sort()
        print(m, 'pairs', len(ratios), 'spot/perp median daily rows ratio p10/p50/p90', round(ratios[len(ratios) // 10], 4), round(ratios[len(ratios) // 2], 4), round(ratios[9 * len(ratios) // 10], 4))
# spot coins per month and coin-days per month vs perp
print('spot coins (c539 pairs) with >=1 file per month:')
mc = collections.defaultdict(set)
for (mm, s) in rs:
    mc[mm].add(s)
print({m: len(v) for m, v in sorted(mc.items())})
# last date in spot scan
last = max(r['date'] for r in csv.DictReader(open('/data/tk986/out/store_scan_spot.csv')))
first = min(r['date'] for r in csv.DictReader(open('/data/tk986/out/store_scan_spot.csv')))
print('spot scan first/last date', first, last)
