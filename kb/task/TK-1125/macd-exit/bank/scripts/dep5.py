# TK-1125: the second prick of the extreme on a 500 $ deposit (one 500 $ order at a time over all coins), concentration, extra cost, days
import pandas as pd,numpy as np
D=pd.read_pickle("react5.pkl"); D=D[(D.kind=="B")&(D.dp==0)&(D.wt<=5000)]; J=sorted(D.job.unique()); d0=int((D.t0.min()+14400000)//86400000)
def run(x,re,E0=500.):
    x=x.sort_values("tf"); eq=E0; pk=E0; dd=ddp=0; free=0; n=0; mo={j:0. for j in J}
    for r in x.itertuples():
        if r.tf<free: continue
        w=eq if re else E0; g=w*r.usd/500; eq+=g; mo[r.job]+=g; free=r.te+100; n+=1; pk=max(pk,eq); dd=max(dd,pk-eq); ddp=max(ddp,1-eq/pk)
    return n,eq,mo,dd,ddp
for X in (.04,.05):
    for W in (150,300,500,1000,2000):
        x=D[(D.X==X)&(D.W==W)]; u=x.usd; s=u.sum(); day=u.groupby((x.t0+14400000)//86400000).sum().reindex(range(d0,d0+79),fill_value=0); c=u.groupby(x.coin).sum().sort_values(ascending=False); t=u.sort_values(ascending=False); dd=(day.cumsum().cummax()-day.cumsum()).max()
        n,eq,mo,d,_=run(x,False); n2,e2,_,_,p2=run(x,True)
        print(f"X {X:.0%} order after {W:4d} ms: {len(x)} trades {s:+.0f} $, wr {(u>0).mean():.0%}, sharpe of days {day.mean()/day.std()*19.1:.1f}, day drawdown {dd:.0f} $, worst day {day.min():.0f} $ | MPP {u[u>0].mean():.1f} $ loss {u[u<=0].mean():.1f} $, MPU mean {x.mae.mean()/100:.1f} % worst 1 % {x.mae.quantile(.01)/100:.0f} % worst {x.mae.min()/100:.0f} %, worst trade {u.min():.0f} $ | coins {len(c)} ({(c>0).mean():.0%} +), without best 5 {s-c[:5].sum():+.0f}; without best 5 days {s-day.sort_values()[-5:].sum():+.0f}; without best 5 % trades {s-t[:len(t)//20].sum():+.0f}; extra cost 0.1/0.2 % {s-.5*len(x):+.0f}/{s-len(x):+.0f} | one 500 $ order: {n} trades {eq-500:+.0f} $ ({' '.join(f'{v:+.0f}' for v in mo.values())}) dd {d:.0f} $; reinvested 500 -> {e2:.0f} $, dd {p2:.0%}")
