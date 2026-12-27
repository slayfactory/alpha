# question 6: the candidate for the owner - the 1 s life with the size by the book, the limit at the stop, the still line beside; which split on the list, longs and shorts apart
import sys
from sp import *
q = sys.argv[2]; A = read(q); L = [x for x in A if x["u"]["fine"]]; Q = "/data/tk1125/long-critic/"; lo, hi = R[q][3:5]
F = {(x["g"], x["coin"], x["sd"], x["t"]): x for x in pickle.load(open(Q + f"full_{q}.pkl", "rb")) if not x["baby"]}; RO, _ = pickle.load(open(Q + f"roll_{q}.pkl", "rb"))
def line(x): z = F.get(x["k"]); return bool(z and not z["live"] and x["sd"] > 0 and RO.get((x["coin"], x["u"]["tb"]), {}).get(240, (9,))[0] < .10)
N = [x for x in A if not x["u"]["fine"] and line(x)]; ids = {id(x) for x in N}; M = sorted(L + N, key=lambda x: (x["g"], x["t"], x["coin"])); n0 = "none"; Z = "2.5% 2/3 stays"; H = "2.5% 1/2 stays"
SP = {"no part": (n0, n0), "half 2.5 %, both (now)": (H, H), "short 2/3 2.5 %": (n0, Z), "short all 2.5 %": (n0, "2.5% all stays"), "mix: long half 1.5R, short 2/3": ("1.5R 1/2 stays", Z), "long half 1.5R, short all": ("1.5R 1/2 stays", "2.5% all stays"), "long third 1.5R, short 2/3": ("1.5R 1/3 stays", Z), "long third 1.5R, short all": ("1.5R 1/3 stays", "2.5% all stays"), "long half 2.5 %, short 2/3": (H, Z), "2/3 2.5 %, both": (Z, Z), "half 2.5 % @16": ("2.5% 1/2 @16",) * 2, "short 2/3 @16": (n0, "2.5% 2/3 @16"), "mix @16": ("1.5R 1/2 @16", "2.5% 2/3 @16")}
def f(n, risk=True, k=1.0):
    a, b = SP[n]
    def rule(x):
        if id(x) in ids: return ("none", k)
        if risk and (x["wait"] is None or x["wait"] > 1000): return None
        return (a if x["sd"] > 0 else b, k * (x["scale"] if risk else 1.0))
    return rule
for ttl, risk, late in (("1 s life, size by the book, limit at the stop, the line beside", True, True),):
    print("==", R[q][0], ttl); B = {n: play(M, f(n, risk), "usual", late) for n in SP}; b, h = B["no part"], B["half 2.5 %, both (now)"]; sb, sh = stat(b), stat(h)
    for n, o in B.items():
        s_ = stat(o); p, r = paired(o, b, q), paired(o, h, q); d = paired_fall(o, h, q, draws=250); k = 1.0
        for _ in range(8):
            z = stat(play(M, f(n, risk, k), "usual", late))
            if abs(z[1] - sh[1]) < .1: break
            k *= sh[1] / z[1]
        c = collections.Counter(); [c.update({x["coin"]: u / 4}) for x, P, u in o]; cut = hi - (hi - lo + 1) // 4; us = sorted((u for x, P, u in o), reverse=True); mo = collections.Counter(); [mo.update({month(x["t"]): u / 4}) for x, P, u in o]
        mid = stat(play(M, f(n, risk), "mid", late))
        print(f"{n:32} {s_[0]:5.0f} / {s_[1]:3.0f} / {five(o):3.0f} (mid {mid[0]:5.0f} / {mid[1]:3.0f}) minus {s_[2]:6.0f} won {s_[3]:.0f} | less no part {s_[0]-sb[0]:+4.0f} [{p[0]:.0f} .. {p[1]:.0f}] | less half {s_[0]-sh[0]:+4.0f} [{r[0]:.0f} .. {r[1]:.0f}] fall [{d[0]:.0f} {d[1]:.0f} {d[2]:.0f}] | at half's fall {z[0]:.0f} | ten best {100*sum(us[:40])/4/s_[0]:.0f} %, last quarter {100*sum(u for x,P,u in o if x['t']//DAY>cut)/4/s_[0]:.0f} %, best month {100*max(mo.values())/s_[0]:.0f} %, without 3 best coins {s_[0]-sum(v for _,v in c.most_common(3)):.0f}")
