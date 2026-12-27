# gate: the page's stopped / colour split of a third (parts.tsv); then the room of the sign as a whole exit by where the price stands at the sign
from es import *
q = sys.argv[2]; L = signs(q); print("==", R[q][0], "lots", len(L), "| the reader's stored result apart from mine, lots", sum(abs(x["stored"] - x["net"]) > .05 for x in L))
SG = ("turn 100ms sec", "turn 50ms sec", "turn 25ms sec", "turn 100ms bars", "turn 50ms bars", "turn 25ms bars", "zero 100ms bars", "zero 50ms bars", "zero 25ms bars", "turn 80 prints", "zero 80 prints", "touch")
def g(x, z, c): return (sale(x, z[2], c) - x["net"]) * x["size"] * 1e-4 / 4
for n in SG:
    v = [(x, x["s"][(n, 0)]) for x in L if (n, 0) in x["s"]]; print(f"{n:16} a third: stopped {sum(g(x,z,COST[n]) for x,z in v if x['dying'])/3:+.0f}, colour {sum(g(x,z,COST[n]) for x,z in v if not x['dying'])/3:+.0f}")
B = (-1e9, -200, -100, -50, 0, 50, 100, 150, 200, 250, 1e9)
print("the whole lot sold at the sign, $ a grid: stopped saved / colour's lost (lots a grid) by the last print's place at the sign, % our way")
print(" " * 18 + "".join(f"{('<' + str(b/100)) if a < -1e8 else ('>' + str(a/100)) if b > 1e8 else str(a/100) + '..' + str(b/100):>22}" for a, b in zip(B, B[1:])))
for n in SG:
    for sd in (0, 1, -1):
        row = ""
        for a, b in zip(B, B[1:]):
            v = [(x, x["s"][(n, 0)]) for x in L if (n, 0) in x["s"] and a < x["s"][(n, 0)][4] <= b and sd in (0, x["sd"])]; d = sum(g(x, z, COST[n]) for x, z in v if x["dying"]); c = sum(g(x, z, COST[n]) for x, z in v if not x["dying"]); row += f"{d:+5.0f}/{c:+5.0f}={d+c:+4.0f} ({len(v)/4:.0f})".rjust(22)
        print(f"{n if not sd else '':15}{ {0:'  ',1:' L',-1:' S'}[sd]} {row}")
