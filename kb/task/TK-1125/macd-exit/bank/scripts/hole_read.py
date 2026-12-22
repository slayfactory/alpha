# reading of hole.pkl: does the other side of the book tell a real move from a hole? $ a phase, LYN out; gain = leaving at W+100 ms by market instead of the book's own exit
import numpy as np,pandas as pd
r=pd.read_pickle("hole.pkl"); r["b"]=(r.t0+4*3600000)//86400000//3; bs=sorted(r.b.unique()); ix=np.random.default_rng(1).integers(0,len(bs),(3000,len(bs))); J=sorted(r.job.unique()); WS=(20,50,100,250,500,1000,3000)
def g(D,x):
    f=D.groupby(x.b).sum().reindex(bs,fill_value=0).values/4; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda m:D[m].sum()/4
    return f"{s(D==D):+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in J)+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | ph "+" ".join(f"{D[x.phase==p].sum():+.0f}" for p in (0,250,500,750))
def auc(y,x):
    m=x.notna(); y,x=y[m],x[m]; k=x.rank(); a=y.sum(); return (k[y].sum()-a*(a+1)/2)/(a*(len(y)-a))
for ce in (4034,4005):
    X=r[r.cell==ce].copy(); print(f"\n######## cell {ce}: {len(X)/4:.0f} positions, {X.base.sum()/4:+.0f} $")
    for nm,x in (("all",X),("3+ limits in 1 s",X[X.n1>=3]),("6+",X[X.n1>=6])):
        print(f"\n== {nm}: {len(x)/4:.0f}, {x.base.sum()/4:+.0f} $. AUC of the final win: other side gone (o) | our side gone (s) | nearest print of the other side to the old price (omax) | its share of $ (uo) | extreme (m)")
        for W in WS: print(f"  {W:5d} ms "+" | ".join(f"{k} {auc(x.base>0,x[k+str(W)]):.2f}" for k in ("o","s","omax","uo","m"))+f" | other side still within 25 % of the old price: {(x[f'o{W}']<.25).mean():.0%}, prints of it {x[f'no{W}'].median():.0f}")
        if nm=="6+": bins=[-9,.35,.7,9]
        else: bins=[-9,0,.25,.5,.75,.95,9]
        for W in (50,100,250,1000):
            for k in ("o","omax"):
                q=pd.cut(x[f"{k}{W}"],bins); print(f"    {k}{W:<4d} "+" | ".join(f"{i}: {len(v)/4:.0f} book {v.base.sum()/4:+.0f} leave {v[f'lv{W}'].sum()/4:+.0f}" for i,v in x.groupby(q,observed=True)))
    print("\n== leave at W+100 ms when the other side has gone too (o >= x), otherwise the book's exit; the control = leave the same positions count by our side alone (s)")
    for W in (100,250,500,1000):
        for th in (.35,.5,.7,.85):
            for k in ("o","omax"):
                m=X[f"{k}{W}"]>=th; D=(X[f"lv{W}"]-X.base).where(m,0); ms=X[f"s{W}"].rank(ascending=False)<=m.sum(); Ds=(X[f"lv{W}"]-X.base).where(ms,0); print(f"  {k}{W} >= {th}: {m.sum()/4:5.0f} leave | {g(D,X)} | control {Ds.sum()/4:+.0f}")
    print("\n== a resting exit in the hole: delay after the first fill, share of the way to the other side's price, ms kept; then the book's exit")
    for lat in (5,20,50,100):
        for sh in (1.,.75,.5):
            for keep in (200,1000):
                k=f"{lat}_{sh}_{keep}"; D=X["mk"+k]-X.base; h=X["hit"+k]; print(f"  {lat:3d} ms, {sh:.2f}, {keep:4d} ms: filled {h.mean():.0%}, book {X['mk'+k].sum()/4:+6.0f} | gain {g(D,X)} | 6+ {D[X.n1>=6].sum()/4:+.0f} | filled ones: here {X['mk'+k][h].sum()/4:+.0f}, book {X.base[h].sum()/4:+.0f}")
