# TK-1125: how fragile the gated ladder-free entry is: concentration by coin / day / trade, extra cost, neighbours of the gate
import pandas as pd,numpy as np; from gtag import tag
D=tag(pd.read_pickle("react3.pkl")); J=sorted(D.job.unique()); print(list(D.columns))
G=D[D.gate]
for X,la,dp in ((.03,50,.005),(.03,100,.01),(.04,50,.005),(.04,100,.005),(.04,250,.005),(.05,50,.005)):
    x=G[(G.X==X)&(G.la==la)&(G.dp==dp)]; u=x["12|usd"]; s=u.sum()
    c=u.groupby(x.coin).sum().sort_values(ascending=False); d=u.groupby((x.t0+14400000)//86400000).sum().sort_values(ascending=False); t=u.sort_values(ascending=False)
    print(f"X {X:.0%} {la} ms {dp:.1%}: n {len(x)}, {s:+.0f} $ | coins {len(c)}, {(c>0).mean():.0%} positive; without best 1/3/5 coins {s-c[:1].sum():+.0f}/{s-c[:3].sum():+.0f}/{s-c[:5].sum():+.0f} ({', '.join(c.index[:3])}) | days {len(d)}, {(d>0).mean():.0%} positive; without best 1/3/5 days {s-d[:1].sum():+.0f}/{s-d[:3].sum():+.0f}/{s-d[:5].sum():+.0f} | without best 1 %/5 % trades {s-t[:max(1,len(t)//100)].sum():+.0f}/{s-t[:len(t)//20].sum():+.0f} | extra cost 0.1/0.2/0.3 % a trade {s-.5*len(x):+.0f}/{s-len(x):+.0f}/{s-1.5*len(x):+.0f} | median trade {u.median():+.2f} $")
    print("    half-months:"," ".join(f"{v:+.0f}" for v in u.groupby(((x.t0+14400000)//86400000-x.t0.min()//86400000)//10).sum()),"| L",f"{u[x.sd==x.sd.max()].sum():+.0f}","other",f"{u[x.sd==x.sd.min()].sum():+.0f}")
