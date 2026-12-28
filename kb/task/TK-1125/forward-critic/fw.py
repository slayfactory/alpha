"""H-619 critic: my own dealing of stored lots. Input: the lot dump of `reader.patch` (a lot a line, every stop's sale and every early take beside it).
Written from the page's rule text, not from the reader's code path: one 500 $ deposit a grid, a lot is refused when open $ + its $ > 500, a part's $ is free when it leaves."""
# Glue: reads a small text dump of finished lots made by the Rust reader; the page's own numbers are the gate, nothing is computed from prints or books here
import gzip, sys, random
from collections import defaultdict
MK = 1.4e-4
DAY = 86400000
STOPS = ['0/20', '0/100', '0/500', '+.25/100', '+.5/100', '+1/100', '-.25/100', '-.5/100', '-1/100', 'cross', 'next']
PLACES = ['1.5%', '2%', '2.5%', '3%', '1R', '1.5R', '2R', '3R', 'st1', 'st2', 'st3']
HOURS = [1, 2, 4, 8, 24]
MON = [(20454, 'Jan'), (20485, 'Feb'), (20513, 'Mar'), (20544, 'Apr'), (20574, 'May'), (20605, 'Jun'), (20635, 'Jul'), (20666, 'Aug'), (20727, 'Oct'), (20758, 'Nov'), (20788, 'Dec')]


def month(t):
    d = t // DAY
    return [n for a, n in MON if a <= d][-1]


def take(s):
    if not s:
        return None
    px, q = s.split('@')
    return float(px), [(int(a), float(b)) for a, b in (z.split(':') for z in q.split(','))] if q else []


def load(path):
    f = gzip.open(path, 'rt') if path.endswith('.gz') else open(path)
    head = f.readline().rstrip('\n').split('\t')
    out = {0: [], 1: []}
    for line in f:
        r = dict(zip(head, line.rstrip('\n').split('\t')))
        t0 = int(r['t_in'])
        if t0 // DAY <= 20485 or r['broken'] == '1':
            continue
        l = dict(near=int(r['near']), grid=int(r['grid']), coin=r['coin'], sd=int(r['sd']), t=t0, end=int(r['t_out']) - t0, arr=int(r['t_arrive']), blow=int(r['t_blow']),
                 fine=r['fine'] == '1', ke=r['ke_carried'] == '1', still=[float(x) if x else None for x in r['still'].split(',')], ticked=r['ticked'] == '1',
                 wait=int(r['wait']), delay=int(r['delay']), how=int(r['how']), p=float(r['p_in']), po=float(r['p_out']), size=float(r['size']), net=float(r['net']),
                 stop=float(r['stop']), step=float(r['step']), scale=float(r['scale']), mfe=float(r['mfe']), mae=float(r['mae']), sawed=r['sawed'] == '1',
                 stops=[(int(a), float(b)) if b else None for a, _, b in (z.partition(':') for z in r['stops'].split(','))] if r['stops'] else [],
                 places=[take(z) for z in r['places'].split(';')], edge=take(r['edge']), half=take(r['half']), lim25=(float(r['lim25']), take('1@' + r['q25'])[1]),
                 trig=int(r['trigger']) if r['trigger'] else None, wout=float(r['w_out']) if r['w_out'] else None,
                 b20=float(r['best20']) if r['best20'] else None, b100=float(r['best100']) if r['best100'] else None)
        out[l['near']].append(l)
    for v in out.values():
        v.sort(key=lambda l: (l['grid'], l['t'], l['coin']))
    return out


BASE = dict(near=0, still=None, stop=None, life=0, size=0, ke=0, long=None, short=None)


def S(**k):
    return {**BASE, **k}


def prep(L, s, keep=None):
    out = []
    for l in L[s['near']]:
        listed = l['ke'] if s['ke'] else l['fine']
        if not listed:
            if not (s['still'] and l['sd'] > 0):
                continue
            w, b = s['still']
            v = l['still'][HOURS.index(w)]
            if v is None or v >= b:
                continue
        if keep and not keep(l):
            continue
        if listed and s['life'] and l['wait'] > 1000:
            continue
        size = l['size'] * (l['scale'] if listed and s['size'] else 1.0)
        if size <= 0:
            continue
        tk = None
        part = s['long'] if l['sd'] > 0 else s['short']
        if listed and part:
            pl, sh = part
            x = l['edge'] if pl == 'edge' and l['sawed'] else l['half'] if pl == 'half' else l['lim25'] if pl == '2.5%' else None if pl == 'edge' else l['places'][PLACES.index(pl)]
            if x:
                tk = (x[0], sh, x[1])
        end, net = l['end'], l['net']
        if s['stop'] is not None and l['stops']:
            x = l['stops'][STOPS.index(s['stop'])]
            if x:
                if x[0] < end and tk:
                    tk = (tk[0], tk[1], [q for q in tk[2] if q[0] < x[0]])
                end, net = x
        out.append((l, size, tk, end, net, listed))
    return out


def deal(P, k=1.0):
    """[(lot, size, pnl, pieces [(ms, $ freed, pnl)], listed)]"""
    out, grid, held = [], None, []
    for l, size, tk, end, net, listed in P:
        if l['grid'] != grid:
            grid, held = l['grid'], []
        t0 = l['t']
        held = [h for h in held if h[0] > t0]
        z = min(size * k, 500.0)
        if sum(h[1] for h in held) + z > 500.0 + 1e-9:
            continue
        pcs, left = [], z
        if tk:
            px, sh, q = tk
            want = z * sh
            g = l['sd'] * (px / l['p'] - 1) - MK * (px / l['p'] + 1)
            for ms, usd in q:
                if want <= 1e-12:
                    break
                got = min(usd, want)
                want -= got
                left -= got
                pcs.append((t0 + ms, got, got * g))
        left = max(left, 0.0)
        pcs.append((t0 + end, left, left * net))
        held += [(a, b) for a, b, _ in pcs]
        out.append((l, z, sum(p[2] for p in pcs), pcs, listed))
    return out


def fall(v):
    s = 0.0
    for g in (0, 250, 500, 750):
        e = sorted((p[0], p[2]) for t in v if t[0]['grid'] == g for p in t[3])
        c = top = d = 0.0
        for _, x in e:
            c += x
            top = max(top, c)
            d = max(d, top - c)
        s += d / 4
    return s


def rr(v):
    w = [t[2] for t in v if t[2] > 0]
    m = [t[2] for t in v if t[2] <= 0]
    return (sum(w) / len(w)) / (-sum(m) / len(m)) if w and m else float('nan')


def usd(v):
    return sum(t[2] for t in v) / 4


def st(v):
    return '%7.1f / %5.1f / %.2f  won %4.1f %%  lots %6.1f' % (usd(v), fall(v), rr(v), 100 * sum(t[2] > 0 for t in v) / max(len(v), 1), len(v) / 4)


def side(v, sd):
    return [t for t in v if t[0]['sd'] == sd]


def factor(P, want):
    by, best = 1.0, (1.0, 1e9)
    for _ in range(16):
        f = fall(deal(P, by))
        if abs(f - want) < best[1]:
            best = (by, abs(f - want))
        if f <= 0 or abs(f - want) < 0.05:
            break
        by *= want / f
    return best[0]


def score(P, want):
    k = factor(P, want)
    return usd(deal(P, k)), k


def blocks(v, sign=1.0, d=None, key='day'):
    d = defaultdict(float) if d is None else d
    for t in v:
        d[((t[0]['t'] + 4 * 3600000) // DAY) // 3 if key == 'day' else t[0]['coin']] += sign * t[2] / 4
    return d


def band(a, b, key='day', draws=4000, seed=7):
    d = blocks(b, -1.0, blocks(a, key=key), key=key)
    x = list(d.values())
    r = random.Random(seed)
    s = sorted(sum(r.choices(x, k=len(x))) for _ in range(draws))
    return '%+.0f [%.0f, %.0f]' % (sum(x), s[int(draws * .025)], s[int(draws * .975)])


LIVE = S()
CH = S(still=(8, .15), stop='+1/100', short=('1.5R', 1.0))
END = S(near=1, still=(8, .15), stop='+1/100', size=1, ke=1, long=('st1', 1.0), short=('1.5R', 1.0))
MIR = S(near=1, still=(1, .20), stop='next', long=('3R', 1.0), short=('2R', .5))
V4 = S(near=1, still=(4, .10), stop='0/100', life=1, size=1, long=('2.5%', 1 / 3), short=('2.5%', 1 / 3))


def variants():
    out = [('near', 1)] + [('still', (w, b / 100)) for w in HOURS for b in (5, 10, 15, 20)] + [('stop', x) for x in STOPS] + [('life', 1), ('size', 1), ('ke', 1)]
    for sd in ('long', 'short'):
        out += [(sd, (p, s)) for p in PLACES for s in (1 / 3, .5, 2 / 3, 1.0)] + [(sd, ('edge', 1.0)), (sd, ('half', 1.0))]
    return out


def path(L, keep=None, steps=3, say=True, free=None):
    want = fall(deal(prep(L, LIVE, keep)))
    now, pts = LIVE, []
    cur, _ = score(prep(L, LIVE, keep), want)
    for _ in range(steps):
        best = None
        for slot, v in variants():
            if now[slot] not in (None, 0) or (free and slot not in free):
                continue
            s = {**now, slot: v}
            x, k = score(prep(L, s, keep), want)
            if best is None or x > best[0]:
                best = (x, slot, v, s, k)
        if best is None or best[0] <= cur + 1e-6:
            break
        P0, P1 = prep(L, now, keep), prep(L, best[3], keep)
        b = band(deal(P1, best[4]), deal(P0, factor(P0, want)))
        pts.append((best[1], best[2], round(best[0], 1), b))
        now, cur = best[3], best[0]
    if say:
        print('  live fall %.1f' % want, ' -> '.join('%s %s %.0f %s' % p for p in pts), flush=True)
    return now
