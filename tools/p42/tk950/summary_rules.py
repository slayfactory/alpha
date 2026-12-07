"""TK-950: rule cells ranked on 2025 / 2026 per proxy (rules3 results.json)."""
import json,sys
R=json.load(open(sys.argv[1]))
for pr in ("A","B"):
    X=[r for r in R if r["proxy"]==pr]
    print(pr,"passes 2026:",sum(r["pass"]["2026"] for r in X),"rev 2025:",sum(r["pass"]["2025"] for r in X))
    for r in sorted(X,key=lambda r:r["rank"]["2025"])[:6]+sorted(X,key=lambda r:r["rank"]["2026"])[:4]:
        a,b=r["years"]["2025"],r["years"]["2026"]
        f=lambda v:f"n{v['n']} {v['lat']['4']['lines']['sum']:+.0f} st{v['lat']['4']['lines']['stop'][0]}({v['lat']['4']['lines']['stop'][1]:+.0f}) sm{v['lat']['4']['lines']['small'][0]}({v['lat']['4']['lines']['small'][1]:+.0f}) same{v['same_part']:+.0f} pct{v['pct'] if v['pct'] is None else round(v['pct'])}"
        print(" ",r["rank"]["2025"],r["rank"]["2026"],r["fam"],r["cell"],"|",f(a),"|",f(b))
