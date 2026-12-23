# Glue: the unit of each exchange's prints (TK-1125, H-513): the whole-hour totals of `other late` (units.tsv) against the exchange's own 1-hour candle. Public endpoints, no key.
# python3 late_units_check.py units.tsv
import csv, json, sys, urllib.request, time

def get(url, body=None):
    req = urllib.request.Request(url, data=None if body is None else json.dumps(body).encode(), headers={'User-Agent': 'unit-check', 'Content-Type': 'application/json'})
    for i in range(3):
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                return json.load(r)
        except Exception as e:
            err = e; time.sleep(2)
    return {'error': str(err)}

lighter = None
def candle(x, sym, h):
    """(base quantity, quote $) of the hour, or an error text"""
    global lighter
    a = h * 3600000
    try:
        if x == 'bybit':
            k = get(f'https://api.bybit.com/v5/market/kline?category=linear&symbol={sym}&interval=60&start={a}&end={a}')['result']['list'][0]
            return float(k[5]), float(k[6])
        if x == 'okx_futures':
            k = get(f'https://www.okx.com/api/v5/market/history-candles?instId={sym}&bar=1H&after={a + 3600000}&limit=1')['data'][0]
            assert int(k[0]) == a
            return float(k[6]), float(k[7])
        if x == 'bitget_futures':
            k = get(f'https://api.bitget.com/api/v2/mix/market/history-candles?symbol={sym}&productType=usdt-futures&granularity=1H&endTime={a + 3600000}&limit=1')['data'][-1]
            assert int(k[0]) == a
            return float(k[5]), float(k[6])
        if x == 'aster_futures':
            k = get(f'https://fapi.asterdex.com/fapi/v1/klines?symbol={sym}&interval=1h&startTime={a}&limit=1')[0]
            assert int(k[0]) == a
            return float(k[5]), float(k[7])
        if x == 'hyperliquid_futures':
            k = get('https://api.hyperliquid.xyz/info', {'type': 'candleSnapshot', 'req': {'coin': sym, 'interval': '1h', 'startTime': a, 'endTime': a + 3599999}})[0]
            assert int(k['t']) == a
            return float(k['v']), None
        if x == 'lighter':
            if lighter is None:
                lighter = {m['symbol']: m['market_id'] for m in get('https://mainnet.zklighter.elliot.ai/api/v1/orderBooks')['order_books']}
            r = get(f'https://mainnet.zklighter.elliot.ai/api/v1/candlesticks?market_id={lighter[sym]}&resolution=1h&start_timestamp={a // 1000}&end_timestamp={a // 1000 + 3599}&count_back=1')
            k = r['candlesticks'][-1]
            return float(k.get('volume0', k.get('v'))), float(k.get('volume1', k.get('V')))
    except Exception as e:
        return f'{type(e).__name__}: {e}'[:120]

for r in csv.DictReader(open(sys.argv[1]), delimiter='\t'):
    c = candle(r['exchange'], r['symbol'], int(r['hour']))
    if isinstance(c, str):
        print(r['exchange'], r['symbol'], r['hour'], 'no candle', c)
        continue
    base, quote = c
    print(r['exchange'], r['symbol'], r['hour'], 'size', r['contract_size'], 'ours/candle: quantity %.4f' % (float(r['coins_or_units']) / base if base else float('nan')),
          '$ %.4f' % (float(r['usd']) / quote) if quote else '$ -')
    time.sleep(0.3)
