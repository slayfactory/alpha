import json
import datetime as dt
r = json.load(open('/data/tk986/out/mark_oi.json'))
for c in r:
    if 'oi' not in c:
        continue
    sym = c['case'].split(':')[-1]
    bars = sorted(c['oi']['bars'])
    base = bars[0][1]
    hm = lambda ms: dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime('%H:%M')
    first = {}
    for thr in (0.95, 0.90, 0.80):
        f = next((b for b in bars if b[1] <= thr * base), None)
        first[thr] = hm(f[0]) if f else None
    steps = [(bars[i][1] / bars[i - 1][1] - 1, bars[i][0]) for i in range(1, len(bars))]
    worst = min(steps)
    imin = min(range(len(bars)), key=lambda i: bars[i][1])
    print(sym, 'first', hm(bars[0][0]), round(base, 1), 'last', hm(bars[-1][0]), round(bars[-1][1], 1), 'min', hm(bars[imin][0]), round(bars[imin][1] / base - 1, 3),
          'first<=95/90/80', first, 'worst 5m step', round(worst[0], 3), 'at', hm(worst[1]), 'n steps <= -3%', sum(1 for s, _ in steps if s <= -0.03),
          'last/first', round(bars[-1][1] / base - 1, 3))
    # values around the price rule 20:54-20:56 and the cascade bars
    print('   ', [(hm(b[0]), round(b[1] / base, 3)) for b in bars if '20:40' <= hm(b[0]) <= '21:30'])
