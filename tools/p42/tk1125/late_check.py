# Glue: independent check by hand of `alpha-wickentry other late` on one exchange (TK-1125, H-513); nothing rests on it.
# python3 late_check.py <dir of other-exchange> <dir of late out> <exchange> <event ids>  (CRYPTOHFTDATA_API_KEY in the environment; needs <dir>/hand/<id>-bn.tsv)
import bisect, csv, io, math, os, statistics, subprocess, sys, datetime as dt, urllib.parse
import pyarrow as pa, pyarrow.parquet as pq

P, OUT, X = sys.argv[1], sys.argv[2], sys.argv[3]
def rows(f): return list(csv.DictReader(open(f), delimiter='\t'))
marks = {r['event']: r for r in rows(P + '/marks/marks.tsv')}
events = {r['event']: r for r in rows(P + '/events/events.tsv')}
got = {r['event']: r for r in rows(OUT + '/per-blow.tsv') if r['exchange'] == X}

def table(sym, hour):
    at = dt.datetime.fromtimestamp(hour * 3600, dt.timezone.utc).strftime('%Y-%m-%d/%H')
    url = f'https://api.cryptohftdata.com/v1/download?file={X}/{at}/{urllib.parse.quote(sym)}_trades.parquet'
    out = '/dev/shm/tk1125-late-check'
    cfg = 'header = "X-API-Key: %s"\n' % os.environ['CRYPTOHFTDATA_API_KEY']   # on stdin, never on the command line
    r = subprocess.run(['curl', '-sS', '--config', '-', '-o', out, '-w', '%{http_code} %{redirect_url}', url], input=cfg, capture_output=True, text=True, check=True).stdout.split(' ', 1)
    if r[0].startswith('3'):   # the next host gets no key
        r = subprocess.run(['curl', '-sS', '-o', out, '-w', '%{http_code}', r[1]], capture_output=True, text=True, check=True).stdout.split(' ', 1)
    assert r[0] == '200', (url, r[0])
    raw = open(out, 'rb').read(); os.remove(out)
    if raw[:4] != b'PAR1':
        raw = pa.input_stream(pa.BufferReader(raw), compression='zstd').read()
    return pq.read_table(io.BytesIO(raw)).to_pydict()

def last(t, p, at):
    i = bisect.bisect_right(t, at)
    return p[i - 1] if i else None

sys.path.insert(0, '.')
for i in sys.argv[4:]:
    m, e, g = marks[i], events[i], got[i]
    coin = m['coin']; base = coin[:-4]
    d = -int(m['sd'])
    half, tref, send = int(m['half_bn_ms']), int(m['t_ref_ms']), int(m['t_send_ms'])
    a = [l.split('\t') for l in open(f'{P}/hand/{i}-bn.tsv').read().split('\n')[1:] if l]
    bt, bp = [int(x[0]) for x in a], [float(x[1]) for x in a]
    lo, hi = tref - 900000, max(send, half) + 1001
    ticks = {}
    for h in range(lo // 3600000, (hi - 1) // 3600000 + 1):
        c = table(coin, h)
        for t, tid, p, q, maker in zip(c['trade_time'], c['trade_id'], c['price'], c['quantity'], c['is_buyer_maker']):
            if lo <= t < hi:
                ticks[(t, tid)] = (t, maker, float(p), float(q))
    k = sorted(ticks.values(), key=lambda x: x[0])
    xt = [x[0] for x in k]
    ref_x = [x[2] for x in k if x[0] <= tref][-1]
    factor = 10 ** round(math.log10(last(bt, bp, tref) / ref_x))
    xp = [x[2] * factor for x in k]
    diff = [(last(bt, bp, s) / last(xt, xp, s - 40) - 1) * 100 for s in range(tref - 600000, tref + 1, 1000) if last(bt, bp, s) is not None and last(xt, xp, s - 40) is not None]
    standing = statistics.median(diff)
    blow = abs(float(e['extreme']) / float(e['ref_price']) - 1)
    base_x = ref_x * factor
    hx = next((x[0] for x, p in zip(k, xp) if tref < x[0] <= send + 1000 and d * (p / base_x - 1) >= blow / 2 * (1 - 1e-9)), None)
    lag = None if hx is None else hx - half
    behind = []
    for (t, maker, p, q) in k:
        # a taker of a rise buys (the maker was the seller), of a fall sells
        if half <= t < max(half + 1000, hx or half) and maker == (d < 0):
            if d * (last(bt, bp, t) / (p * factor * (1 + standing / 100)) - 1) * 100 >= 1 - 1e-9:
                behind.append((t - half, p * q))
    usd = {n: sum(u for dtm, u in behind if n <= dtm < (lag if lag is not None else -10**9)) for n in (4, 5, 8)}
    stored = (g['lag_ms'], float(g['standing_pct']), float(g['usd_from_4']), float(g['usd_from_5']), float(g['usd_from_8']))
    mine = ('-' if lag is None else str(lag), standing, usd[4], usd[5], usd[8])
    same = mine[0] == stored[0] and abs(mine[1] - stored[1]) < 0.006 and all(abs(x - y) < 0.02 for x, y in zip(mine[2:], stored[2:]))
    print('event', i, coin, 'lag', mine[0], 'standing %.3f' % standing, '$ from 4/5/8', [round(v) for v in mine[2:]], 'same' if same else f'DIFFERS stored {stored}')
