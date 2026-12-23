# Glue: independent check by hand of `alpha-wickentry other mark|read` (TK-1125, PS-1517); nothing rests on it.
# python3 other_exchange_check.py /data/tk1125/other-exchange [dumped event ids]
import csv, sys, bisect, statistics as st, datetime as dt

P = sys.argv[1]
def rows(f): return list(csv.DictReader(open(P + '/' + f), delimiter='\t'))
orders = {r['order']: r for r in rows('events/orders.tsv')}
lots = rows('events/lots.tsv')
money = {r['lot']: r for r in rows('events/money.tsv')}
marks = {r['event']: r for r in rows('marks/marks.tsv')}
events = {r['event']: r for r in rows('events/events.tsv')}

def clean(m): return m['listed'] == '1' and m['no_file'] == '0' and m['holed'] == '0' and m['silent'] == '0' and m['bad_ref'] == '0'
def month(t): return dt.datetime.fromtimestamp(int(t) / 1000, dt.timezone.utc).month

# 1. the test: fine lots, R less the mean of side x month, `both` under one half against the rest
S = []
for l in lots:
    o = orders[l['order']]; m = marks[o['event']]
    if l['fine'] != '1' or not clean(m) or m['both'] == '-':
        continue
    S.append(((o['sd'], month(l['t_in_ms'])), float(m['both']) < 0.5, float(money[l['lot']]['usd']) / 5))
mean = {k: st.mean(r for s, _, r in S if s == k) for k in {s for s, _, _ in S}}
for u in (True, False):
    g = [r for _, x, r in S if x == u]
    print('under' if u else 'over', len(g) / 4, round(st.mean(g), 4))
print('demeaned difference', round(st.mean(r - mean[s] for s, x, r in S if x) - st.mean(r - mean[s] for s, x, r in S if not x), 4))

# 2. the base: share of ALL fine lots whose price went that far our way
mfe = [float(money[l['lot']]['mfe_pct']) for l in lots if l['fine'] == '1']
print('base share at 0.2 / 0.5 / 1 %', [round(sum(x >= d for x in mfe) / len(mfe), 3) for d in (0.2, 0.5, 1.0)])

# 3. the rule, age 40: orders not sent, orders taken back, the R of the lots that go (fine step)
ns, tb = set(), set()
for k, o in orders.items():
    u = marks[o['event']]['u_ms']
    if o['fine'] != '1' or u == '-':
        continue
    send, u = int(events[o['event']]['t_send_ms']), int(u)
    if send >= u + 40:
        ns.add(k)
    elif o['gone'] == 'filled' and int(o['t_gone_ms']) >= u + 44:
        tb.add(k)
R = [float(money[l['lot']]['usd']) / 5 for l in lots if l['order'] in ns | tb]
print('not sent', len(ns) / 4, 'taken back', len(tb) / 4, 'lots', len(R) / 4, 'R', round(sum(R) / 4, 4))
print('gone values', sorted({o['gone'] for o in orders.values()}))

# 3b. the 90 % row, all fine lots Bybit answers: target = Bybit 40 ms old less the standing difference, share of lots whose price got there
far = []
for l in lots:
    o = orders[l['order']]; m = marks[o['event']]
    if l['fine'] != '1' or not clean(m) or m['known_px'] == '-' or m['ratio_40'] == '-':
        continue
    dist = int(o['sd']) * (float(m['known_px']) * (1 + float(m['ratio_40']) / 100) / float(l['p_in']) - 1) * 100
    if dist >= 0.1:
        far.append((dist, float(money[l['lot']]['mfe_pct'])))
print('90 % row: far lots', len(far) / 4, 'share reached', round(sum(x >= d for d, x in far) / len(far), 4), 'median distance', round(st.median(d for d, _ in far), 4),
      'base share at the same distances', round(st.mean(sum(x >= d for x in mfe) / len(mfe) for d, _ in far), 4))

# 4. the marks of the dumped events from their two series
def series(i, n):
    a = [l.split('\t') for l in open(f'{P}/hand/{i}-{n}.tsv').read().split('\n')[1:] if l]
    return [int(x[0]) for x in a], [float(x[1]) for x in a]
def last(s, t):
    i = bisect.bisect_right(s[0], t)
    return s[1][i - 1] if i else None
def span(s, after, to): return range(bisect.bisect_right(s[0], after), bisect.bisect_right(s[0], to))
for i in sys.argv[2:]:
    e, m = events[i], marks[i]
    bn, by = series(i, 'bn'), series(i, 'by')
    tref, send, end = int(m['t_ref_ms']), int(m['t_send_ms']), int(m['end_ms'])
    ref, ext = float(e['ref_price']), float(e['extreme'])
    d = 1 if ext >= ref else -1
    blow, base = abs(ext / ref - 1), last(by, tref)
    move = lambda s, b, to: max([0.0] + [d * (s[1][j] / b - 1) for j in span(s, tref, to)])
    both = move(by, base, send) / blow
    ours = move(bn, ref, send - 40)
    bk = move(by, base, send - 40) / ours if ours >= blow / 2 * (1 - 1e-9) else None
    u = next((by[0][j] for j in span(by, tref, end) if d * (by[1][j] / base - 1) >= blow / 2 * (1 - 1e-9)), None)
    te = int(m['t_e_ms'])
    gap = d * (ext / last(by, te - 40) - 1) * 100
    diff = [d * (last(bn, t) / last(by, t - 40) - 1) * 100 for t in range(tref - 600000, tref + 1, 1000)
            if last(bn, t) is not None and last(by, t - 40) is not None]
    mine = dict(ref=last(bn, int(e['t_blow_ms']) - 1000), both=both, both_known_40=bk, own_move=move(by, base, send - 40),
                u_ms=u, gap_40=gap, standing_40=st.median(diff))
    stored = dict(ref=ref, **{k: m[k] for k in mine if k != 'ref'})
    bad = [k for k, v in mine.items() if not (stored[k] == '-' and v is None) and (v is None or stored[k] == '-' or abs(float(stored[k]) - v) > 1e-6)]
    print('event', i, m['coin'], 'both', round(both, 3), 'u-send', None if u is None else u - send, 'differs', bad, [(k, mine[k], stored[k]) for k in bad])
print('orders whose own send differs from the event send', sum(abs(int(o['t_order_ms']) - 4 - int(events[o['event']]['t_send_ms'])) > 0 for o in orders.values()), 'of', len(orders))
