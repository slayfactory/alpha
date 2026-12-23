"""TK-1125 H-532: the inertia table as one svg (reads stick-end-inertia.tsv, computes nothing)."""
import csv
import sys

src, out = sys.argv[1], sys.argv[2]
rows = list(csv.reader(open(src, encoding="utf-8"), delimiter="\t"))[1:]
levels = [2.5, 5, 6, 8, 10, 15, 20]
series = [("5 % blows, all", "5%", "both", "#257de0"), ("5 % rises", "5%", "rises", "#f47230"),
          ("5 % falls", "5%", "falls", "#00b894"), ("2.5 % blows, all", "2.5%", "both", "#f2a600")]
X = lambda lv: 60 + levels.index(lv) * 80
Y = lambda v: 260 - v * 460
s = ['<svg xmlns="http://www.w3.org/2000/svg" width="720" height="330" font-family="sans-serif" font-size="12">',
     '<rect width="720" height="330" fill="#ffffff"/>',
     '<text x="20" y="20" font-size="13" fill="#191919">Median way still to go after a new extreme, as a share of the way (1 Oct - 18 Dec 2026)</text>']
for v in (0, 0.1, 0.2, 0.3, 0.4, 0.5):
    s.append(f'<line x1="50" x2="550" y1="{Y(v)}" y2="{Y(v)}" stroke="#e6e6e6"/><text x="44" y="{Y(v) + 4}" text-anchor="end" fill="#666666">{v:.1f}</text>')
for lv in levels:
    s.append(f'<text x="{X(lv)}" y="280" text-anchor="middle" fill="#666666">{lv:g}</text>')
s.append('<text x="300" y="300" text-anchor="middle" fill="#666666">level of the way at the extreme, %</text>')
s.append(f'<line x1="50" x2="550" y1="{Y(0.414)}" y2="{Y(0.414)}" stroke="#666666" stroke-dasharray="6 4" stroke-width="2"/><text x="560" y="{Y(0.414) + 4}" fill="#666666">walk without inertia 0.41</text>')
for k, (name, lst, side, color) in enumerate(series):
    pts = [(float(r[2]), float(r[8])) for r in rows if r[0] == lst and r[1] == side]
    s.append('<polyline fill="none" stroke="%s" stroke-width="2" points="%s"/>' % (color, " ".join(f"{X(l)},{Y(v)}" for l, v in pts)))
    s += [f'<circle cx="{X(l)}" cy="{Y(v)}" r="4" fill="{color}" stroke="#ffffff" stroke-width="2"><title>{name}, {l:g} %: {v:.3f}</title></circle>' for l, v in pts]
    s.append(f'<rect x="560" y="{150 + k * 22}" width="14" height="4" fill="{color}"/><text x="580" y="{156 + k * 22}" fill="#191919">{name}</text>')
s.append("</svg>")
open(out, "w", encoding="utf-8", newline="\n").write("\n".join(s))
