# Glue: TK-1125, prints the tables of dec31.md from the rows already counted. usage: table.py <run>/rows/out
import sys
D = sys.argv[1]
def rd(n): return [l.rstrip('\n').split('\t') for l in open(f'{D}/{n}', encoding='utf-8')]
def cell(pct, rr, usd, n):
    rr = float(rr); rr = '—' if rr > 1000 or (float(pct) == 0 and rr == 0) else f'{rr:.2f}'
    return f'{float(pct):.2f} / {rr} / {float(usd):,.0f} / {float(n):.0f}'.replace(',', ' ')
V = {b: {(x[1], x[3]): cell(x[7], x[8], x[5], x[9]) for x in rd(f'v{b}-year.tsv') if x[2] == 'brake' and x[4] == '4g'} for b in (1, 2, 3, 4)}
year, day = rd('year.tsv'), rd('day.tsv')
def ar(rows, kind, name, side, month='-'):
    got = [x for x in rows if x[0] == kind and x[2] == f'{name} [send]' and x[3] == side and x[4] == month]
    return cell(got[0][6], got[0][8], got[0][9], got[0][11]) if got else '—'
names = ['version 4', 'C']
for side in ('all', 'long', 'short'):
    print(f'### {side}\n')
    print('| period | v1 | v2 | v3 | v4 | v4, room held | C, room held |\n|---|---|---|---|---|---|---|')
    def line(label, vp, rows, kind, month='-'):
        print(f'| {label} | ' + ' | '.join([V[b].get((vp, side), '—') if vp else '—' for b in (1, 2, 3, 4)] + [ar(rows, kind, n, side, month) for n in names]) + ' |')
    line('1.02 - 31.12', '1.02-31.12', year, 'row')
    for m in range(2, 13):
        line(f'{m:02d}', f'month-{m:02d}', year, 'month', f'2026{m:02d}')
    line('01.27 (GMT+4)', None, year, 'month', '202701')
    line('**31.12 alone**', '31.12', day, 'row')
    print()
for n in names:
    t = [x for x in day if x[0] == 'trade' and x[2] == f'{n} [send]']
    total = sum(float(x[7]) for x in t)
    row = [x for x in day if x[0] == 'row' and x[2] == f'{n} [send]' and x[3] == 'all'][0]
    print(f'### Trades of 31.12: {n}, room held ({len(t)} lines, sum {total:.1f} $; the row says {float(row[9]):.1f} $)\n')
    print('| coin | side | time GMT+4 | grid lots | $ |\n|---|---|---|---|---|')
    for x in t:
        when = x[5][8:10] + '.' + x[5][5:7] + ' ' + x[5][11:]
        print(f"| {x[3].removesuffix('USDT')} | {'long' if x[4] == '1' else 'short'} | {when} | {x[6]} | {float(x[7]):+.2f} |")
    print()
