# his ratio: the mean plus over the mean minus, and the share won, for the rows of the live list on the usual ruler; the rows past the edges beside
from sp import *
q = sys.argv[2]; L = [x for x in read(q) if x["u"]["fine"]]; print("==", R[q][0]); b = None
for n in (("none", "none"), ("2.5% 1/3 stays",) * 2, ("2.5% 1/2 stays",) * 2, ("1.5R 1/2 stays", "2.5% 2/3 stays"), ("1.5R 1/2 stays", "2.5% all stays"), ("none", "2.5% 2/3 stays"), ("2R 1/3 stays",) * 2, ("2R 1/2 stays",) * 2, ("3R 1/2 stays",) * 2, ("3R all stays",) * 2, ("stick/1 1/2 stays",) * 2, ("Z1 1/3 stays",) * 2):
    o = play(L, lambda x: n[0] if x["sd"] > 0 else n[1], "usual"); b = b or o; s_ = stat(o); u = [z[2] for z in o]; w = [v for v in u if v > 0]; l = [v for v in u if v < 0]; p = paired(o, b, q)
    print(f"{' + '.join(dict.fromkeys(n)):34} {s_[0]:5.0f} / {s_[1]:3.0f} / {five(o):3.0f} won {s_[3]:.0f} % ratio {sum(w)/len(w)/(-sum(l)/len(l)):.2f} pluses over minuses {-sum(w)/sum(l):.2f} less today {s_[0]-stat(b)[0]:+.0f} [{p[0]:.0f} .. {p[1]:.0f}]")
z = [x for x in L if x["z1"] is not None]; v = lambda y: sorted(y["sd"] * (y["z1px"] / y["p"] - 1) * 100 for y in y_)
for nm, y_ in (("all lots, dead ones too (the page's median)", z), ("lots still open at Z1", [x for x in z if x["P"]["Z1 1/3 stays"][0]])): m = sorted(x["sd"] * (x["z1px"] / x["p"] - 1) * 100 for x in y_); print(nm, len(m) / 4, "price at Z1 q25/50/75 %", [round(m[int(len(m) * a)], 1) for a in (.25, .5, .75)])
