# question 5: the splits beside the limit at the stop (100 ms, then market), the 1 s life with the size by the book, and the still-4-hours line
from sp import *
q = sys.argv[2]; A = read(q); L = [x for x in A if x["u"]["fine"]]; Q = "/data/tk1125/long-critic/"
F = {(x["g"], x["coin"], x["sd"], x["t"]): x for x in pickle.load(open(Q + f"full_{q}.pkl", "rb")) if not x["baby"]}; RO, _ = pickle.load(open(Q + f"roll_{q}.pkl", "rb"))
def line(x): z = F.get(x["k"]); return bool(z and not z["live"] and x["sd"] > 0 and RO.get((x["coin"], x["u"]["tb"]), {}).get(240, (9,))[0] < .10)
N = [x for x in A if not x["u"]["fine"] and line(x)]; M = sorted(L + N, key=lambda x: (x["g"], x["t"], x["coin"])); ids = {id(x) for x in N}
print("==", R[q][0], "lots without the saw dump's row", sum(not x["d"] for x in M), "| stored net apart from mine, lots", sum(abs(x["snet"] * 1e4 - x["u"]["own"]) > .01 for x in M if x["d"]), "| line lots a grid", len(N) / 4, "| lots with the limit's sale", sum(x["late"] is not None for x in L) / 4)
SP = {"no part": (None, None), "half 2.5 %": ("2.5% 1/2 stays",) * 2, "short 2/3 2.5 %": (None, "2.5% 2/3 stays"), "short half 2.5 %": (None, "2.5% 1/2 stays"), "long 1.5R half": ("1.5R 1/2 stays", None), "mix": ("1.5R 1/2 stays", "2.5% 2/3 stays"), "third 2.5 %": ("2.5% 1/3 stays",) * 2, "all at 2R": ("2R all stays",) * 2, "third at zero": ("Z1 1/3 stays",) * 2}
def f(sp, risk=False, onl=False):
    a, b = SP[sp]
    def rule(x):
        if id(x) in ids: return ((a if x["sd"] > 0 else b) or "none") if onl else "none"
        if risk and (x["wait"] is None or x["wait"] > 1000): return None
        n = (a if x["sd"] > 0 else b) or "none"; return (n, x["scale"]) if risk else n
    return rule
def show(ttl, lots, late, risk, onl=False):
    b = play(lots, f("no part", risk), "usual", late); sb = stat(b); print("--", ttl)
    for n in SP:
        o = play(lots, f(n, risk, onl), "usual", late); s_ = stat(o); p = paired(o, b, q); k = sb[1] / s_[1] if s_[1] else 0
        d = paired_fall(o, b, q, draws=250) if n in ("half 2.5 %", "short 2/3 2.5 %", "mix") else None
        print(f"   {n:18} {s_[0]:6.0f} / {s_[1]:4.0f} / {five(o):3.0f} minus {s_[2]:6.0f} worst {s_[4]:4.0f} | less no part {s_[0]-sb[0]:+5.0f} [{p[0]:.0f} .. {p[1]:.0f}]" + (f" fall [{d[0]:.0f} {d[1]:.0f} {d[2]:.0f}]" if d else ""))
show("the live list", L, False, False); show("+ the limit at the stop", L, True, False); show("1 s life, size by the book", L, False, True); show("1 s life, size by the book + the limit at the stop", L, True, True)
show("the list + the line, limit at the stop, the split on the list", M, True, False); show("the same, the split on the line's lots too", M, True, False, True); show("1 s life, size, limit + the line, the split on the list", M, True, True); show("the same, the split on the line's lots too", M, True, True, True)
