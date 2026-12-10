import csv
import collections
import statistics
C539 = set(open('/data/p42-tk621/universe/symbols-crypto.txt').read().replace(',', ' ').split())
mp = {}
for line in open('/data/spot/list/map.tsv'):
    a = line.rstrip('\n').split('\t')
    if len(a) >= 3:
        mp[a[0]] = (a[1], a[2])
none = {s for s in C539 if mp[s][1] == 'none'}
withs = {s for s in C539 if mp[s][1] != 'none'}
for month in ('2025-10', '2026-09'):
    rn = collections.defaultdict(list)
    for r in csv.DictReader(open('/data/tk986/out/store_scan.csv')):
        if r['date'].startswith(month) and r['sym'] in C539 and r['usable'] == '1':
            rn[r['sym']].append(int(r['rows']))
    a = [statistics.median(v) for s, v in rn.items() if s in none]
    b = [statistics.median(v) for s, v in rn.items() if s in withs]
    qa = statistics.quantiles(a, n=4)
    qb = statistics.quantiles(b, n=4)
    print(month, 'perp median daily rows per coin: none n', len(a), 'p25/50/75', [int(x) for x in qa], '| with spot n', len(b), 'p25/50/75', [int(x) for x in qb])
# first-day of futures file in the window for none vs with
fd = {}
for r in csv.DictReader(open('/data/tk986/out/store_scan.csv')):
    s = r['sym']
    if s in C539:
        if s not in fd or r['date'] < fd[s]:
            fd[s] = r['date']
na = sum(1 for s in none if s in fd and fd[s] > '2025-07-01')
nb = sum(1 for s in withs if s in fd and fd[s] > '2025-07-01')
print('first tape file after 2025-07-01: none', na, 'of', len(none), ' with spot', nb, 'of', len(withs))
