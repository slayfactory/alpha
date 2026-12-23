# TK-1125 batch 13: what helps INSIDE the engine's gate for the ladder-free entry: exits by market, the hour, the coin's day volume, wait of the fill, depth of the blow; 2-of-3 months rule for thresholds
import pandas as pd,numpy as np; from gtag import tag
D=tag(pd.read_pickle("react3.pkl")); G=D[D.gate].copy(); J=sorted(G.job.unique()); rng=np.random.default_rng(1)
def band(x,k):
    b=x[k].groupby(((x.t0+14400000)//86400000)//3).sum().values; return np.percentile(rng.choice(b,(2000,len(b))).sum(1),[2.5,97.5]) if len(b) else (0,0)
def line(n,x,k="12|usd"):
    if not len(x): return
    a,b=band(x,k); m=x.groupby("job")[k].sum().reindex(J,fill_value=0); print(f"{n:44s}| {len(x):5d} {x[k].mean():+.2f} $ wr {(x[k]>0).mean():.0%} | {x[k].sum():+6.0f} [{a:+.0f}..{b:+.0f}] | "+" ".join(f"{v:+.0f}" for v in m)+f" | L {x[k][x.sd==1].sum():+.0f} S {x[k][x.sd==-1].sum():+.0f} | MPU 1 % {x[k.split('|')[0]+'|mae'].quantile(.01)/100:.0f} %")
for X,la,dp in ((.04,50,.005),(.04,100,.005)):
    x=G[(G.X==X)&(G.la==la)&(G.dp==dp)].copy(); print(f"\n## X {X:.0%} {la} ms {dp:.1%}")
    for k,n in (("12","12/104/42"),("12m","12/104/42 median of 3"),("6m","6/52/21 median of 3"),("8","8/70/28"),("20","20/170/70"),("t5","hold 5 s (control)"),("t10","hold 10 s (control)"),("t20","hold 20 s (control)"),("t60","hold 60 s (control)")): line("exit "+n,x,k+"|usd")
    h=((x.t0+14400000)//3600000)%24
    for a in range(0,24,4): line(f"hour {a}-{a+4} GMT+4",x[(h>=a)&(h<a+4)])
    for a,b in ((0,20e6),(20e6,70e6),(70e6,3e8),(3e8,1e12)): line(f"volume of the day before {a/1e6:.0f}-{b/1e6:.0f} M$",x[(x.vprev>=a)&(x.vprev<b)])
    for a,b in ((0,20),(20,100),(100,300),(300,1001)): line(f"filled {a}-{b} ms after the order",x[(x.wait>=a)&(x.wait<b)])
    for a,b in ((-9,-.06),(-.06,-.05),(-.05,-.04),(-.04,-.03),(-.03,9)): line(f"blow at the order {a:.0%}..{b:.0%}",x[(x.mv>=a)&(x.mv<b)])
    q=((x.t0//1000)%900)//60
    line("minute 0-2 of a quarter hour",x[q<3]); line("minute 3-14",x[q>=3])
    y=x.sort_values("t0"); pv=y.groupby("coin").t0.diff()/60000; line("first blow of the coin in 8 h",y[~(pv<480)]); line("blow 1-30 min after the last one",y[pv<30]); line("blow 30-480 min after the last one",y[(pv>=30)&(pv<480)])
