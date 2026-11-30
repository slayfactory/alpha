import lib, cands
T = cands.T
for r in sorted(T, key=lambda r: -r['mae']):
    if r['mae'] < 60: continue
    p = cands.prep(r); s = p['s']; e = p['e']; H = [b for b in s[p['i0']:] if b[0] < p['end']]
    if not H: continue
    lo = min(H, key=lambda b: b[3]); mfe = (1 - lo[3] / e) * 1e4
    hi = max(H, key=lambda b: b[2])
    t100 = next(((b[0] - p['ent']) / 60 for b in H if (b[2] / e - 1) * 1e4 >= 100), None)
    run = 0; pb = 0
    for b in H:
        if b[0] > hi[0]: break
        run = max(run, b[2]); pb = max(pb, (run - b[3]) / e * 1e4)
    leg = [b for b in H if b[0] <= hi[0]]
    bs = sum(b[5] for b in leg) / max(1, sum(b[5] + b[6] for b in leg))
    # rate of adverse leg: bps per min to max
    tmax = (hi[0] - p['ent']) / 60
    print('#%-3d M%d %-12s pnl %6.2f mae %5.0f @%5.1f | mfe_pre %5.1f @%5.1f | t100 %s | pullback %4.0f bps = %.1f NATR | buy %.2f | vol/norm %.1f | lo24 %.1f btc60 %.2f' % (
        r['n'], r['month'], r['sym'], r['pnl'], (hi[2] / e - 1) * 1e4, tmax, mfe, (lo[0] - p['ent']) / 60, t100 and round(t100, 1), pb, pb / p['natr'], bs,
        sum(b[5] + b[6] for b in leg) / max(1, tmax) / max(1, p['nt']), r['f']['lo24'], r['f']['btc60']))
