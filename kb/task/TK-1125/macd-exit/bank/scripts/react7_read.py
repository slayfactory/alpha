import pandas as pd,numpy as np
D=pd.read_pickle("react7.pkl"); D["top"]=D.top.abs(); J=sorted(D.job.unique()); rng=np.random.default_rng(1)
def line(n,x):
    if len(x)<30: return
    u=x.usd; b=u.groupby(((x.t0+14400000)//86400000)//3).sum().values; lo,hi=np.percentile(rng.choice(b,(2000,len(b))).sum(1),[2.5,97.5]); m=u.groupby(x.job).sum().reindex(J,fill_value=0); print(f"{n:52s}| {len(x):4d} {u.mean():+.2f} $ wr {(u>0).mean():.0%} | {u.sum():+6.0f} [{lo:+.0f}..{hi:+.0f}] | "+" ".join(f"{v:+.0f}" for v in m)+f" | L {u[x.sd==1].sum():+.0f} S {u[x.sd==-1].sum():+.0f} | MPU {x.mae.mean()/100:.1f} % worst 1 % {x.mae.quantile(.01)/100:.0f} %, worst {u.min():.0f} $")
A=D[(D.X==.04)&(D.D==0)&(D.ex=="p12")&(D.Y==.05)]
print("(1) X 4 %, one order, 12/104/42, stop 5 %: when it fills and how high the bounce was before (whole class, no time limit up to 240 s)")
for a,b in ((0,100),(100,300),(300,1000),(1000,3000),(3000,5000),(5000,20000),(20000,300000)): line(f"filled {a}-{b} ms",A[(A.wt>=a)&(A.wt<b)])
for a,b in ((0,25),(25,50),(50,100),(100,200),(200,400),(400,1e9)): line(f"highest bounce before the fill {a/100:.2f}-{b/100:.2f} %",A[(A.top>=a)&(A.top<b)])
print("\n(2) the life of the order by event: it is taken away when the bounce reaches B")
for X in (.04,.05):
    for ex in ("p12","flow"):
        G=D[(D.X==X)&(D.D==0)&(D.ex==ex)&(D.Y==.05)]; line(f"X {X:.0%} {ex} 5 s (clock)",G[G.wt<=5000])
        for B in (50,100,150,200,300,400): line(f"X {X:.0%} {ex} until a bounce of {B/100:.1f} %",G[G.top<B])
        for H in (.25,.5,.75,1): line(f"X {X:.0%} {ex} until {H:.0%} of the way back",G[G.back<H])
print("\n(3) the second order, life of the first until a bounce of 2 %")
for X in (.04,.05):
    for ex in ("p12","p6","flow"):
        for Y in (.03,.05,9.):
            for d in (0,.005,.01,.02,.03): line(f"X {X:.0%} {ex} stop {'none' if Y>1 else f'{Y:.0%}'} second {d:.1%}",D[(D.X==X)&(D.ex==ex)&(D.Y==Y)&(D.D==d)&(D.top<200)])
