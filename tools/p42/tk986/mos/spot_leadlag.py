import json
r = json.load(open('/data/tk986/out/spot_gap.json'))
for d, v in r['days'].items():
    for fs, ll in v['leadlag'].items():
        for g, tab in ll.items():
            items = [(int(k), x) for k, x in tab.items() if x is not None]
            items.sort()
            best = max(items, key=lambda z: z[1])
            zero = [x for k, x in items if k == 0]
            near = {k: round(x, 4) for k, x in items if abs(k) <= (300 if g == 'ms100' else 50)}
            print(d, fs, g, 'peak lag ms', best[0], 'corr', round(best[1], 4), 'corr@0', round(zero[0], 4) if zero else None, 'n', len(items))
            print('   ', near)
