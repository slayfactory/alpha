import pandas as pd,numpy as np
D=pd.read_pickle("react3.pkl"); J=sorted(D.job.unique()); D["day"]=(D.t0+4*3600000)//86400000; D["b"]=D.day//3; D["d"]=D.t0//86400000; bs=sorted(D.b.unique()); ix=np.random.default_rng(1).integers(0,len(bs),(2000,len(bs))); K=pd.read_pickle("react.pkl"); K=set(zip(K.coin,K.t0//86400000)); D["inn"]=[k in K for k in zip(D.coin,D.d)]
def line(nm,x,k="12"):
    v=x[k+"|usd"]
    if len(x)<15: print(f"{nm:52s} | {len(x):5d}"); return
    f=v.groupby(x.b).sum().reindex(bs,fill_value=0).values; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda m:v[m].sum(); w=np.sort(v.values)[::-1]; bc=v.groupby(x.coin).sum().sort_values()
    print(f"{nm:52s} | {len(x):5d} {v.mean():+.2f} $ wr {(v>0).mean():.0%} | {v.sum():+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in J)+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | without top 10 trades {w[10:].sum():+.0f}, without best coin {v.sum()-bc.iloc[-1]:+.0f} ({bc.index[-1]}) | coins {x.coin.nunique()} | MPU 1 % {x[k+'|mae'].quantile(.01)/100:.0f} % worst {v.min():.0f}")
P=lambda X,la,dp:D[(D.X==X)&(D.la==la)&(D.dp==dp)]
print("events on",D.coin.nunique(),"coins; rows",len(D))
for X in (.03,.04,.05):
    for la in (50,100,250):
        for dp in (0,.005,.01): x=P(X,la,dp); line(f"all coins: X {X:.0%} delay {la} deeper {dp:.1%}",x)
for la in (50,100,250):
    x=P(.04,la,.005); print(); line(f"X 4 % 0.5 % delay {la}: on the stored book's coin-days",x[x.inn]); line("   on the other coin-days",x[~x.inn])
    for lo,hi in ((0,5e6),(5e6,2e7),(2e7,7e7),(7e7,3e8),(3e8,1e12)): line(f"   volume of the day before {lo/1e6:.0f}-{min(hi/1e6,99999):.0f} M$",x[x.vprev.between(lo,hi)])
    line("   no day before (new listing)",x[x.vprev.isna()])
    for k in ("12m","6m","8","20","t10","t20"): line(f"   exit {k}",x,k)
    dd=x.groupby("day")["12|usd"].sum().reindex(range(int(D.day.min()),int(D.day.max())+1),fill_value=0); c=dd.cumsum(); print(f"   days: sharpe {dd.mean()/dd.std()*19.1:.1f}, days in plus {np.mean(dd[dd!=0]>0):.0%}, drawdown {(c.cummax()-c).max():.0f} $, open at once max",max([0]+[int(((x.tf<=t)&(x['12|te']>t)).sum()) for t in x.tf]))
print("\none 500 $ position at a time over all coins")
for la in (50,100,250):
    for X,dp in ((.03,.005),(.04,0),(.04,.005),(.04,.01),(.05,.005)):
        for nm,m in (("all coins",lambda z:z.tf>0),("volume 20 M$+",lambda z:z.vprev>=2e7)):
            x=P(X,la,dp); x=x[m(x)].sort_values("tf"); busy=0; eq=500.; pk=500.; dd=0; e2=500.; pk2=500.; d2=0; n=0; mo={j:0 for j in J}
            for tf,te,u,j in zip(x.tf,x["12|te"],x["12|usd"],x.job):
                if tf<busy: continue
                busy=te+100; n+=1; eq+=u; mo[j]+=u; pk=max(pk,eq); dd=max(dd,pk-eq); e2*=1+u/500; pk2=max(pk2,e2); d2=max(d2,1-e2/pk2)
            print(f"  delay {la:3d} X {X:.0%} deeper {dp:.1%} {nm:14s}: {n} trades {eq-500:+.0f} $ ("+" ".join(f"{v:+.0f}" for v in mo.values())+f") drawdown {dd:.0f} $ | reinvested 500 → {e2:.0f} $, drawdown {d2:.0%}")
