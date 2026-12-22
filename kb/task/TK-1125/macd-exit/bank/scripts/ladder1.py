# TK-1125 batch 17: a ladder that REACTS: order 1 = the second prick (extreme at t0+300 ms, stands 5 s); if it fills, order 2 goes D lower than the first fill price (known only after the fill), stands KE; both leave by the same 12/104/42 turn, stop of the position 0.1 % beyond the extreme (live 10 s after the last fill)
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
from sim2 import hist,DAY,ST
A=pd.read_pickle("react5.pkl"); A=A[(A.kind=="B")&(A.dp==0)&(A.W==300)&(A.wt<=5000)&A.X.isin([.04,.05])]
DS=(.005,.01,.015,.02,.03,.04); 
def one(a):
    (c,d),G=a; O=[]; parts=[x for x in (S.rd(c,d-1),S.rd(c,d),S.rd(c,d+1)) if x is not None]; t,p,q,b=[np.concatenate([x[i] for x in parts]) for i in range(4)]; m=(t>=d*DAY-300000)&(t<(d+1)*DAY+320000); t,p=t[m],p[m]; tk=np.diff(np.unique(p[:200000])); tk=tk[tk>1e-12].min(); at=lambda m:p[max(np.searchsorted(t,m,"right")-1,0)]
    for r in G.itertuples():
        t0,sd,tf,px=int(r.t0),r.sd,int(r.tf),r.px; E=(t0//ST)*ST+ST*np.arange(-800,1200); pr=p[np.maximum(np.searchsorted(t,E,"left")-1,0)]; a0=max(np.searchsorted(t,t0-1000,"right")-1,0); i1=np.searchsorted(t,E[-1]); T=t[a0:i1]; V=sd*p[a0:i1]; h=sd*hist(pr,(12,104,42)); p0=V[0]
        def leave(tl,ext):
            te=E[-1]; j=np.searchsorted(E,tl,"right"); up=np.flatnonzero(h[j:]>0)
            if len(up): w=np.flatnonzero(h[j+up[0]+1:]<h[j+up[0]:-1]); te=E[j+up[0]+1+w[0]] if len(w) else te
            k=np.searchsorted(T,tl+10000); st=np.flatnonzero(V[k:np.searchsorted(T,te)]<=ext-1e-3*abs(p0)); return min(te,T[k+st[0]]) if len(st) else te
        k=np.searchsorted(T,tf); e1=V[:k+1].min(); t1=leave(tf,e1); u1=500*(sd*((at(t1+100)-sd*2*tk)/px-1)-4.9e-4)
        for D in DS:
            for la in (0,100):   # the second order is in the book `la` ms after the first fill
                p2=px*(1-sd*D); a2=np.searchsorted(T,tf+la,"right"); z=np.flatnonzero(V[a2:np.searchsorted(T,t1)]<sd*p2*(1-sd*1e-9)); legal=V[a2-1]>=sd*p2 or la==0
                if not len(z) or not legal: O.append((c,r.job,sd,t0,r.X,D,la,0,u1,0.,u1)); continue
                t2=int(T[a2+z[0]]); tt=leave(t2,V[:a2+z[0]+1].min()); x=at(tt+100)-sd*2*tk; O.append((c,r.job,sd,t0,r.X,D,la,1,500*(sd*(x/px-1)-4.9e-4),500*(sd*(x/p2-1)-4.9e-4),u1))
    return O
if __name__=="__main__":
    K=[((c,int(d)),g) for (c,d),g in A.groupby(["coin",A.t0//DAY])]; O=[]
    with Pool(4) as P:
        for o in P.imap_unordered(one,K): O+=o
    R=pd.DataFrame(O,columns=["coin","job","sd","t0","X","D","la","two","u1","u2","alone"]); R.to_pickle("ladder1.pkl"); J=sorted(R.job.unique()); rng=np.random.default_rng(1)
    for (X,D,la),z in R.groupby(["X","D","la"]):
        y=z.u1+z.u2; b=y.groupby(((z.t0+14400000)//86400000)//3).sum().values; lo,hi=np.percentile(rng.choice(b,(2000,len(b))).sum(1),[2.5,97.5]); s=z.two==1; print(f"X {X:.0%} second {D:.1%} lower, {la:3d} ms: {len(z)} positions, second fills {s.sum()} | alone {z.alone.sum():+.0f} -> both {y.sum():+.0f} [{lo:+.0f}..{hi:+.0f}] ("+" ".join(f"{y[z.job==j].sum():+.0f}" for j in J)+f") L {y[z.sd==1].sum():+.0f} S {y[z.sd==-1].sum():+.0f} | where the second filled: alone {z.alone[s].sum():+.0f}, first {z.u1[s].sum():+.0f}, second {z.u2[s].sum():+.0f} ({z.u2[s].mean():+.2f} $ each); worst position {y.min():+.0f}")
