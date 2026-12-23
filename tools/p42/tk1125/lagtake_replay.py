# Glue: three trades of `alpha-wickentry lagtake run` replayed from the raw prints, written apart from the Rust; a check, no number rests on it.
# Run on srv: python3 lagtake_replay.py <trades.tsv> <cell:coin:t> ...   (the vendor key in CRYPTOHFTDATA_API_KEY)
import csv, datetime as dt, io, math, os, statistics, sys, urllib.error, urllib.parse, urllib.request
import pyarrow as pa, pyarrow.parquet as pq

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tk986'))
from ev_tape import read_day_file

HOUR, DAY = 3_600_000, 86_400_000
NAMES = {}
for line in open('/data/tk1125/bybit/u2/symbols.tsv'):
    by, bn = line.rstrip('\n').split('\t')
    NAMES[bn] = by


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a):
        return None


OPEN = urllib.request.build_opener(NoRedirect)


def raw(url):
    try:
        req = urllib.request.Request(url, headers={'X-API-Key': os.environ['CRYPTOHFTDATA_API_KEY']})
        return OPEN.open(req, timeout=120).read()
    except urllib.error.HTTPError as e:
        if e.code in (301, 302, 303, 307, 308):  # the next host gets no key
            return OPEN.open(urllib.request.Request(e.headers['Location']), timeout=120).read()
        if e.code == 404:
            return None
        raise


def vendor(venue, sym, hours):
    rows = []
    for h in hours:
        at = dt.datetime.fromtimestamp(h * 3600, dt.timezone.utc).strftime('%Y-%m-%d/%H')
        r = raw(f'https://api.cryptohftdata.com/v1/download?file={venue}/{at}/{urllib.parse.quote(sym)}_trades.parquet')
        if r is None:
            continue
        if r[:4] != b'PAR1':
            r = pa.input_stream(pa.BufferReader(r), compression='zstd').read()
        x = pq.read_table(io.BytesIO(r), columns=['received_time', 'trade_time', 'trade_id', 'price', 'quantity', 'is_buyer_maker']).to_pydict()
        rows += zip(x['trade_time'], x['trade_id'], x['is_buyer_maker'], map(float, x['price']), map(float, x['quantity']), x['received_time'])
    rows.sort(key=lambda r: r[0])
    out, seen = [], set()
    for t, i, sold, p, q, rec in rows:
        if (t, i) not in seen:
            seen.add((t, i))
            out.append((t, p, sold, p * q, (rec - t * 1_000_000) / 1e6))
    return out


def ticks(coin, a, b):
    out = []
    for d in range(a // DAY, b // DAY + 1):
        date = (dt.date(1970, 1, 1) + dt.timedelta(days=d)).isoformat()
        x = read_day_file(f'/data/p42-tk599/tick-store/{coin}/{coin}-{date}.tk', d)
        if x is None:
            continue
        t, p, _, buy = x
        out += [(int(t[k]), int(p[k]) / 1e8, not bool(buy[k])) for k in range(len(t)) if a <= t[k] < b]
    return out


def last(rows, keep):
    for r in reversed(rows):
        if keep(r):
            return r
    return None


def replay(cell, coin, T, want):
    measured = cell == 'measured'
    direction = float(want['dir'])
    sym = NAMES[coin]
    h = T // HOUR
    hours = [h - 1, h, h + 1]
    by = vendor('bybit', sym, hours)
    vbn = vendor('binance_futures', coin, hours)
    bn = ticks(coin, T - 2 * HOUR, (h + 2) * HOUR)

    def calm(v):
        a = [r[4] for r in v if T - 300_000 <= r[0] < T - 5_000]
        return statistics.median(a) if len(a) >= 5 else None

    base_by, base_bn = calm(by), calm(vbn)
    lat_by = lambda r: max(0.0, r[4] - base_by) if measured else 0.0

    def lat_bn(r):
        if not measured:
            return 0.0
        at = [v for v in vbn if v[0] == r[0]]
        pick = [v for v in at if abs(v[1] - r[1]) < 5e-9 and v[2] == r[2]] or [v for v in at if abs(v[1] - r[1]) < 5e-9] or at
        return max(0.0, min(v[4] for v in pick) - base_bn)

    enter_sold, leave_sold = direction < 0, direction > 0
    # the trigger: the first print of the ms T that has moved and leaves a gap
    found = None
    for i, r in enumerate(bn):
        if r[0] != T:
            continue
        ref = last(bn[:i], lambda x: x[0] <= T - 1000)
        move = r[1] / ref[1] - 1
        if direction * move < 0.025 - 1e-12:
            continue
        ref_t = ref[0]
        ratios = []
        import bisect
        bt, yt = [x[0] for x in bn], [x[0] for x in by]
        for k in range(601):
            s = ref_t - 600_000 + k * 1000
            a, b = bisect.bisect_right(bt, s), bisect.bisect_right(yt, s - 1)
            if a and b and s - by[b - 1][0] < 900_000:
                ratios.append(bn[a - 1][1] / by[b - 1][1])
        st = statistics.median(ratios)
        known = T + lat_bn(r)
        en = last(by, lambda x: x[2] == enter_sold and x[0] + 1 + lat_by(x) <= known + 1e-12)[1]
        le = last(bn[:i + 1], lambda x: x[2] == leave_sold)[1]
        gap = direction * (le / (en * st) - 1)
        if gap >= 0.005 - 1e-12:
            found = (st, le, en, gap, math.floor(known + 5), move)
            break
    st, le, en, gap, arrive, move = found
    lim = le * (1 - direction * 0.005)
    ok = lambda p: direction * (lim - p * st) >= -1e-12 * lim
    got = coins = 0.0
    for r in by:
        if arrive < r[0] <= arrive + 5 and r[2] == enter_sold and ok(r[1]) and got < 500:
            x = min(r[3], 500 - got)
            got += x
            coins += x / r[1]
    if got:
        kind, px = 'window', got / coins
    else:
        r = next((x for x in by if arrive < x[0] <= arrive + 1000 and x[2] == enter_sold), None)
        if r is None:
            kind, px = 'silent', math.nan
        elif ok(r[1]):
            kind, px, got = 'quote', r[1], min(r[3], 500)
        else:
            kind, px = 'worse', math.nan
    res = {'st': st, 'le': le, 'en': en, 'gap': gap, 'arrive': arrive, 'kind': kind, 'usd': got, 'px': px}
    if kind in ('window', 'quote'):
        end = (arrive // HOUR + 1) * HOUR
        if arrive % HOUR >= HOUR - 300_000 and any((x[0] // HOUR) == arrive // HOUR + 1 for x in by):
            end += HOUR
        told = [(x[0] + 1 + lat_by(x), x[0], 'y', x[1]) for x in by if arrive < x[0] < end and x[2] == leave_sold]
        told += [(x[0] + lat_bn(x), x[0], 'b', x[1]) for x in bn if arrive < x[0] < min(end, arrive + 200_000) and x[2] == leave_sold]
        told.sort(key=lambda x: x[0])
        eb = px * st
        gap_e = direction * (le / eb - 1)
        held, k = {}, 0
        how = 'o'
        while k < len(told):
            ms = math.floor(told[k][0])
            while k < len(told) and math.floor(told[k][0]) == ms:
                _, t, who, p = told[k]
                if who not in held or t >= held[who][0]:
                    held[who] = (t, p)
                k += 1
            b = 'b' in held and direction * (held['b'][1] / eb - 1) <= 1e-12
            a = 'b' in held and 'y' in held and direction * (held['b'][1] / (held['y'][1] * st) - 1) <= 1e-12
            c = 'y' in held and direction * (held['y'][1] * st / eb - 1) <= -gap_e + 1e-12
            if a or b or c:
                how = 'b' if b else 'a' if a else 'c'
                x = ms + 5
                ours = [r for r in by if r[2] == leave_sold]
                before = last(ours, lambda r: x - 1000 <= r[0] <= x)
                after = next((r for r in ours if x <= r[0] <= x + 1000), None)
                both = [r[1] for r in (before, after) if r]
                out = (min(both) if direction > 0 else max(both)) if both else math.nan
                res.update(how=how, call=ms, x=x, out=out)
                break
        if how == 'o':
            r = last(by, lambda r: arrive < r[0] < end and r[2] == leave_sold)
            res.update(how='o', call=end, x=r[0], out=r[1])
    return res


rows = list(csv.DictReader(open(sys.argv[1]), delimiter='\t'))
bad = 0
for arg in sys.argv[2:]:
    cell, coin, t = arg.split(':')
    want = next(r for r in rows if r['cell'] == cell and r['coin'] == coin and r['t'] == t)
    got = replay(cell, coin, int(t), want)
    diff = []
    for key, v in got.items():
        same = want[key] == v if isinstance(v, str) else (math.isnan(v) and math.isnan(float(want[key]))) or abs(float(want[key]) - v) <= 1e-9 * max(1.0, abs(v))
        if not same:
            diff.append(f'{key}: rust {want[key]} replay {v}')
    bad += bool(diff)
    print(cell, coin, t, 'dir', want['dir'], 'kind', got['kind'], 'exit', got.get('how'), 'arrive', got['arrive'] - int(t), 'x-arrive', got.get('x', got['arrive']) - got['arrive'], 'EQUAL' if not diff else diff)
print('differences in', bad, 'of', len(sys.argv) - 2)
