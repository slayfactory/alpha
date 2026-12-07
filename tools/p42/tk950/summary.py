"""TK-950: print the q 2 % looks of a model3 results.json (both proxies)."""
import json,sys
R=json.load(open(sys.argv[1]))
for pr in ("A","B"):
    X=[r for r in R if r["proxy"]==pr]
    print(pr,"passed looks",sum(r["passed"] for r in X),"of",len(X),"year-passes",sum(v["passed"] for r in X for v in r["years"].values()))
    for r in X:
        if r["q"]!=2: continue
        s=" | ".join(f"{y}: n{v['n']} {v['lat']['4']['lines']['sum']:+.0f} st{v['lat']['4']['lines']['stop'][0]}({v['lat']['4']['lines']['stop'][1]:+.0f}) sm{v['lat']['4']['lines']['small'][0]}({v['lat']['4']['lines']['small'][1]:+.0f}) w{v['lat']['4']['lines']['win'][0]} hi{v['lat']['4']['highs']} gap{v['lat']['4']['gap']:.0f} null95 {v['p95']:+.0f} pct{round(v['pct'])} base{v['base']['sum']:+.0f} st{v['base']['stop'][0]} touch{v['touch']['sum']:+.0f} 200ms{v['lat']['200']['lines']['sum']:+.0f}" for y,v in r["years"].items())
        print(" ",r["var"],r["lab"],r["mode"],s)
