# Glue: TK-1127 H-575, three pairs by hand from h to the exit, no code shared with the reader.
import datetime as dt, os
os.chdir('/dev/shm/tk1127-fd/files')
def load(c, day):
    out = []
    with open(f'{c}USDT-aggTrades-{day}.csv') as f:
        for line in f:
            v = line.strip().split(',')
            if v[0].isdigit():
                out.append((int(v[5]), float(v[1]), v[6].lower() == 'true'))
    return out
def ms(s):
    return int(dt.datetime.fromisoformat(s + '+00:00').timestamp() * 1000)
for stamp, post, coin in [('2025-11-18 04:01:13.736', 'FLM PERP XCN', 'XCN'), ('2025-08-06 07:30:06.291', 'DEFI MEMEFI', 'MEMEFI'), ('2024-11-29 04:00:01.809', 'LOOM ORBS XEM', 'ORBS')]:
    s, day, hs = ms(stamp), stamp[:10], []
    for c in post.split():
        x = load(c, day)
        p0 = [p for t, p, _ in x if t < s][-1]
        hs += [(t, c, p, p0) for t, p, _ in x if s <= t < s + 60000 and abs(p / p0 - 1) >= 0.01][:1]
    h = min(hs)[0]
    x = load(coin, day)
    bids = [(t, p) for t, p, sell in x if sell and t >= h + 30000]
    t0 = bids[0][0]
    et, e = min(((t, p) for t, p in bids if t <= t0 + 1000), key=lambda q: q[1])
    end = et + 3600000
    res = None
    after = False
    last = e
    for i, (t, p, sell) in enumerate(x):
        if not after:
            after = t == et and p == e and sell
            continue
        if t > end:
            break
        if p <= e * 0.9 * (1 + 1e-9):
            res = ('target', 10 - 0.1, t)
            break
        if p >= e * 1.05 * (1 - 1e-9):
            out = next((q for u, q, m in x[i:] if u >= t + 100 and not m), p)
            res = ('stop', (e - out) / e * 100 - 0.1, t)
            break
        last = p
    if res is None:
        res = ('hour', (e - last) / e * 100 - 0.1, end)
    print(coin, 'h', h - s, 'ms; first bid after h+30 at', t0 - h, 'ms; sold', e, res[0], round(res[1], 3), 'at +', res[2] - et, 'ms')
