# TK-1125 H-617: where a row's $ come from - every fine lot (no deposit), its gain over the whole lot, apart for stopped and colour lots.
# A side count over stored pieces. usage: parts.py <critic dir> <work dir> <fj|od>
import sys
sys.path.insert(0, sys.argv[1])
import sp
sp.S = sys.argv[2] + "/"
L = [x for x in sp.read(sys.argv[3]) if x["u"]["fine"]]
for n in ("mix limit", "half limit", "turn 100ms sec 1/3", "turn 25ms sec 1/3", "turn 25ms bars 1/3", "give back a half after +1 % 1/3", "at once (control) 1/3"):
    out = []
    for how, nm in (("4", "stopped"), ("30", "colour")):
        v = [x for x in L if x["how"] == how]
        g = [sum(p[1 + 1] for p in x["P"][n][1]) - x["P"]["none"][1][0][2] for x in v]
        part = [g_ for x, g_ in zip(v, g) if x["P"][n][0] > 0]
        out.append(f"{nm}: {sum(g) / 4:+.0f} $ on {len(part) / 4:.0f} lots a grid with the part (of {len(v) / 4:.0f})")
    print(f"{sys.argv[3]}\t{n}\t" + "\t".join(out))
