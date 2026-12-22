# TK-1125: what was visible BEFORE the first fill of the big losers (<= -100 $): each mark cut into fifths, $ a phase; site book (4034) and the wide exit (4005)
import pandas as pd,numpy as np
src=open("/data/tk1125/top-loss/dayvol.py").read(); exec(src[:src.index("V=o.sort_values")])
s["am1"]=s.m1; s["turn"]=s.v60/s.v24*24; s["burst"]=s.v1m/s.v60*60; s["aday"]=s.day.abs()
F=["rng60","aday","day","m10","m60","m300","m3600","sig10","turn","burst","agg5","btc60"]; V=s.sort_values("t0")
for ce,nm in ((4034,"site book"),(4005,"exit 12/104/42")):
    g=book(ce).sort_values("t0"); g=pd.merge_asof(g,V[["t0","coin","sd"]+F].drop_duplicates(["coin","sd","t0"]),on="t0",by=["coin","sd"],direction="nearest",tolerance=1500); print(f"\n#### {nm}: matched {g.rng60.notna().mean():.2f}, <= -100 $: {(g.net<=-100).sum()/4:.1f} a phase, {g.net[g.net<=-100].sum()/4:+.0f} $"); g=g.dropna(subset=["rng60"])
    for f in F:
        q=pd.qcut(g[f].rank(method="first"),5,labels=False); r=[]
        for i in range(5):
            x=g[q==i]; r.append(f"{x[f].iloc[0]*0+x[f].min():.3g}.. {x.net.sum()/4:+.0f} (big {(x.net<=-100).sum()/4:.0f}: {x.net[x.net<=-100].sum()/4:+.0f})")
        t=g[q==4]; print(f"{f:6s} "+" | ".join(r)+" || top fifth by month "+" ".join("%+.0f"%(t[t.job==j].net.sum()/4) for j in sorted(g.job.unique())))
    for c,a in (("AKEUSDT","2026-11-28 05:45:59"),("POWERUSDT","2026-12-12 09:55:14")):
        T=pd.Timestamp(a).value//10**6; x=g[(g.coin==c)&(abs(g.t0-T)<5000)]
        if len(x): print(c,{f:f"{x[f].iloc[0]:.3g} (pct {100*(g[f]<x[f].iloc[0]).mean():.0f})" for f in F})
