# Glue: independent check by hand of `alpha-wickentry other quotes` (TK-1125, H-509); nothing rests on it.
# python3 bybit_quotes_check.py <dir> <event ids>  (CRYPTOHFTDATA_API_KEY in the environment; needs <dir>/hand/<id>-bn.tsv of `other mark --dump`)
import bisect, csv, io, os, subprocess, sys, datetime as dt
import pyarrow as pa, pyarrow.parquet as pq

P = sys.argv[1]
def rows(f): return list(csv.DictReader(open(P + '/' + f), delimiter='\t'))
marks = {r['event']: r for r in rows('marks/marks.tsv')}
events = {r['event']: r for r in rows('events/events.tsv')}
got = {(r['event'], r['moment']): r for r in rows('quotes/blows.tsv')}
prints = {r['event']: r for r in rows('quotes/prints.tsv')}
names = {l.split('\t')[1].strip(): l.split('\t')[0] for l in open('/data/tk1125/bybit/u2/symbols.tsv') if '\t' in l}

def table(sym, hour, what):
    at = dt.datetime.fromtimestamp(hour * 3600, dt.timezone.utc).strftime('%Y-%m-%d/%H')
    url = f'https://api.cryptohftdata.com/v1/download?file=bybit/{at}/{sym}_{what}.parquet'
    out = '/dev/shm/tk1125-quotes-check'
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

def unit(s):
    base = s[:-4]
    import re
    m = re.match(r'\d+', base) or re.search(r'\d+$', base)
    n = int(m.group()) if m else 1
    return n if n >= 1000 and str(n).rstrip('0') == '1' else 1

for i in sys.argv[2:]:
    m, e = marks[i], events[i]
    coin = m['coin']; sym = names[coin]
    d = -int(m['sd']); ext = float(e['extreme'])
    factor = unit(coin) / unit(sym) * (1 + float(m['ratio_40']) / 100)
    half, halfby = int(m['half_bn_ms']), int(m['half_by_ms'])
    a = [l.split('\t') for l in open(f'{P}/hand/{i}-bn.tsv').read().split('\n')[1:] if l]
    bt, bp = [int(x[0]) for x in a], [float(x[1]) for x in a]
    for moment, at in (('A5', half + 5), ('B5', int(m['t_send_ms']) + 5)):
        c = table(sym, at // 3600000, 'orderbook')
        bids, asks, seen, when = {}, {}, False, None
        for j in range(len(c['price'])):
            t = c['transaction_time'][j] if c['transaction_time'][j] is not None else c['event_time'][j]
            if t > at:
                break
            if c['event_type'][j] == 'snapshot':
                if j == 0 or c['event_type'][j - 1] != 'snapshot' or c['final_update_id'][j - 1] != c['final_update_id'][j]:
                    bids.clear(); asks.clear()
                seen = True
            if not seen:
                continue
            side = bids if c['side'][j] == 'bid' else asks
            px, q = float(c['price'][j]), float(c['quantity'][j])
            if q > 0: side[px] = q
            else: side.pop(px, None)
            when = t
        side = sorted(asks.items()) if d > 0 else sorted(bids.items(), reverse=True)
        bn = last(bt, bp, at)
        short = lambda of, p: d * (of / (p * factor) - 1) * 100
        usd = 0.0
        for p, q in side:
            if short(bn, p) < 1 - 1e-9:
                break
            usd += p * q
        taken = coins = 0.0
        for p, q in side:
            x = min(p * q, 500 - taken); taken += x; coins += x / p
            if taken >= 500: break
        mine = dict(age_ms=at - when, usd_to_1pct=usd, left_pct=short(bn, taken / coins) if taken >= 500 else None, ahead_pct=short(ext, side[0][0]))
        theirs = got[(i, moment)]
        bad = [k for k, v in mine.items() if v is None and theirs[k] != '-' or v is not None and (theirs[k] == '-' or abs(float(theirs[k]) - v) > (0.6 if k == 'usd_to_1pct' else 1e-3))]
        print('event', i, coin, moment, 'age', mine['age_ms'], 'usd', round(usd), 'left', None if mine['left_pct'] is None else round(mine['left_pct'], 2), 'differs', [(k, mine[k], theirs[k]) for k in bad])
    if i in prints:
        n = usd = 0
        for h in range(half // 3600000, (halfby - 1) // 3600000 + 1):
            c = table(sym, h, 'trades')
            tcol = next(k for k in ('trade_time', 'transaction_time', 'event_time') if k in c)
            idcol = next(k for k in ('trade_id', 'id') if k in c)
            qcol = next(k for k in ('quantity', 'size') if k in c)
            seen = set()
            for j in range(len(c['price'])):
                t = int(c[tcol][j])
                if not half <= t < halfby or (t, c[idcol][j]) in seen:
                    continue
                seen.add((t, c[idcol][j]))
                sell = str(c['side'][j]).lower() == 'sell' if 'side' in c else bool(c['is_buyer_maker'][j])
                if sell != (d < 0):
                    continue
                px, q = float(c['price'][j]), float(c[qcol][j])
                if d * (last(bt, bp, t) / (px * factor) - 1) * 100 >= 1 - 1e-9:
                    n += 1; usd += px * q
        r = prints[i]
        print('event', i, coin, 'prints behind', n, 'usd', round(usd), 'stored', r['prints_behind'], r['usd_behind'])
