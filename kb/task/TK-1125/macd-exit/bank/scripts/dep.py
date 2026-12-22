# TK-1125: the ladder-free entry inside the engine's gate on a 500 $ deposit: one position at a time over all coins, and up to 2 / 3 at a time with the deposit split
import pandas as pd,numpy as np; from gtag import tag
D=tag(pd.read_pickle("react3.pkl")); D=D[D.gate]; J=sorted(D.job.unique()); print("rows",len(D))
def run(x,k,re,E0=500.):
    x=x.sort_values("tf"); op=[]; eq=E0; pk=E0; dd=0; ddp=0; n=0; mo={j:0. for j in J}; sk=0
    for tf,te,r,j in zip(x.tf,x["12|te"],x["12|usd"]/500,x.job):
        for z in sorted(o for o in op if o[0]<=tf): eq+=z[1]; mo[z[2]]+=z[1]; pk=max(pk,eq); dd=max(dd,pk-eq); ddp=max(ddp,1-eq/pk)
        op=[o for o in op if o[0]>tf]
        if len(op)>=k: sk+=1; continue
        w=(eq if re else E0)/k; op.append((te+100,w*r,j)); n+=1
    for z in sorted(op): eq+=z[1]; mo[z[2]]+=z[1]; pk=max(pk,eq); dd=max(dd,pk-eq); ddp=max(ddp,1-eq/pk)
    return n,sk,eq,mo,dd,ddp
for X,la,dp in ((.03,50,.005),(.03,100,.005),(.03,100,.01),(.04,50,.005),(.04,100,0),(.04,100,.005),(.04,100,.01),(.04,250,.005),(.05,100,.005)):
    x=D[(D.X==X)&(D.la==la)&(D.dp==dp)]; day=((x.t0+14400000)//86400000); d=x["12|usd"].groupby(day).sum().reindex(range(int(D.t0.min()//86400000),int(D.t0.max()//86400000)+2),fill_value=0)
    for k in (1,3):
        n,sk,eq,mo,dd,_=run(x,k,False); n2,_,e2,_,_,dp2=run(x,k,True); print(f"X {X:.0%} delay {la:3d} deeper {dp:.1%} | at most {k} open: {n} trades, skipped {sk} | fixed: {eq-500:+.0f} $ ("+" ".join(f"{v:+.0f}" for v in mo.values())+f") drawdown {dd:.0f} $ | reinvested 500 -> {e2:.0f} $, drawdown {dp2:.0%} | sharpe of days {d.mean()/d.std()*19.1:.1f} | MPP {x['12|usd'][x['12|usd']>0].mean():.1f} MPU mean {x['12|mae'].mean()/100:.1f} % worst 1 % {x['12|mae'].quantile(.01)/100:.0f} %")
