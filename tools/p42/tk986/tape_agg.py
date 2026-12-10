#!/usr/bin/env python3
"""TK-986 part 04 (tape + counts): the PC-side aggregation of the srv outputs (read-only, csv module, no pandas). One function per table of docs/findings/tk986-parts/04-tape-counts.md.

  python3 tape_agg.py <name> <dir>      dir holds copies of: store_scan.csv ev_counts.csv tape_blind_days.csv contracts.csv symbols-crypto.txt (from srv /data/tk986/out/ and /data/p42-tk621/universe/)
  names: store_monthly, store_sizes, store_zip, store_budget, counts_dist, counts_zero, blind_days
"""
import sys

def store_monthly(D):
    """monthly coverage of the tick stores (store_scan.csv deduplicated on (sym, date), c539 vs the rest, holes, rows / GB)"""
    import csv, collections, sys, datetime as dt
    import re
    c539 = set(re.split(r'[,\s]+', open(D + '/symbols-crypto.txt').read().strip()))
    print('c539', len(c539))
    raw = list(csv.DictReader(open(D + '/store_scan.csv')))
    seen = {}
    ovl_same = 0; ovl_diff = 0
    for r in raw:
        k = (r['sym'], r['date'])
        if k in seen:
            if seen[k]['rows'] == r['rows'] and seen[k]['size'] == r['size']:
                ovl_same += 1
            else:
                ovl_diff += 1
        else:
            seen[k] = r
    print('unique', len(seen), 'dup same', ovl_same, 'dup diff', ovl_diff)
    rows = list(seen.values())
    rows_t = sum(int(r['rows']) for r in rows); sz_t = sum(int(r['size']) for r in rows)
    print('unique totals: rows G %.2f size GB %.1f B/row %.3f' % (rows_t / 1e9, sz_t / 1e9, sz_t / rows_t))
    print('dates', min(r['date'] for r in rows), max(r['date'] for r in rows), 'coins', len({r['sym'] for r in rows}), 'in c539', len({r['sym'] for r in rows} & c539))
    print('c539 coins with no file at all:', sorted(c539 - {r['sym'] for r in rows}))

    def mdays(m):
        y, mo = int(m[:4]), int(m[5:])
        a = dt.date(y, mo, 1)
        b = dt.date(y + (mo == 12), (mo % 12) + 1, 1)
        first = max(a, dt.date(2025, 6, 28)); last = min(b - dt.timedelta(days=1), dt.date(2026, 11, 13))
        return (last - first).days + 1

    mon = collections.defaultdict(lambda: dict(cd=0, c=0, n=0, rows=0, sz=0, coins=set(), ccoins=set(), ncoins=set(), rc=[]))
    for r in rows:
        m = r['date'][:7]; x = mon[m]
        x['cd'] += 1; x['rows'] += int(r['rows']); x['sz'] += int(r['size']); x['coins'].add(r['sym'])
        if r['sym'] in c539:
            x['c'] += 1; x['ccoins'].add(r['sym']); x['rc'].append(int(r['rows']))
        else:
            x['n'] += 1; x['ncoins'].add(r['sym'])
    print('| month | days | coin-days in store | c539 coin-days | share of 539 x days | coins in store | c539 coins | non-c539 coins | non-c539 share of coin-days | rows G | GB |')
    print('|---|---|---|---|---|---|---|---|---|---|---|')
    tot = collections.Counter()
    for m in sorted(mon):
        x = mon[m]; d = mdays(m)
        print('| %s | %d | %d | %d | %.3f | %d | %d | %d | %.3f | %.2f | %.1f |' % (m, d, x['cd'], x['c'], x['c'] / (539 * d), len(x['coins']), len(x['ccoins']), len(x['ncoins']), x['n'] / x['cd'], x['rows'] / 1e9, x['sz'] / 1e9))
    # rows per coin-day distribution per month (c539)
    print()
    print('| month | rows per c539 coin-day p5 / p50 / p95 / p99 (k) | size per coin-day p50 MB |')
    import statistics
    def pct(a, q):
        a = sorted(a); i = min(len(a) - 1, int(q * len(a))); return a[i]
    szm = collections.defaultdict(list)
    for r in rows:
        if r['sym'] in c539: szm[r['date'][:7]].append(int(r['size']))
    for m in sorted(mon):
        a = mon[m]['rc']
        print('| %s | %.0f / %.0f / %.0f / %.0f | %.2f |' % (m, pct(a, .05) / 1e3, pct(a, .5) / 1e3, pct(a, .95) / 1e3, pct(a, .99) / 1e3, pct(szm[m], .5) / 1e6))

    # per coin spans: first/last file, holes
    by = collections.defaultdict(list)
    for r in rows:
        by[r['sym']].append(r['date'])
    hole = []; first_after = 0; first_after_list = []
    span_cd = 0
    for s in c539:
        ds = sorted(by.get(s, []))
        if not ds: continue
        a = dt.date.fromisoformat(ds[0]); b = dt.date.fromisoformat(ds[-1])
        n = (b - a).days + 1
        if n != len(ds): hole.append((s, n - len(ds), ds[0], ds[-1]))
        if ds[0] > '2025-07-05': first_after += 1
    print('c539 coins with a hole inside span:', hole)
    print('c539 first file after 2025-07-05:', first_after, ' after 2025-06-28:', sum(1 for s in c539 if by.get(s) and min(by[s]) > '2025-06-28'))
    # non-c539 coins: last day distribution by month
    nc = {s: (min(v), max(v), len(v)) for s, v in by.items() if s not in c539}
    print('non-c539 coins', len(nc), 'coin-days', sum(v[2] for v in nc.values()))
    lastm = collections.Counter(v[1][:7] for v in nc.values())
    print('non-c539 last file month:', sorted(lastm.items()))


def store_sizes(D):
    """listing lag (contracts.csv onboard_date vs first file), low-row coin-days, span coin-days vs present"""
    import csv, collections, sys, datetime as dt, re
    c539 = set(re.split(r'[,\s]+', open(D + '/symbols-crypto.txt').read().strip()))
    seen = {}
    for r in csv.DictReader(open(D + '/store_scan.csv')):
        seen.setdefault((r['sym'], r['date']), r)
    by = collections.defaultdict(dict)
    for (s, d), r in seen.items():
        by[s][d] = r
    # AIA hole
    ds = sorted(by['AIAUSDT']); a = dt.date.fromisoformat(ds[0]); b = dt.date.fromisoformat(ds[-1])
    miss = [(a + dt.timedelta(days=i)).isoformat() for i in range((b - a).days + 1) if (a + dt.timedelta(days=i)).isoformat() not in by['AIAUSDT']]
    print('AIA missing', len(miss), miss[0], miss[-1])
    # contracts
    con = {r['symbol']: r for r in csv.DictReader(open(D + '/contracts.csv'))}
    print('contracts', len(con), 'c539 in contracts', len(c539 & set(con)))
    r0 = con['BTCUSDT']; print(r0)
    # onboard vs first file
    lag = []; early_but_late = []
    for s in sorted(c539):
        ob = con[s]['onboard_date']; fd = min(by[s]); ld = max(by[s])
        if ob > '2025-06-28':
            lag.append((s, ob, fd, (dt.date.fromisoformat(fd) - dt.date.fromisoformat(ob)).days))
        elif fd > '2025-07-05':
            early_but_late.append((s, ob, fd))
    print('onboarded after 2025-06-28:', len(lag), 'lag days dist:', collections.Counter(min(x[3], 10) for x in lag))
    print('onboard <=2025-06-28 but first file later than 07-05:', len(early_but_late), early_but_late[:10])
    print('lag>=3:', [x for x in lag if x[3] >= 3][:20])
    # last file vs last_agg_day
    late_end = [(s, con[s]['last_agg_day'], max(by[s])) for s in c539 if con[s]['last_agg_day'] != max(by[s])]
    print('last_agg_day != last store day:', len(late_end), late_end[:15])
    # zip bytes per coin-day, window 07-01..11-13 2026
    agg_gb = sum(float(con[s]['agg_gb']) for s in c539); agg_days = sum(int(con[s]['agg_days']) for s in c539)
    print('c539 agg_gb', agg_gb, 'agg_days', agg_days, 'MB per coin-day', agg_gb * 1024 / agg_days)
    # .tk per coin-day in the same window
    tk_b = 0; tk_n = 0
    for s in c539:
        for d, r in by[s].items():
            if '2026-07-01' <= d <= '2026-11-13':
                tk_b += int(r['size']); tk_n += 1
    print('tk coin-days in window', tk_n, 'agg_days', agg_days, 'tk GB', tk_b / 1e9, 'MB per coin-day', tk_b / tk_n / 1e6, 'zip/tk', agg_gb * 1024 ** 3 / tk_b)
    # low-row coin-days per month (c539)
    lo = collections.defaultdict(lambda: [0, 0, 0, 0])
    for (s, d), r in seen.items():
        if s not in c539: continue
        n = int(r['rows']); x = lo[d[:7]]; x[0] += 1
        if n < 1000: x[1] += 1
        if n < 5000: x[2] += 1
        if n < 10000: x[3] += 1
    print('| month | c539 coin-days | rows < 1k | < 5k | < 10k |')
    for m in sorted(lo):
        x = lo[m]; print('| %s | %d | %.4f | %.3f | %.3f |' % (m, x[0], x[1] / x[0], x[2] / x[0], x[3] / x[0]))
    # onboarded in the month: coins new in a month (first file in that month)
    first = collections.Counter(min(by[s])[:7] for s in c539)
    print('c539 coins by first-file month:', sorted(first.items()))
    # per coin-day days present (store) vs listing days: per month, days coin was listed (first file <= day <= last file) vs present
    lst = collections.defaultdict(lambda: [0, 0])
    for s in c539:
        ds = sorted(by[s]); a = dt.date.fromisoformat(ds[0]); b = dt.date.fromisoformat(ds[-1])
        cur = a
        while cur <= b:
            m = cur.isoformat()[:7]; lst[m][0] += 1
            if cur.isoformat() in by[s]: lst[m][1] += 1
            cur += dt.timedelta(days=1)
    print('span coin-days vs present (c539 inside own span):', {m: (v[0], v[1]) for m, v in sorted(lst.items())})


def store_zip(D):
    """zip (contracts.csv agg_gb / agg_days) vs .tk bytes per coin-day, window 2026-06-17 .. 2026-11-13"""
    import csv, collections, sys, datetime as dt, re
    c539 = set(re.split(r'[,\s]+', open(D + '/symbols-crypto.txt').read().strip()))
    seen = {}
    for r in csv.DictReader(open(D + '/store_scan.csv')):
        seen.setdefault((r['sym'], r['date']), r)
    con = {r['symbol']: r for r in csv.DictReader(open(D + '/contracts.csv'))}
    tk_b = 0; tk_n = 0; rows = 0
    for (s, d), r in seen.items():
        if s in c539 and '2026-06-17' <= d <= '2026-11-13':
            tk_b += int(r['size']); tk_n += 1; rows += int(r['rows'])
    agg_gb = sum(float(con[s]['agg_gb']) for s in c539); agg_days = sum(int(con[s]['agg_days']) for s in c539)
    print('window 06-17..11-13: store coin-days', tk_n, 'listing agg_days', agg_days, 'tk GB', tk_b / 1e9, 'zip GB (agg_gb)', agg_gb, 'zip MB/coin-day', agg_gb * 1000 / agg_days, 'tk MB/coin-day', tk_b / tk_n / 1e6, 'zip/tk', agg_gb * 1e9 / tk_b, 'rows/coin-day', rows / tk_n)
    # BTC
    for s in ('BTCUSDT', 'ETHUSDT', 'SOLUSDT', 'DOGEUSDT', 'ATOMUSDT'):
        v = [(int(r['rows']), int(r['size'])) for (ss, d), r in seen.items() if ss == s and '2026-06-17' <= d <= '2026-11-13']
        print(s, len(v), 'rows/day', sum(x[0] for x in v) / len(v), 'tk MB/day', sum(x[1] for x in v) / len(v) / 1e6, 'agg_gb', con[s]['agg_gb'], con[s]['agg_days'], 'zip MB/day', float(con[s]['agg_gb']) * 1000 / int(con[s]['agg_days']))
    # agg_gb distribution per coin per day
    per = sorted(float(con[s]['agg_gb']) * 1000 / int(con[s]['agg_days']) for s in c539 if int(con[s]['agg_days']) > 0)
    print('zip MB/coin-day per coin: p5 %.2f p50 %.2f p95 %.2f max %.2f' % (per[int(.05 * len(per))], per[len(per) // 2], per[int(.95 * len(per))], per[-1]))
    # per-day total: tk bytes for all c539 coins per day in last 30 days of window
    day = collections.Counter(); dn = collections.Counter()
    for (s, d), r in seen.items():
        if s in c539 and '2026-10-01' <= d <= '2026-11-13':
            day[d] += int(r['size']); dn[d] += 1
    v = sorted(day.values())
    print('c539 tk bytes per day 10-01..11-13: p5 %.0f MB p50 %.0f MB p95 %.0f MB' % (v[int(.05 * len(v))] / 1e6, v[len(v) // 2] / 1e6, v[int(.95 * len(v))] / 1e6))
    print('c539 tk bytes per month (store): ', {m: round(sum(int(r['size']) for (s, d), r in seen.items() if s in c539 and d[:7] == m) / 1e9, 2) for m in ('2026-07', '2026-08', '2026-09', '2026-10')})


def store_budget(D):
    """c539 vs non-c539 rows / bytes, byte concentration by coin, bytes per day, cascade-day rows of five coins"""
    import csv, collections, sys, re
    c539 = set(re.split(r'[,\s]+', open(D + '/symbols-crypto.txt').read().strip()))
    seen = {}
    for r in csv.DictReader(open(D + '/store_scan.csv')):
        seen.setdefault((r['sym'], r['date']), r)
    rows_c = sum(int(r['rows']) for (s, d), r in seen.items() if s in c539)
    sz_c = sum(int(r['size']) for (s, d), r in seen.items() if s in c539)
    n_c = sum(1 for (s, d) in seen if s in c539)
    rows_n = sum(int(r['rows']) for (s, d), r in seen.items() if s not in c539)
    sz_n = sum(int(r['size']) for (s, d), r in seen.items() if s not in c539)
    n_n = sum(1 for (s, d) in seen if s not in c539)
    print('c539: coin-days %d rows %.2f G size %.1f GB ; non-c539: coin-days %d rows %.2f G size %.1f GB' % (n_c, rows_c / 1e9, sz_c / 1e9, n_n, rows_n / 1e9, sz_n / 1e9))
    # byte concentration by coin
    bc = collections.Counter()
    for (s, d), r in seen.items():
        bc[s] += int(r['size'])
    a = sorted(bc.values(), reverse=True); t = sum(a)
    print('coins', len(a), 'top1 %.3f top10 %.3f top20 %.3f top 10%% (%d) %.3f top 50%% %.3f' % (a[0] / t, sum(a[:10]) / t, sum(a[:20]) / t, len(a) // 10, sum(a[:len(a) // 10]) / t, sum(a[:len(a) // 2]) / t))
    print('top 10 by bytes', [(s, round(b / 1e9, 2)) for s, b in bc.most_common(10)])
    # per-day bytes
    day = collections.Counter(); dn = collections.Counter()
    for (s, d), r in seen.items():
        day[d] += int(r['size']); dn[d] += 1
    for d in ('2025-10-10', '2025-10-11', '2025-11-05', '2026-03-12', '2026-09-12', '2026-11-13'):
        print(d, 'coin-days', dn[d], 'tk MB', round(day[d] / 1e6))
    v = sorted(day[d] for d in day if '2025-07-01' <= d <= '2026-11-13')
    print('all-store tk MB per day p5 %.0f p50 %.0f p95 %.0f max %.0f (n days %d)' % (v[int(.05 * len(v))] / 1e6, v[len(v) // 2] / 1e6, v[int(.95 * len(v))] / 1e6, v[-1] / 1e6, len(v)))
    mx = max(day, key=day.get); print('max day', mx, day[mx] / 1e6)
    # cascade day rows for 5 coins from ev_counts
    ev = list(csv.DictReader(open(D + '/ev_counts.csv')))
    for s in ('BTCUSDT', 'ETHUSDT', 'SOLUSDT', 'DOGEUSDT', 'ATOMUSDT'):
        for r in ev:
            if r['sym'] == s and r['date'] in ('2025-10-10', '2025-11-05'):
                print(s, r['date'], 'rows', r['rows'], 'wick', int(r['wick_up']) + int(r['wick_dn']), 'brk', int(r['brk_up']) + int(r['brk_dn']), 'fail', int(r['fail_up']) + int(r['fail_dn']), 'sweep20', int(r['sweep_buy']) + int(r['sweep_sell']), 'abs', r['abs_win'], '/', r['abs_eval'])
    for r in ev:
        if r['sym'] == 'BTCUSDT_3sigma' and r['date'] in ('2025-10-10', '2025-10-11', '2025-11-05', '2025-11-21'):
            print('BTC 3sigma', r['date'], r['btc_up'], r['btc_dn'], r['btc_n'])
    # sec rows stats: share of seconds with rows? per month
    print('seconds with rows per coin-day (mean) sample:', sum(int(r['sec_rows']) for r in ev if r['sym'] != 'BTCUSDT_3sigma') / sum(1 for r in ev if r['sym'] != 'BTCUSDT_3sigma'))


def counts_dist(D):
    """ev_counts.csv: per coin-day distributions, pilot-window concentration, per-month inferred counts"""
    import csv, collections, sys, statistics
    rows = list(csv.DictReader(open(D + '/ev_counts.csv')))
    cols = [c for c in rows[0] if c not in ('sym', 'date')]
    coin = [r for r in rows if r['sym'] != 'BTCUSDT_3sigma']
    btc = {r['date']: r for r in rows if r['sym'] == 'BTCUSDT_3sigma'}
    def I(r, c): return int(r[c])
    def pct(a, q):
        a = sorted(a)
        if not a: return float('nan')
        return a[min(len(a) - 1, int(q * len(a)))]
    print('coin-days', len(coin), 'days', len({r['date'] for r in coin}))
    # per coin-day distributions, all sampled days
    def dist(name, vals):
        nz = sum(1 for v in vals if v == 0) / len(vals)
        print('%-26s n %6d  mean %9.2f  p5 %7.1f p50 %7.1f p95 %8.1f p99 %8.1f  zero-share %.3f' % (name, len(vals), sum(vals) / len(vals), pct(vals, .05), pct(vals, .5), pct(vals, .95), pct(vals, .99), nz))
    dist('wicks (up+dn) / coin-day', [I(r, 'wick_up') + I(r, 'wick_dn') for r in coin])
    dist('break starts / coin-day', [I(r, 'brk_up') + I(r, 'brk_dn') for r in coin])
    dist('failed breaks / coin-day', [I(r, 'fail_up') + I(r, 'fail_dn') for r in coin])
    dist('sweeps 20bps / coin-day', [I(r, 'sweep_buy') + I(r, 'sweep_sell') for r in coin])
    dist('grp3 / coin-day', [I(r, 'grp3_buy') + I(r, 'grp3_sell') for r in coin])
    ab = [I(r, 'abs_win') / I(r, 'abs_eval') for r in coin if I(r, 'abs_eval') > 0]
    print('absorption share per coin-day: n %d p5 %.3f p50 %.3f p95 %.3f ; coin-days with share > 0.10: %.3f ; abs_eval==0: %d' % (len(ab), pct(ab, .05), pct(ab, .5), pct(ab, .95), sum(1 for x in ab if x > 0.1) / len(ab), sum(1 for r in coin if I(r, 'abs_eval') == 0)))
    fl = [(I(r, 'fail_up') + I(r, 'fail_dn')) / (I(r, 'brk_up_eval') + I(r, 'brk_dn_eval')) for r in coin if I(r, 'brk_up_eval') + I(r, 'brk_dn_eval') >= 5]
    print('failed share per coin-day (>=5 evaluable): n %d p5 %.2f p50 %.2f p95 %.2f' % (len(fl), pct(fl, .05), pct(fl, .5), pct(fl, .95)))
    # wick rate per minute: wicks per coin-day / 1380 minutes
    w = [I(r, 'wick_up') + I(r, 'wick_dn') for r in coin]
    print('wick share of minutes (mean wicks / 1380):', sum(w) / len(w) / 1380)
    b = [I(r, 'brk_up') + I(r, 'brk_dn') for r in coin]
    print('break-start share of minutes:', sum(b) / len(b) / 1380)
    # pilot window days
    pil = sorted({r['date'] for r in coin if '2025-10-25' <= r['date'] <= '2025-11-30'})
    print('pilot days', len(pil), pil[0], pil[-1])
    byday = collections.defaultdict(collections.Counter)
    for r in coin:
        if r['date'] in pil:
            for c in ('wick_up', 'wick_dn', 'brk_up', 'brk_dn', 'sweep_buy', 'sweep_sell', 'abs_win'):
                byday[r['date']][c] += I(r, c)
    tot = {d: byday[d]['wick_up'] + byday[d]['wick_dn'] for d in pil}
    v = sorted(tot.values(), reverse=True)
    print('wicks per day over pilot: min %d p50 %d max %d  CV %.3f  top3 share %.3f (3/37 = %.3f)  top1 day %s' % (min(v), statistics.median(v), max(v), statistics.pstdev(v) / statistics.mean(v), sum(v[:3]) / sum(v), 3 / len(v), max(tot, key=tot.get)))
    print('days with wicks > 1.25 x median:', sum(1 for x in v if x > 1.25 * statistics.median(v)), ' > 1.5x:', sum(1 for x in v if x > 1.5 * statistics.median(v)))
    bt = {d: byday[d]['brk_up'] + byday[d]['brk_dn'] for d in pil}
    v2 = sorted(bt.values(), reverse=True)
    print('break starts per day pilot: min %d p50 %d max %d CV %.3f top3 share %.3f' % (min(v2), statistics.median(v2), max(v2), statistics.pstdev(v2) / statistics.mean(v2), sum(v2[:3]) / sum(v2)))
    sw = {d: byday[d]['sweep_buy'] + byday[d]['sweep_sell'] for d in pil}
    v3 = sorted(sw.values(), reverse=True)
    print('sweeps per day pilot: min %d p50 %d max %d CV %.3f top3 share %.3f' % (min(v3), statistics.median(v3), max(v3), statistics.pstdev(v3) / statistics.mean(v3), sum(v3[:3]) / sum(v3)))
    bs = {d: int(btc[d]['btc_up']) + int(btc[d]['btc_dn']) for d in pil}
    v4 = sorted(bs.values(), reverse=True)
    print('BTC 3sigma minutes per day pilot: min %d p50 %d max %d top3 share %.3f days with 0: %d  days with >= 30: %d ; list %s' % (min(v4), statistics.median(v4), max(v4), sum(v4[:3]) / sum(v4), sum(1 for x in v4 if x == 0), sum(1 for x in v4 if x >= 30), [bs[d] for d in pil]))
    # per-day wicks relation to BTC 3sigma
    import math
    xs = [tot[d] for d in pil]; ys = [bs[d] for d in pil]
    mx, my = statistics.mean(xs), statistics.mean(ys)
    cor = sum((a - mx) * (c - my) for a, c in zip(xs, ys)) / math.sqrt(sum((a - mx) ** 2 for a in xs) * sum((c - my) ** 2 for c in ys))
    print('corr(per-day wicks, per-day BTC 3sigma minutes) over pilot: %.2f' % cor)
    # per coin concentration, pilot
    pc = collections.Counter(); psw = collections.Counter(); pb = collections.Counter(); pcd = collections.Counter()
    for r in coin:
        if r['date'] in pil:
            pc[r['sym']] += I(r, 'wick_up') + I(r, 'wick_dn'); psw[r['sym']] += I(r, 'sweep_buy') + I(r, 'sweep_sell'); pb[r['sym']] += I(r, 'brk_up') + I(r, 'brk_dn'); pcd[r['sym']] += 1
    def conc(name, c):
        a = sorted(c.values(), reverse=True); t = sum(a); n = len(a)
        print('%s: coins %d, total %d, top10 coins %.3f, top 10%% of coins (%d) %.3f, coins with zero over their pilot days %d, per-coin-day mean p5/p50/p95' % (name, n, t, sum(a[:10]) / t, n // 10, sum(a[:n // 10]) / t, sum(1 for x in a if x == 0)))
    conc('wicks pilot', pc); conc('sweeps pilot', psw); conc('breaks pilot', pb)
    print('top 10 sweep coins:', psw.most_common(10))
    print('top 10 wick coins:', pc.most_common(10))
    pm = sorted(pc[s] / pcd[s] for s in pc)
    print('wicks per coin-day, per coin means: p5 %.1f p50 %.1f p95 %.1f max %.1f' % (pct(pm, .05), pct(pm, .5), pct(pm, .95), pm[-1]))
    # per month inferred events
    import datetime as dt
    mdays = {'2025-07': 31, '2025-08': 31, '2025-09': 30, '2025-10': 31, '2025-11': 30, '2025-12': 31, '2026-01': 31, '2026-02': 28, '2026-03': 31, '2026-04': 30, '2026-05': 31, '2026-06': 30, '2026-07': 31, '2026-08': 31, '2026-09': 30, '2026-10': 31, '2026-11': 13}
    byd = collections.defaultdict(collections.Counter); nco = collections.Counter()
    for r in coin:
        for c in ('wick_up', 'wick_dn', 'brk_up', 'brk_dn', 'fail_up', 'fail_dn', 'brk_up_eval', 'brk_dn_eval', 'sweep_buy', 'sweep_sell', 'abs_win', 'abs_eval'):
            byd[r['date']][c] += I(r, c)
        nco[r['date']] += 1
    mon = collections.defaultdict(list)
    for d in byd: mon[d[:7]].append(d)
    print('| month | sampled days | wicks min-max per sampled day | wicks / month (inferred) | break starts / month | failed breaks / month | absorption windows / month |')
    for m in sorted(mon):
        ds = mon[m]; n = len(ds)
        wk = [byd[d]['wick_up'] + byd[d]['wick_dn'] for d in ds]
        bk = sum(byd[d]['brk_up'] + byd[d]['brk_dn'] for d in ds) / n
        fk = sum(byd[d]['fail_up'] + byd[d]['fail_dn'] for d in ds) / n
        ab_ = sum(byd[d]['abs_win'] for d in ds) / n
        print('| %s | %d | %d - %d | %.0f | %.0f | %.0f | %.0f |' % (m, n, min(wk), max(wk), sum(wk) / n * mdays[m], bk * mdays[m], fk * mdays[m], ab_ * mdays[m]))
    # readable coins per day vs expected
    print('coins readable per sampled day: min %d max %d' % (min(nco.values()), max(nco.values())))


def counts_zero(D):
    """ev_counts.csv: zero-event coin-days (rows), seconds with rows, same-ms rows, blind-spot shares"""
    import csv, collections, sys
    rows = [r for r in csv.DictReader(open(D + '/ev_counts.csv')) if r['sym'] != 'BTCUSDT_3sigma']
    def I(r, c): return int(r[c])
    def pct(a, q):
        a = sorted(a); return a[min(len(a) - 1, int(q * len(a)))] if a else float('nan')
    for name, f in (('zero wicks', lambda r: I(r, 'wick_up') + I(r, 'wick_dn') == 0), ('zero break starts', lambda r: I(r, 'brk_up') + I(r, 'brk_dn') == 0), ('zero sweeps20', lambda r: I(r, 'sweep_buy') + I(r, 'sweep_sell') == 0), ('zero grp3', lambda r: I(r, 'grp3_buy') + I(r, 'grp3_sell') == 0)):
        z = [I(r, 'rows') for r in rows if f(r)]
        print(name, 'coin-days', len(z), 'share %.4f' % (len(z) / len(rows)), 'rows median %d p95 %d' % (pct(z, .5), pct(z, .95)))
    sr = [I(r, 'sec_rows') / 86400 for r in rows]
    print('share of seconds with >=1 row per coin-day: mean %.3f p5 %.3f p50 %.3f p95 %.3f p99 %.3f' % (sum(sr) / len(sr), pct(sr, .05), pct(sr, .5), pct(sr, .95), pct(sr, .99)))
    # coins by sec_rows share class
    print('coin-days with <10 %% of seconds holding a row: %.3f ; >90 %%: %.3f' % (sum(1 for x in sr if x < .1) / len(sr), sum(1 for x in sr if x > .9) / len(sr)))
    mx = [I(r, 'max_ms_rows') for r in rows]
    print('max rows in one ms per coin-day: p50 %d p95 %d p99 %d max %d' % (pct(mx, .5), pct(mx, .95), pct(mx, .99), max(mx)))
    mm = max(rows, key=lambda r: I(r, 'max_ms_rows')); print(mm['sym'], mm['date'], mm['max_ms_rows'])
    # mixed seconds by coin: top-20 rows vs rest, pooled
    tot = collections.Counter();
    for r in rows:
        for c in ('sec_rows', 'sec_mixed', 'rows', 'rows_mixed', 'rows_multi', 'sec_rng10', 'sec_rng10_hid', 'ms_groups'):
            tot[c] += I(r, c)
    print({k: v for k, v in tot.items()}, 'mixed sec share %.3f, rows in mixed %.3f, multi %.3f, rng10 %.4f hid %.3f' % (tot['sec_mixed'] / tot['sec_rows'], tot['rows_mixed'] / tot['rows'], tot['rows_multi'] / tot['rows'], tot['sec_rng10'] / tot['sec_rows'], tot['sec_rng10_hid'] / tot['sec_rng10']))
    # per coin-day distribution of mixed share
    ms = [I(r, 'sec_mixed') / I(r, 'sec_rows') for r in rows if I(r, 'sec_rows') > 0]
    print('mixed seconds share per coin-day: p5 %.3f p50 %.3f p95 %.3f' % (pct(ms, .05), pct(ms, .5), pct(ms, .95)))
    mh = [I(r, 'sec_rng10_hid') / I(r, 'sec_rng10') for r in rows if I(r, 'sec_rng10') >= 20]
    print('hidden path share among range>=10bps seconds per coin-day (n>=20 seconds): n %d p5 %.3f p50 %.3f p95 %.3f' % (len(mh), pct(mh, .05), pct(mh, .5), pct(mh, .95)))
    rm = [I(r, 'rows_multi') / I(r, 'rows') for r in rows]
    print('rows sharing ms share per coin-day: p5 %.3f p50 %.3f p95 %.3f' % (pct(rm, .05), pct(rm, .5), pct(rm, .95)))


def blind_days(D):
    """tape_blind_days.csv: tick classes, sweep definitions by tick class, first-touch seconds vs control"""
    import csv, collections, sys
    rows = list(csv.DictReader(open(D + '/tape_blind_days.csv')))
    cols = ['rows', 'ft', 'ft_both', 'ft_o25', 'ft_o50', 'ft_o100', 'ft_rng10', 'ft_rng10_hid', 'ft_one', 'c_n', 'c_both', 'c_o25', 'c_o50', 'c_o100', 'grp3', 'sw20', 'swt3', 'swt5', 'swt10']
    for r in rows:
        r['tb'] = float(r['tick_bps'])
        for c in cols: r[c] = int(r[c])
    def pct(a, q):
        a = sorted(a)
        return a[min(len(a) - 1, int(q * len(a)))] if a else float('nan')
    print('coin-days', len(rows))
    # tick classes
    def tc(x):
        return '<0.5' if x < 0.5 else '0.5-1' if x < 1 else '1-2' if x < 2 else '2-5' if x < 5 else '5-10' if x < 10 else '>=10'
    order = ['<0.5', '0.5-1', '1-2', '2-5', '5-10', '>=10']
    for day in sorted({r['date'] for r in rows}):
        sub = [r for r in rows if r['date'] == day]
        c = collections.Counter(tc(r['tb']) for r in sub)
        print(day, len(sub), 'tick bps classes', {k: c[k] for k in order}, 'tick bps p5/p50/p95/max %.2f %.2f %.2f %.2f' % (pct([r['tb'] for r in sub], .05), pct([r['tb'] for r in sub], .5), pct([r['tb'] for r in sub], .95), max(r['tb'] for r in sub)), 'zero tick', sum(1 for r in sub if r['tick_g'] == '0'))
    # sweep definitions by tick class (pooled days)
    print('\nSweep definitions per coin-day by tick class (pooled 4 days): coin-days; mean / zero-share')
    print('| tick class (bps) | coin-days | grp3 mean | sw20 mean (zero) | swt3 mean (zero) | swt5 mean (zero) | swt10 mean (zero) |')
    for k in order + ['all']:
        sub = [r for r in rows if k == 'all' or tc(r['tb']) == k]
        if not sub: continue
        n = len(sub)
        f = lambda c: '%.1f (%.3f)' % (sum(r[c] for r in sub) / n, sum(1 for r in sub if r[c] == 0) / n)
        print('| %s | %d | %.0f | %s | %s | %s | %s |' % (k, n, sum(r['grp3'] for r in sub) / n, f('sw20'), f('swt3'), f('swt5'), f('swt10')))
    # sweep definitions per day
    print('\nper day totals')
    for day in sorted({r['date'] for r in rows}):
        sub = [r for r in rows if r['date'] == day]
        print(day, {c: sum(r[c] for r in sub) for c in ('grp3', 'sw20', 'swt3', 'swt5', 'swt10')}, 'coin-days with swt5>=1: %.3f' % (sum(1 for r in sub if r['swt5'] > 0) / len(sub)), 'swt5 per coin-day p50 %d p95 %d p99 %d' % (pct([r['swt5'] for r in sub], .5), pct([r['swt5'] for r in sub], .95), pct([r['swt5'] for r in sub], .99)))
    # BTC ETH etc.
    for s in ('BTCUSDT', 'ETHUSDT', 'SOLUSDT', 'DOGEUSDT', 'ATOMUSDT'):
        for r in rows:
            if r['sym'] == s and r['date'] == '2025-11-05':
                print(s, 'tick_bps', r['tb'], {c: r[c] for c in ('rows', 'grp3', 'sw20', 'swt3', 'swt5', 'swt10', 'ft')})
    # first touch
    print('\nFirst touch seconds vs control')
    def fts(sub, label):
        ft = sum(r['ft'] for r in sub)
        if ft == 0:
            print(label, 'no ft'); return
        cn = sum(r['c_n'] for r in sub)
        print('| %s | %d | %d | %.3f / %.3f | %.3f / %.3f | %.3f / %.3f | %.3f / %.3f | %.3f | %.3f | %.3f |' % (label, len(sub), ft,
              sum(r['ft_both'] for r in sub) / ft, sum(r['c_both'] for r in sub) / cn,
              sum(r['ft_o25'] for r in sub) / ft, sum(r['c_o25'] for r in sub) / cn,
              sum(r['ft_o50'] for r in sub) / ft, sum(r['c_o50'] for r in sub) / cn,
              sum(r['ft_o100'] for r in sub) / ft, sum(r['c_o100'] for r in sub) / cn,
              sum(r['ft_one'] for r in sub) / ft, sum(r['ft_rng10'] for r in sub) / ft, sum(r['ft_rng10_hid'] for r in sub) / max(1, sum(r['ft_rng10'] for r in sub))))
    print('| group | coin-days | first-touch seconds | both sides: touch / control | opp burst >=25 %: touch / control | >=50 %: touch / control | >=100 %: touch / control | one row only | range >= 10 bps | of those path hidden |')
    for day in sorted({r['date'] for r in rows}):
        fts([r for r in rows if r['date'] == day], day)
    fts(rows, 'all 4 days')
    # by rows rank: top 20 by rows per day vs rest; by tick class
    top = []
    rest = []
    for day in sorted({r['date'] for r in rows}):
        sub = sorted([r for r in rows if r['date'] == day], key=lambda r: -r['rows'])
        top += sub[:20]; rest += sub[20:]
    fts(top, 'top 20 coins by rows (each day)'); fts(rest, 'other coins')
    for k in order:
        fts([r for r in rows if tc(r['tb']) == k], 'tick ' + k + ' bps')
    print('first-touch seconds per coin-day: mean %.2f p50 %d p95 %d' % (sum(r['ft'] for r in rows) / len(rows), pct([r['ft'] for r in rows], .5), pct([r['ft'] for r in rows], .95)))
    # second contents: share of seconds with rows (c_n relative)


if __name__ == "__main__":
    globals()[sys.argv[1]](sys.argv[2])
