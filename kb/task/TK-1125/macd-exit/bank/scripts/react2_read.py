import pandas as pd,numpy as np
D=pd.read_pickle("react2.pkl"); J=sorted(D.job.unique()); D["b"]=(D.t0+4*3600000)//86400000//3; bs=sorted(D.b.unique()); ix=np.random.default_rng(1).integers(0,len(bs),(2000,len(bs))); N=["12","12m","6m","8","20","t5","t10","t20","t60"]
def line(nm,x,k):
    v=x[k+"|usd"]; f=v.groupby(x.b).sum().reindex(bs,fill_value=0).values; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda m:v[m].sum()
    return f"{nm} | {len(x):5d} {v.mean():+.2f} $ wr {(v>0).mean():.0%} | {v.sum():+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in J)+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | MPU 1 % {x[k+'|mae'].quantile(.01)/100:.0f} %"
print("## (A) surface, exit 12/104/42, order stands 1 s: sum $ (trades)")
for la in sorted(D.la.unique()):
    print(f"delay {la} ms: X down, deeper across "+" ".join(f"{d:.2%}" for d in sorted(D.dp.unique())))
    for X in sorted(D.X.unique()): print(f"  {X:.1%}: "+"  ".join(f"{x['12|usd'].sum():+6.0f} ({len(x)}, {x['12|usd'].mean():+.2f})" for d in sorted(D.dp.unique()) for x in [D[(D.X==X)&(D.la==la)&(D.dp==d)&(D.wait<=1000)]]))
print("\n## (B) exits at X 4 %, 0.5 % deeper, 1 s")
for la in (50,100,250):
    x=D[(D.X==.04)&(D.la==la)&(D.dp==.005)&(D.wait<=1000)]
    for k in N: print(line(f"  delay {la:3d} exit {k:4s} held {np.median((x[k+'|te']-x.tf)/1e3):5.1f} s",x,k))
print("\n## (C) deposit 500 $, one position at a time over all coins")
for la in (50,100,250):
    for X,dp in ((.03,.005),(.035,.005),(.04,.005),(.04,0),(.04,.01)):
        x=D[(D.X==X)&(D.la==la)&(D.dp==dp)&(D.wait<=1000)].sort_values("tf"); busy=0; eq=500.; e2=500.; pk=500.; dd=0; pk2=500.; dd2=0; n=0; mo={j:0 for j in J}
        for tf,te,u,j in zip(x.tf,x["12|te"],x["12|usd"],x.job):
            if tf<busy: continue
            busy=te+100; n+=1; eq+=u; mo[j]+=u; pk=max(pk,eq); dd=max(dd,pk-eq); e2*=1+u/500; pk2=max(pk2,e2); dd2=max(dd2,1-e2/pk2)
        print(f"  delay {la:3d} X {X:.1%} deeper {dp:.1%}: {n} trades, fixed 500 $: {eq-500:+.0f} $ ("+" ".join(f"{v:+.0f}" for v in mo.values())+f"), drawdown {dd:.0f} $ | reinvested: 500 → {e2:.0f} $, drawdown {dd2:.0%}")
