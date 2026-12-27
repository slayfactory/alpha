# question 3: the zero of the histogram, the first bar after the fill at which it turns to our side (Z1), and the first one simply on our side (Z0)
from sp import *
q = sys.argv[2]; L = [x for x in read(q) if x["u"]["fine"]]; print("==", R[q][0])
med = lambda v, a=.5: sorted(v)[int(len(v) * a)] if v else float("nan")
dead = [x for x in L if x["how"] == "4"]; col = [x for x in L if x["how"] == "30"]; oth = [x for x in L if x["how"] not in ("4", "30")]
print("lots a grid: stopped", len(dead) / 4, "colour", len(col) / 4, "other", len(oth) / 4)
for nm, v in (("stopped", dead), ("colour", col), ("stopped long", [x for x in dead if x["sd"] > 0]), ("stopped short", [x for x in dead if x["sd"] < 0])):
    end = lambda x: x["P"]["none"][1][-1][0]
    on = [x for x in v if x["h1"] > 0]; z1 = [x for x in v if x["P"]["Z1 1/3 stays"][0]]; z0 = [x for x in v if x["P"]["Z0 1/3 stays"][0]]
    pz = [x["sd"] * (x["z1px"] / x["p"] - 1) * 100 for x in z1]
    print(f"  {nm:14} h on our side at the fill's bar {100*len(on)/len(v):.0f} % | reach Z1 {100*len(z1)/len(v):.1f} % | reach Z0 {100*len(z0)/len(v):.1f} % | price at Z1, % our way q25/50/75 {med(pz,.25):.1f} {med(pz):.1f} {med(pz,.75):.1f}, in minus {100*sum(p<0.07 for p in pz)/max(1,len(pz)):.0f} % | Z1 after s {med([x['z1']/1000 for x in z1]):.0f}, life s {med([end(x)/1000 for x in v]):.0f}")
    never = [x for x in v if x not in z1]; print(f"      died/left before it: {len(never)/4:.1f} lots a grid, life s {med([end(x)/1000 for x in never]):.1f}, best price our way % {med([x['u']['mfe']/100 for x in never]):.1f}")
def by(o, b, f):
    A = {x["k"]: u for x, P, u in o}; B = {x["k"]: u for x, P, u in b}; return sum(A[k] - B[k] for k in A if k in B and f[k]) / 4
S = {x["k"]: x["stick"] for x in L}; cut = [med(S.values(), a) for a in (1 / 3, 2 / 3)]; print("stick terciles %", [round(c, 1) for c in cut])
groups = [("all", lambda x: True), ("long", lambda x: x["sd"] > 0), ("short", lambda x: x["sd"] < 0), ("small stick", lambda x: x["stick"] < cut[0]), ("middle", lambda x: cut[0] <= x["stick"] < cut[1]), ("large stick", lambda x: x["stick"] >= cut[1]), ("h against us at the fill", lambda x: x["h1"] <= 0), ("h ours at the fill", lambda x: x["h1"] > 0)]
for g, f in groups:
    b = play(L, lambda x: "none" if f(x) else None, "usual"); sb = stat(b); print(f"{g:26} n {len(b)/4:.0f} today {sb[0]:.0f} / {sb[1]:.0f}")
    for n in ("Z1 1/3 stays", "Z1 1/2 stays", "Z0 1/3 stays", "Z0 1/2 stays", "Z1+ 1/3 stays", "Z1 1/3 be", "Z1 all stays", "2.5% 1/3 stays", "2.5% 1/2 stays"):
        o = play(L, lambda x: n if f(x) else None, "usual"); so = stat(o); d = {x["k"]: x["how"] == "4" for x in L}; c = {k: not v for k, v in d.items()}; p = paired(o, b, q)
        print(f"     {n:16} {so[0]:6.0f} / {so[1]:3.0f} | less today {so[0]-sb[0]:+5.0f} [{p[0]:.0f} .. {p[1]:.0f}]: on the stopped {by(o,b,d):+5.0f}, on the colour's {by(o,b,c):+5.0f}")
