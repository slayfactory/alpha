from bl import *
# the extreme tail apart, every bin of the 24-hour sum and of the rate in force; list and all contracts; coins and days in it
BINS = [(-1e9, -5), (-5, -3), (-3, -2), (-2, -1), (-1, -.3), (-.3, 0), (0, .1), (.1, .3), (.3, 1), (1, 1e9)]
for q in ("fj", "od"):
    A = read(q)
    for nm, S_ in (("list", [l for l in A if l["fine"]]), ("all contracts", A)):
        print("==", q, nm, "known", sum(g(l, "s24") is not None for l in S_), "of", len(S_))
        for lo, hi in BINS:
            o = []
            for sd in (-1, 1):
                v = [l for l in S_ if l["sd"] == sd and g(l, "s24") is not None and lo < g(l, "s24") <= hi]
                m, a, b, n = band_r(v); w = [l for l in v if l["usd"] > 0]
                o.append(f"{'short' if sd < 0 else 'long '} {len(v):5d} lots {len({l['coin'] for l in v}):3d} coins {n:4d} cd  {total(v):+7.1f} $  R {m:+.2f} [{a:+.2f},{b:+.2f}] rr {rr(v):4.2f} won {100 * len(w) / max(1, len(v)):3.0f} mae {sorted(l['mae'] for l in v)[len(v) // 2] if v else 0:6.0f} mfe {sorted(l['mfe'] for l in v)[len(v) // 2] if v else 0:5.0f}")
            print(f"  sum24 {lo if lo > -1e8 else '-inf':>5} .. {hi if hi < 1e8 else 'inf':>4} ", " | ".join(o))
        for lo, hi in ((-1e9, -1), (-1, -.5), (-.5, -.1)):
            for sd in (-1, 1):
                v = [l for l in S_ if l["sd"] == sd and g(l, "rate") is not None and lo < g(l, "rate") <= hi]; print(f"  rate in force {lo:.1f} .. {hi} {'short' if sd < 0 else 'long'} {len(v)} lots {total(v):+.1f} $ R %.2f [%.2f, %.2f] cd %d" % band_r(v))
