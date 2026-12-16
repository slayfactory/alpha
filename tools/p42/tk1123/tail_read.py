#!/usr/bin/env python3
"""TK-1123 lever 1: the VESSELS section 6 tail read at the wide-stop distances, on stored rows only.
Source: kb/task/TK-1026/data/wide.csv (the 42 base stop setups of the 615 TK-1024 base trades re-walked
on the tick store at stop S = 4, 5, 6, 8, 10, 15, 25 %; kind 'stop' = the wide stop fired = crossed,
anything else = saved), trades.csv (own-life MAE of every base trade). Stdlib only, no engine, no srv.
Usage: python tools/p42/tk1123/tail_read.py [wide.csv] > kb/task/TK-1123/tail-read-lever1.txt
"""
import csv, sys, collections

path = sys.argv[1] if len(sys.argv) > 1 else 'kb/task/TK-1026/data/wide.csv'
rows = list(csv.DictReader(open(path)))
by = collections.defaultdict(list)
for r in rows:
    by[int(r['S'])].append(r)

def mean(v):
    return sum(v) / len(v) if v else float('nan')

def block(sel, label):
    # sel(row) -> bool; one line per S
    print(f'-- {label}')
    print('S  | setups | saved n (end mean, n>=0) | crossed n (mean loss) | net vs base pp (sum of pnl - base_pnl)')
    for S in sorted(by):
        rs = [r for r in by[S] if r['matched'] == '1' and sel(r)]
        saved = [r for r in rs if r['kind'] != 'stop']
        cross = [r for r in rs if r['kind'] == 'stop']
        sv = [float(r['pnl_pct']) for r in saved]
        cr = [float(r['pnl_pct']) for r in cross]
        net = sum(float(r['pnl_pct']) - float(r['base_pnl_pct']) for r in rs)
        print(f'{S:<2} | {len(rs):>3} | {len(saved):>3} ({mean(sv):+.2f}, {sum(1 for x in sv if x >= 0)}) | {len(cross):>3} ({mean(cr):+.2f}) | {net:+.2f}')

print('unit: % of the deposit, position = deposit, simple returns (short = 1 - c1/c0); setups = the base stops re-walked on the tick store')
print(f'rows {len(rows)}, unmatched {sum(1 for r in rows if r["matched"] != "1")} (excluded)')
block(lambda r: True, 'all 16 months, pooled')
block(lambda r: r['period'] == '2025', '2025 (2025-08 ... 2025-12)')
block(lambda r: r['period'] == '2026', '2026 (2026-01 ... 2026-11)')
block(lambda r: r['mo'] in ('2025-08', '2025-09', '2025-10'), '2025-08 ... 2025-10 (the named months)')
print()
print('by month at S 6 and S 8 (setups, crossed, net pp):')
for S in (4, 6, 8):
    out = []
    for mo in sorted({r['mo'] for r in by[S]}):
        rs = [r for r in by[S] if r['mo'] == mo and r['matched'] == '1']
        cr = sum(1 for r in rs if r['kind'] == 'stop')
        net = sum(float(r['pnl_pct']) - float(r['base_pnl_pct']) for r in rs)
        out.append(f'{mo[2:]} {len(rs)}/{cr}/{net:+.1f}')
    print(f'S {S}: ' + ' · '.join(out))
print()
# the worst crossed trades by name (the tail the lever buys)
for S in (6, 8):
    cr = sorted((float(r['pnl_pct']), r['sym'], r['mo']) for r in by[S] if r['kind'] == 'stop' and r['matched'] == '1')
    print(f'S {S} worst crossed: ' + ' · '.join(f'{s} {m} {p:.2f}' for p, s, m in cr[:5]))
    allc = [p for p, _, _ in cr]
    print(f'S {S} crossed mean {mean(allc):+.2f}; without the 3 worst {mean(allc[3:]):+.2f}')

# what the bar sees on the base-stop setups: per-setup delta (pnl at S minus base pnl), mean, sd, setups needed
import math
print()
print('per-setup delta vs base (pp), 42 base-stop setups: mean, sd, setups for 80 % power at 5 % two-sided = (2.8 sd / mean)^2; base-stop setups a month = 42 / 16')
for S in (4, 5, 6, 8, 10):
    d = [float(r['pnl_pct']) - float(r['base_pnl_pct']) for r in by[S] if r['matched'] == '1']
    m = mean(d)
    sd = (sum((x - m) ** 2 for x in d) / (len(d) - 1)) ** 0.5
    need = (2.8 * sd / m) ** 2 if m > 0 else float('nan')
    print(f'S {S}: n {len(d)} mean {m:+.3f} sd {sd:.3f} setups needed {need:.0f} = {need / (42 / 16):.1f} months at 2.6 setups a month')
