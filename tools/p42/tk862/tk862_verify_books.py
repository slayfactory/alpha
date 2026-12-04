#!/usr/bin/env python3
"""TK-862: data check of the tick files (data/book) against the page's minute files of the same trades. srv only (reads /data/pages/ml/data).

  python3 -I tk862_verify_books.py <page data dir, e.g. /data/pages/ml/data> <trades-sub, e.g. trades-b25> [out.json]

For every trade of the index: its book file exists and is the trade's own (sym, entry_ms, lo ≤ signal ≤ entry ≤ exit ≤ hi), has ticks inside entry … exit; the ticks of every
full minute of the window rebuild the minute kline (high / low / close — exact, the share of minutes is reported); no two trades share tick data or minute data (md5)."""
import hashlib, json, os, sys


def decode_min(j):
    gap = set(j['g']); step = j['tick'] / 1e8; bars = [None] * j['n']; prev = 0
    for k in range(j['n']):
        if k in gap: continue
        o = prev + j['o'][k]; c = o + j['c'][k]; hi = max(o, c) + j['h'][k]; lo = min(o, c) - j['l'][k]; prev = c
        bars[k] = (o * step, hi * step, lo * step, c * step)
    return bars


def decode_book(j):
    n = j['tr']['n']; g = j['tr']['g']; t = []; p = []; tt = j['lo']; pp = j['tr']['px0']
    for i in range(n):
        tt += j['tr']['t'][i]; pp += j['tr']['p'][i] * g; t.append(tt); p.append(pp / 1e8)
    return t, p


def main():
    root, sub = sys.argv[1], sys.argv[2]
    idx = json.load(open(os.path.join(root, sub, 'index.json'), encoding='utf-8')); ci = {c: i for i, c in enumerate(idx['cols'])}
    res = {'trades': len(idx['trades']), 'no_file': [], 'bad_own': [], 'no_ticks_in_trade': [], 'min_cmp': [], 'dup_ticks': [], 'dup_minutes': [], 'live': 0}
    seen_t, seen_m = {}, {}
    for r in idx['trades']:
        i, sym, em, xm = r[ci['i']], r[ci['sym']], r[ci['entry_ms']], r[ci['exit_ms']]
        f = os.path.join(root, 'book', '%s-%d.json' % (sym, em))
        if not os.path.exists(f): res['no_file'].append((i, sym)); continue
        b = json.load(open(f, encoding='utf-8')); m = json.load(open(os.path.join(root, sub, '%d.json' % i), encoding='utf-8'))
        res['live'] += bool(b.get('live'))
        if not (b['sym'] == sym and b['entry_ms'] == em and b['lo'] <= b['signal_ms'] <= em and xm <= b['hi']): res['bad_own'].append((i, sym))
        t, p = decode_book(b)
        if not t or not any(em <= x <= xm for x in t): res['no_ticks_in_trade'].append((i, sym, len(t)))
        h = hashlib.md5(json.dumps(b['tr'], sort_keys=True).encode()).hexdigest()
        if h in seen_t: res['dup_ticks'].append((seen_t[h], i))
        seen_t[h] = i
        hm = hashlib.md5(json.dumps([m['t0'], m['n'], m['o'], m['h'], m['l'], m['c'], m['q']]).encode()).hexdigest()
        if hm in seen_m: res['dup_minutes'].append((seen_m[hm], i))
        seen_m[hm] = i
        bars = decode_min(m); t0 = m['t0']; mins = {}
        for x, y in zip(t, p):
            k = x // 60000
            a = mins.get(k)
            if a is None: mins[k] = [y, y, y, y]
            else:
                if y > a[1]: a[1] = y
                if y < a[2]: a[2] = y
                a[3] = y
        lo_k, hi_k = b['lo'] // 60000 + 1, b['hi'] // 60000 - 1      # full minutes of the window only
        tot = eq = 0
        for k, a in mins.items():
            if not (lo_k <= k <= hi_k): continue
            kk = k - t0 // 60000
            if not (0 <= kk < len(bars)) or bars[kk] is None: continue
            tot += 1; kb = bars[kk]
            if abs(a[1] - kb[1]) <= 1e-9 * kb[1] and abs(a[2] - kb[2]) <= 1e-9 * kb[2] and abs(a[3] - kb[3]) <= 1e-9 * kb[3]: eq += 1
        res['min_cmp'].append((i, sym, tot, eq))
    tot = sum(x[2] for x in res['min_cmp']); eq = sum(x[3] for x in res['min_cmp'])
    worst = sorted((x for x in res['min_cmp'] if x[2]), key=lambda x: x[3] / x[2])[:8]
    print(json.dumps({'trades': res['trades'], 'no_file': len(res['no_file']), 'bad_own': len(res['bad_own']), 'no_ticks_in_trade': len(res['no_ticks_in_trade']), 'dup_ticks': len(res['dup_ticks']),
                      'dup_minutes': len(res['dup_minutes']), 'live_files': res['live'], 'minutes_compared': tot, 'minutes_equal': eq, 'share': round(eq / tot, 5) if tot else None,
                      'worst': worst, 'no_file_list': res['no_file'][:10], 'bad_own_list': res['bad_own'][:10], 'no_ticks_list': res['no_ticks_in_trade'][:10]}, ensure_ascii=False))
    if len(sys.argv) > 3: json.dump(res, open(sys.argv[3], 'w'), ensure_ascii=False)


main()
