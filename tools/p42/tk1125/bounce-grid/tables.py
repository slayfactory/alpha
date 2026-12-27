"""Glue: TK-1125 H-607 / H-608, the reader's TSVs as the markdown tables of the page's appendix. Computes nothing."""
import csv
import os

D = os.path.join(os.path.dirname(__file__), '..', '..', '..', '..', 'kb', 'task', 'TK-1125', 'bounce-grid')
RANGES = [('fj', 'fj2', '1 February - 31 July'), ('oct', 'oct2', '1 October - 18 December')]
SIDES = [('both', 'long and short in one deposit'), ('long', 'long alone, its own 500 $'), ('short', 'short alone, its own 500 $')]


def read(folder, name):
    path = os.path.join(D, folder, name)
    if not os.path.exists(path):
        return []
    with open(path, encoding='utf-8') as f:
        return list(csv.DictReader((x for x in f if not x.startswith('#')), delimiter='\t'))


def rows(first, second, side, uni):
    out, seen = [], set()
    for folder in (first, second):
        for r in read(folder, 'rows.tsv'):
            if r['side'] == side and r['set'] == uni and r['row'] not in seen:
                seen.add(r['row'])
                out.append(r)
    return {r['row']: r for r in out}


def n(r, k, d=0):
    if r[k] == '-':
        return '-'
    x = float(r[k])
    if x != x:
        return '-'
    s = '{:,.{}f}'.format(x, d).replace(',', ' ')
    return '0' if s == '-0' else s


def signed(r, k):
    s = n(r, k)
    return s if s.startswith('-') or s in ('0', '-') else '+' + s


def band(r, k='diff', lo='diff_lo', hi='diff_hi'):
    return '-' if n(r, k) == '-' else '{} [{}; {}]'.format(signed(r, k), n(r, lo), n(r, hi))


def table(head, body):
    return ['| ' + ' | '.join(head) + ' |', '|' + '---|' * len(head)] + ['| ' + ' | '.join(x) + ' |' for x in body] + ['']


def full(title, got, names):
    head = ['row', '$', '% of 500', 'fall', 'minuses', 'trades', 'won %', 'win/loss', 'R', 'Sharpe', 'worst', 'less live [95 %]',
            'new blows n / $', 'shared n / $ (live $)', 'lost n / $', 'no 3 coins', 'no 23.10, BABY', '1st ms $']
    body = [[k, n(r, 'usd'), n(r, 'pct'), n(r, 'fall'), n(r, 'minus'), n(r, 'trades'), n(r, 'won'), n(r, 'win_loss', 2), n(r, 'r', 2),
             n(r, 'sharpe', 1), n(r, 'worst'), band(r), '{} / {}'.format(n(r, 'new_n'), n(r, 'new_usd')),
             '{} / {} ({})'.format(n(r, 'shared_n'), n(r, 'shared_usd'), n(r, 'shared_live_usd')),
             '{} / {}'.format(n(r, 'lost_n'), n(r, 'lost_usd')), n(r, 'usd_no_best3'), n(r, 'usd_no_evening'), n(r, 'first_ms_usd')]
            for k, r in ((k, got[k]) for k in names if k in got)]
    return ['**{}**'.format(title), ''] + table(head, body)


def surface(first, second, side):
    cell = {}
    for folder in (first, second):
        for r in read(folder, 'surface.tsv'):
            if r['set'] == 'fine' and r['side'] == side:
                cell[(float(r['bounce']), float(r['offset']))] = r
    bounces = sorted({b for b, _ in cell})
    offsets = sorted({o for _, o in cell})
    head = ['bounce % \\ offset %'] + ['{:+g}'.format(o) if o else '0' for o in offsets]
    body = []
    for b in bounces:
        line = ['{:g}'.format(b)]
        for o in offsets:
            r = cell.get((b, o))
            line.append('' if r is None else '{} / {}'.format(n(r, 'usd'), n(r, 'fall')))
        body.append(line)
    return table(head, body)


GRIDS = ['G1@2', 'G2@2', 'G3@2', 'G4@2', 'G5@2', 'G6@2', 'G7@2', 'G1@1', 'G1@1.5', 'G1@3', 'G2@1', 'G2@1.5', 'G2@3', 'G3@1', 'G3@1.5', 'G3@3']
SINGLES = ['b1o0', 'b1.2o0', 'b1.4o0', 'b1.6o0', 'b1.8o0', 'b2.2o0', 'b2.5o0', 'b3o0', 'b2o-1.5', 'b2o-1', 'b2o-0.7', 'b2o-0.5',
           'b2o-0.3', 'b2o-0.2', 'b2o-0.15', 'b2o-0.1', 'b2o-0.05', 'b2o0.15', 'b2o0.3', 'b2o0.5', 'b1o-0.15', 'b1.5o-0.15',
           'b1.6o-0.15', 'b1.8o-0.15', 'b2.2o-0.15']
OFFS = ['-0.05', '-0.1', '-0.15', '-0.2', '-0.3', '-0.5', '-0.7', '-1', '-1.5']


def beside(got):
    head = ['row', '$', '% of 500', 'fall', 'minuses', 'trades', 'won %', 'R', 'less live [95 %]', 'less the same size at the extreme [95 %]']
    names = ['live', 'live+0:2.5$:beside', 'live+0:5$:beside']
    names += ['live+{}:{}$:beside'.format(o, w) for w in ('2.5', '5') for o in OFFS]
    body = [[k, n(r, 'usd'), n(r, 'pct'), n(r, 'fall'), n(r, 'minus'), n(r, 'trades'), n(r, 'won'), n(r, 'r', 2), band(r),
             band(r, 'ctl_diff', 'ctl_lo', 'ctl_hi') if 'ctl_diff' in r else '-'] for k, r in ((k, got[k]) for k in names if k in got)]
    return table(head, body)


def added(got):
    head = ['inner order, 5 $', 'blows live never fills, n', 'they add $', 'with take 0.5 %', '1 %', '1.5 %', '2.5 %']
    body = []
    for o in OFFS:
        base = 'live+{}:5$:newonly'.format(o)
        if base not in got:
            continue
        line = [o + ' %', n(got[base], 'new_n'), signed(got[base], 'diff')]
        for x in ('0.5', '1', '1.5', '2.5'):
            r = got.get('{}+take{}'.format(base, x))
            line.append('-' if r is None else signed(r, 'diff'))
        body.append(line)
    return table(head, body)


def takes(got):
    head = ['grid', 'live exit', 'take 0.5 %', '1 %', '1.5 %', '2.5 %']
    body = []
    for g in ('G1', 'G2', 'G3', 'G5', 'G6', 'G7'):
        line = [g]
        for k in [g + '@2'] + [g + '@2+take' + x for x in ('0.5', '1', '1.5', '2.5')]:
            r = got.get(k)
            line.append('-' if r is None else '{} / {}'.format(n(r, 'usd'), n(r, 'fall')))
        body.append(line)
    return table(head, body)


def near(folder):
    head = ['month', 'side', 'sticks', 'sent', 'filled', 'unfilled']
    within = ['0', '0.05', '0.15', '0.3', '0.5', '0.7', '1', '1.5']
    head += ['within {} %: orders; filled by that limit n / $ (of them in 50 ms $)'.format(x) for x in within]
    body = []
    for r in read(folder, 'near.tsv'):
        if r['set'] != 'fine':
            continue
        line = [r['month'], r['side'], n(r, 'sticks'), n(r, 'sent'), n(r, 'filled'), n(r, 'unfilled')]
        for x in within:
            line.append('{}; {} / {} ({})'.format(n(r, 'within' + x), n(r, 'lots' + x), n(r, 'usd' + x), n(r, 'fast_usd' + x)))
        body.append(line)
    return table(head, body)


def main():
    out = ['# TK-1125 H-607 / H-608: the tables', '',
           'Made by `tools/p42/tk1125/bounce-grid/tables.py` from the reader\'s TSVs beside this file (`oct`, `fj` = the first step; '
           '`oct2`, `fj2` = the second). Mean of four grids, one 500 $ deposit a grid, fine step unless named. A row `bXoY` = bounce X %, '
           'limit Y % beyond the extreme (under zero = short of it).', '']
    for first, second, when in RANGES:
        out += ['## ' + when, '']
        for side, what in SIDES:
            got = rows(first, second, side, 'fine')
            out += ['### ' + what, '', '**Surface, $ / largest fall, one limit of 5 $**', ''] + surface(first, second, side)
            out += full('Single cells', got, ['live'] + SINGLES)
            out += full('Grids (all parts together = 5 $)', got, ['live'] + GRIDS)
            out += ['**Beside live: a second order (its own risk 2.5 $ or 5 $), one deposit**', ''] + beside(got)
            out += ['**What the blows live never fills add (a split of the sum, not a book: it is known only afterwards)**', ''] + added(got)
            out += ['**A take on the inner parts, $ / fall**', ''] + takes(got)
        out += ['### every contract', '']
        for side, what in SIDES:
            got = rows(first, second, side, 'every')
            out += full(what + ', every contract', got, ['live'] + SINGLES + GRIDS + ['live+0:5$:beside', 'live+-0.15:5$:beside'])
        out += ['### Live\'s unfilled orders the price turned just before', ''] + near(first)
        out += ['The same with the second step\'s limits (0.05 %):', ''] + near(second)
    with open(os.path.join(D, 'tables.md'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(out))


main()
