# gate: the page's print rows from the dumped pieces; then the same rows on the usual ruler (question 1 end, question 4)
from sp import *
q = sys.argv[2]; L = [x for x in read(q) if x["u"]["fine"]]; T = "none"
print("==", R[q][0], "lots", len(L), "extra bps past the engine's price: stops %.1f bars %.1f" % (L[0]["xs"], L[0]["xb"]))
both = lambda a, b=None: (lambda x: a if x["sd"] > 0 else (b or a))
side = lambda sd, a: (lambda x: a if x["sd"] == sd else None)
ROWS = [("today", both(T), 0)] + [(n, both(n), 0) for n in ("2.5% 1/3 stays", "2.5% 1/2 stays", "2.5% 2/3 stays", "2.5% all stays", "2% 1/2 stays", "3% 1/2 stays", "1.5R 1/2 stays", "2R 1/2 stays", "2R all stays", "stick/3 1/2 stays", "stick/2 1/2 stays", "Z1 1/3 stays", "Z1 1/2 stays", "2.5%/Z1/W thirds stays", "2.5% 1/2 be", "W 1/2 rest Z2 stays")]
ROWS += [("mix: long 1.5R 1/2, short 2.5% 2/3", both("1.5R 1/2 stays", "2.5% 2/3 stays"), 0), ("mix: long today, short 2.5% 2/3", both(T, "2.5% 2/3 stays"), 0), ("mix: long 1.5R 1/2, short today", both("1.5R 1/2 stays", T), 0)]
for sd, nm in ((1, "long"), (-1, "short")):
    ROWS += [(f"{nm} alone: {n}", side(sd, n), sd) for n in (T, "2.5% 1/3 stays", "2.5% 1/2 stays", "2.5% 2/3 stays", "2.5% all stays", "1R 1/2 stays", "1.5R 1/2 stays", "2R 1/2 stays", "2R all stays", "stick/3 1/2 stays", "stick/2 1/2 stays", "Z1 1/3 stays", "Z1 1/2 stays", "Z1 2/3 stays")]
base = {(sd, r): play(L, both(T) if not sd else side(sd, T), r) for sd in (0, 1, -1) for r in ("print", "usual")}
print(f"{'row':38} | {'print $/fall':>13} | {'usual $/fall/5 deepest':>22} minus won% worst | less today [95 % of 3-day stretches] | the fall less today's [2.5 50 97.5 %]")
for nm, f, sd in ROWS:
    a, o = stat(play(L, f, "print")), play(L, f, "usual"); u, b = stat(o), base[(sd, "usual")]
    p = paired(o, b, q) if nm.split(": ")[-1] not in ("today", T) else (0, 0); d = paired_fall(o, b, q, draws=300) if p != (0, 0) and any(s_ in nm for s_ in ("2.5% 1/2 s", "2.5% 2/3", "1.5R 1/2", "2R all", "Z1 1/3")) else None
    print(f"{nm:38} | {a[0]:6.0f} / {a[1]:4.0f} | {u[0]:6.0f} / {u[1]:4.0f} / {five(o):4.0f}  {u[2]:6.0f} {u[3]:4.0f} {u[4]:5.0f} | {u[0]-stat(b)[0]:+5.0f} [{p[0]:.0f} .. {p[1]:.0f}]" + (f" | {u[1]-stat(b)[1]:+4.0f} [{d[0]:.0f} {d[1]:.0f} {d[2]:.0f}]" if d else ""))
