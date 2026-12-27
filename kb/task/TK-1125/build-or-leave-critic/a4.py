# Glue: reads the stored lots with their marks (a result table), a critic's check; no engine, page or later run is built on it
from bl import *
# open interest as the measure of build / exit: drift before the send, long and short apart, still coins apart; and falling funding x OI
q = sys.argv[1]; A = read(q)
for nm, S_ in (("list", [l for l in A if l["fine"]]), ("outside", [l for l in A if not l["fine"]])):
    for st, k in (("all", lambda l: True), ("still<5%", lambda l: (g(l, "r4") or 9) < .05), ("still<10%", lambda l: (g(l, "r4") or 9) < .10), ("moving", lambda l: (g(l, "r4") or 0) >= .10)):
        for w in ("oi4", "oi24"):
            o = []
            for sd in (1, -1):
                for up in (True, False):
                    v = [l for l in S_ if l["sd"] == sd and k(l) and g(l, w) is not None and (g(l, w) > 0) == up]; m, a, b, n = band_r(v, 300)
                    o.append(f"{'long' if sd > 0 else 'short'} {'up' if up else 'dn'} {len(v):4d} {m:+.2f} [{a:+.2f},{b:+.2f}]")
            print(q, nm, st, w, " | ".join(o))
    fal = lambda l: g(l, "s24_1") is not None and g(l, "s24") - g(l, "s24_1") <= -.2
    for w in ("oi4", "oi24"):
        for up in (True, False):
            for sd in (1, -1):
                v = [l for l in S_ if l["sd"] == sd and fal(l) and g(l, w) is not None and (g(l, w) > 0) == up]; print("  ", q, nm, "sum fell,", w, "up  " if up else "down", "long " if sd > 0 else "short", len(v), "%+.1f $" % total(v), "R %.2f [%.2f, %.2f] cd %d" % band_r(v, 300), "rr %.2f" % rr(v))
