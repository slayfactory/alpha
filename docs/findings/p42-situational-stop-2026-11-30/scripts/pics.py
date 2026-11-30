"""TK-786: картинки #54, #58, #73, #9 — путь цены от входа, правило lo24 ≥ 10 → > 3 NATR за 10 мин и где сработали бы другие стопы."""
import sys, matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
import lib, cands
from cands import T, fixed, struct, stale, ctx
from cands2 import speed
from cands4 import speedc
OUT = sys.argv[1]
by = {r['n']: r for r in T}
INK, MUTED, GRID = '#1f2328', '#6e7781', '#d0d7de'
BEST, ALT, EXIT = '#0969da', '#bc4c00', '#1a7f37'
alts = [('стоп 200 bps', fixed(200)), ('структура H15', struct(15, 'tick')), ('без касания 15 мин > 2 NATR', stale(15, 2))]
best = ctx(10, speedc(3, 10))
plt.rcParams.update({'font.family': 'DejaVu Sans', 'font.size': 9})
for n in (54, 58, 73, 9):
    r = by[n]; p = cands.prep(r); e = p['e']; ent = p['ent']
    t_end = min(r['ext_ms'] / 1000, p['end'] + 5 * 60)
    pts = {}
    for b in r['s1']:
        if ent - 600 <= b[0] <= t_end: pts[(b[0] - ent) // 10] = (b[4] / e - 1) * 1e4
    xs = sorted(pts); hold_v = [pts[x] for x in xs if x * 10 + 10 + ent < p['end']]
    fig, ax = plt.subplots(figsize=(8, 3.6), dpi=110)
    ax.plot([x / 6 for x in xs], [pts[x] for x in xs], color=INK, lw=1.2)
    ax.axhline(0, color=MUTED, lw=0.8, ls='--'); ax.text(1.0, 0, 'вход e1 ', transform=ax.get_yaxis_transform(), color=MUTED, va='bottom', ha='right', fontsize=8)
    L = (r['L'] / r['e1'] - 1) * 1e4; ax.axhline(L, color=MUTED, lw=0.8, ls=':'); ax.text(1.0, L, 'уровень ', transform=ax.get_yaxis_transform(), color=MUTED, va='top', ha='right', fontsize=8)
    on = r['f']['lo24'] >= 10; k3 = 3 * r['natr_bps']
    if on:
        ax.plot([0, 10], [k3, k3], color=BEST, lw=1.5, label='порог 3 NATR, первые 10 мин')
    h = best(r)
    if h and h[0] < r['end_ms']:
        x = (h[0] / 1000 - ent) / 60; y = (h[1] / r['e1'] - 1) * 1e4
        best_y = y
        ax.plot([x], [y], 'o', ms=9, color=BEST, mec='white', mew=1.5, zorder=5, label='ситуационный стоп: %.1f мин, %+.0f bps' % (x, y))
    for i, (nm, f) in enumerate(alts):
        h = f(r)
        if h and h[0] < r['end_ms']:
            x = (h[0] / 1000 - ent) / 60; y = (h[1] / r['e1'] - 1) * 1e4
            ax.plot([x], [y], 'v^D'[i], ms=7, color=ALT, mec='white', mew=1, zorder=4, label='%s: %.0f мин, %+.0f bps' % (nm, x, y))
    if r['ft_ms']:
        xf = (r['ft_ms'] / 1000 - ent) / 60; ax.axvline(xf, color=GRID, lw=1); ax.text(xf, ax.get_ylim()[1], ' 1-й тейк', va='top', fontsize=7.5, color=MUTED)
    ax.set_title('#%d %s · P&L прогона %+.2f $ · lo24 = %.1f %% (%s) · NATR %.0f bps' % (n, r['sym'].replace('USDT', ''), r['pnl'], r['f']['lo24'],
                 'правило включено' if on else 'правило выключено', r['natr_bps']), fontsize=9, loc='left', color=INK)
    ax.set_ylim(min(-60, L - 30, min(hold_v) - 20), max(hold_v) * 1.35 + 40)
    ax.set_xlabel('минуты от входа (GMT+4 вход %s)' % r['entry']); ax.set_ylabel('bps от e1 (вверх = против шорта)')
    ax.legend(loc='upper left', fontsize=7.5, frameon=False)
    ax.grid(color=GRID, lw=0.5); [ax.spines[s].set_visible(False) for s in ('top', 'right')]
    fig.tight_layout(); fig.savefig('%s/t%02d.png' % (OUT, n)); plt.close(fig)
    print(n)
