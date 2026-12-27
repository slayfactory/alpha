"""TK-1125 `clean-2025.md`: how wide each mark is on a range of 167 days, from February - July's stored lots by redrawn 3-day blocks.
Seen days only; nothing of 2025 is read. usage: widths.py <lots-fj.tsv.gz>, with `forward-critic/fw.py` beside it."""
# Glue: redraws the finished lots of a text dump made by the Rust reader, to size a plan's marks; the point values must equal the pages' own (the gate below), no result rests on it
import random
import sys
from collections import defaultdict

from fw import DAY, LIVE, V4, S, deal, fall, load, prep, rr, usd

SETS = [('live', LIVE), ('v4', V4), ('v4 limit 0.25', {**V4, 'stop': '+.25/100'}), ('autumn', S(still=(8, .15), stop='+1/100', short=('1.5R', 1.0))),
        ('v4 third 1.5R', {**V4, 'long': ('1.5R', 1 / 3), 'short': ('1.5R', 1 / 3)}), ('v4 no still', {**V4, 'still': None})]
GATE = {'live': (2118, 69.4, 1.52), 'v4': (4404, 51.3, 1.78), 'v4 limit 0.25': (4494, 49.0, 1.79), 'autumn': (3618, 65.9, 1.50), 'v4 third 1.5R': (4429, 47.1, 1.83)}
DAYS = 167
BLOCKS = 56
DRAWS = 4000


def run(v):
    longest = 0
    for g in (0, 250, 500, 750):
        at = sorted((max(p[0] for p in t[3]), t[2]) for t in v if t[0]['grid'] == g)
        n = 0
        for _, x in at:
            n = 0 if x > 0 else n + 1
            longest = max(longest, n)
    return longest


L = load(sys.argv[1])
dealt = {name: deal(prep(L, s)) for name, s in SETS}
for name, want in GATE.items():
    got = (usd(dealt[name]), fall(dealt[name]), rr(dealt[name]))
    assert abs(got[0] - want[0]) < 1.5 and abs(got[1] - want[1]) < 1.0 and abs(got[2] - want[2]) < 0.015, (name, got, want)
    print('gate %s: %.1f / %.1f / %.2f, run %d' % (name, *got, run(dealt[name])))

by = {}
for name, v in dealt.items():
    d = defaultdict(list)
    for t in v:
        d[((t[0]['t'] + 4 * 3600000) // DAY) // 3].append(t)
    by[name] = d
keys = sorted(set().union(*by.values()))
print('blocks of February - July', len(keys))


def redrawn(name, pick):
    """the drawn blocks one after another: each block's lots moved to its own place in time"""
    out = []
    for place, k in enumerate(pick):
        shift = place * 10 ** 12
        out += [(t[0], t[1], t[2], [(p[0] + shift, p[1], p[2]) for p in t[3]]) for t in by[name].get(k, [])]
    return out


r = random.Random(7)
got = defaultdict(list)
for _ in range(DRAWS):
    pick = r.choices(keys, k=BLOCKS)
    for name, _s in SETS:
        v = redrawn(name, pick)
        got[name].append((usd(v), 100 * fall(v) / 500, rr(v), run(v)))


def q(x, p):
    s = sorted(x)
    return s[min(int(len(s) * p), len(s) - 1)]


def said(x, form):
    return ' / '.join(form % q(x, p) for p in (.025, .5, .975))


print('\nset\t$ 2.5/50/97.5\tfall % of 500\trisk/reward\tlongest losing run')
for name, _s in SETS:
    c = list(zip(*got[name]))
    print(name, said(c[0], '%.0f'), said(c[1], '%.1f'), said(c[2], '%.2f'), said(c[3], '%d'), sep='\t')

print('\ndifference\t$\tfall, points of 500 $\trisk/reward\tshare of draws with $ <= 0')
for a, b in [('v4', 'live'), ('v4 limit 0.25', 'v4'), ('v4 third 1.5R', 'v4'), ('v4', 'v4 no still'), ('autumn', 'live'), ('v4', 'autumn')]:
    d = [tuple(x[i] - y[i] for i in range(3)) for x, y in zip(got[a], got[b])]
    c = list(zip(*d))
    print('%s - %s' % (a, b), said(c[0], '%+.0f'), said(c[1], '%+.1f'), said(c[2], '%+.2f'), '%.3f' % (sum(x <= 0 for x in c[0]) / DRAWS), sep='\t')

print('\nshares of draws')
for name, _s in SETS:
    c = list(zip(*got[name]))
    print(name, 'fall under 20 %% %.2f' % (sum(x < 20 for x in c[1]) / DRAWS), 'rr over 1.6 %.2f' % (sum(x >= 1.6 for x in c[2]) / DRAWS), sep='\t')
