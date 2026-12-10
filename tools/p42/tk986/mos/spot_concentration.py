import json
import numpy as np
r = json.load(open('/data/tk986/out/spot_gap.json'))
for d, v in r['days'].items():
    ok = [x for x in v['rows'] if x['status'] == 'ok']
    ep = sorted(((x['ep'], x['sym']) for x in ok), reverse=True)
    tot = sum(e for e, _ in ep)
    print(d, 'coins ok', len(ok), 'episodes', tot, 'top10 share', round(sum(e for e, _ in ep[:10]) / tot, 3) if tot else None, 'top10', ep[:6])
    fr = np.array([x['fresh'] / 86400 for x in ok])
    print('  coins fresh share >= 0.5:', int((fr >= 0.5).sum()), ' >= 0.9:', int((fr >= 0.9).sum()), ' < 0.1:', int((fr < 0.1).sum()), ' of', len(ok))
    good = [x for x in ok if x['fresh'] / 86400 >= 0.5]
    ev = sum(x['eval'] for x in good); e = sum(x['ep'] for x in good)
    print('  fresh>=0.5 coins: episodes', e, 'per eval-hour', round(e / (ev / 3600), 3) if ev else None, ' d10/d60/dgt/cens', sum(x['d10'] for x in good), sum(x['d60'] for x in good), sum(x['dgt'] for x in good), sum(x['cens'] for x in good))
    for s in ('BTCUSDT', 'ETHUSDT', 'SOLUSDT', 'ATOMUSDT', 'DOGEUSDT'):
        x = next((y for y in ok if y['sym'] == s), None)
        if x:
            print('  ', s, 'fresh', round(x['fresh'] / 86400, 3), 'ep', x['ep'], x['d10'], x['d60'], x['dgt'], x['cens'], 'absdev p50/p99', round(x['absdev_p50_bps'], 2), round(x['absdev_p99_bps'], 2), 'rows spot/perp', x['spot_rows'], x['perp_rows'])
    # duration shares
    t = sum(x['d10'] + x['d60'] + x['dgt'] for x in ok)
    print('  duration shares of ended episodes <=10s / <=60s / >60s:', round(sum(x['d10'] for x in ok) / t, 3), round(sum(x['d60'] for x in ok) / t, 3), round(sum(x['dgt'] for x in ok) / t, 3), ' ended n', t)
    # missing coins list
    miss = [x['sym'] for x in v['rows'] if x['status'] != 'ok']
    print('  not ok:', len(miss), [(x['sym'], x['status']) for x in v['rows'] if x['status'] != 'ok'][:8])
    # median eval hours per coin
    ev = np.array([x['eval'] / 3600 for x in ok])
    print('  eval hours per coin p5/50/95', np.percentile(ev, [5, 50, 95]).round(2), 'total eval hours', round(ev.sum(), 0))
    a = np.array([x['absdev_p99_bps'] for x in ok if x['absdev_p99_bps'] is not None])
    print('  coins with absdev p99 >= 10 bps:', int((a >= 10).sum()), 'of', len(a))
