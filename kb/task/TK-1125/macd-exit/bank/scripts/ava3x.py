# TK-1125 batch 29 (critic round 3, «worth a cheap count first»): the avalanche is recognised at the moment it starts. The stored ladder stands; when k rungs fill within W ms the rungs left are cancelled (F ms of flight) and a further lot comes only at the running extreme after a bounce of Z. Controls: the stored ladder, a ladder that only stops at k rungs in W (no bounce lots), bounce from the first lot (react9). Stop 5 % from the average awake at once
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import react9r as R,numpy as np,pandas as pd
from numba import njit
from multiprocessing import Pool
@njit(cache=True)
def simx(t,V,sd,ti,pi,k,W,Z,F,N,Y,E,nx):
    # stored rungs until k of them fill within W ms (the stored fills of the next F ms still come: the cancel is in flight), then at most N lots in all, each further one at the running extreme after a bounce of Z (order in the book F ms later)
    n=0; w=0.0; avg=0.0; te=E[-1]; m=0; lo=0.0; hi=0.0; ts=-1; L=9e18; tb=-1; tf=ti[0]
    for i in range(len(t)):
        if n and t[i]>=te: return n,w,te,avg,lo,hi,tf,ts
        v=V[i]
        while m<len(ti) and t[i]>=ti[m] and (ts<0 or ti[m]<=ts+F):
            w+=1/pi[m]; n+=1; avg=n/w; te=nx[np.searchsorted(E,t[i],"right")]; lo=hi=0.0; L=min(L,v,sd*pi[m])
            if ts<0 and m>=k-1 and ti[m]-ti[m-k+1]<=W: ts=ti[m]
            m+=1; tb=-1
        if ts>=0 and t[i]>ts+F:
            if v<L:
                if tb>=0 and t[i]>=tb+F and n<N:
                    w+=1/(sd*L); n+=1; avg=n/w; te=nx[np.searchsorted(E,t[i],"right")]; lo=hi=0.0
                L=v; tb=-1
            elif tb<0 and (v-L)/abs(L)>=Z: tb=t[i]
        elif v<L: L=v
        if n:
            g=v/avg-sd
            if g<lo: lo=g
            if g>hi: hi=g
            if v<=sd*avg*(1-sd*Y): return n,w,t[i],avg,lo,hi,tf,ts
    return n,w,te,avg,lo,hi,tf,ts
def one(a):
    c,d,job,G=a; B=[]; r=R.load(c,d)
    if r is None: return B
    t,p,cs,tk=r
    for (ce,ph,pos,sd),g in G.groupby(["cell","phase","pos","sd"]):
        g=g.assign(o=-sd*g.p_in).sort_values(["t_in_ms","o"]); ti,pi=g.t_in_ms.values.astype(np.int64),g.p_in.values.astype(float); t0=int(ti[0]); E,X=R.bars(t,p,cs,t0,R.MO[ph],sd); k0=np.searchsorted(t,t0); e=np.searchsorted(t,E[-1]); T,V=t[k0:e],sd*p[k0:e]
        if len(T)<2: continue
        nx=X["p6" if ce==4034 else "p12"]
        def put(tag,u,ts): B.append((ce,ph,c,job,pos,sd,t0,len(ti),int(ti[min(len(ti),6)-1]-ti[0]),*tag,*u,ts))
        put(("static",0,0,0.,0,99),R.usd(t,p,tk,sd,R.sim(T,V,0,sd,ti,pi,0,.01,99,.05,E,nx,nx,0,V[0])),-1)
        for Z in (.005,.01): put(("bounce",1,0,Z,50,5),R.usd(t,p,tk,sd,R.sim(T,V,0,sd,ti,pi,1,Z,5,.05,E,nx,nx,0,V[0])),-1)
        for k in (2,3,4):
            for W in (100,300,1000):
                for F in (50,200):
                    for Z,N in ((.005,10),(.01,10),(9.,0)):
                        q=simx(T,V,sd,ti,pi,k,W,Z,F,N,.05,E,nx); put(("switch",k,W,Z,F,N),R.usd(t,p,tk,sd,q[:7]),int(q[7]))
    return B
if __name__=="__main__":
    L=[]
    for nm,cells in (("two-set",[4034]),("ladder",[4350])):
        for ph in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/{nm}/p{ph}/fills.tsv",sep="\t",usecols=["cell","job","coin","pos","sd","t_in_ms","p_in","net_usd"]); L.append(x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")].assign(phase=ph))
    x=pd.concat(L,ignore_index=True); x["d"]=x.groupby(["cell","phase","job","coin","pos"]).t_in_ms.transform("min")//R.DAY; K=[(c,int(d),str(pd.Timestamp(int(d)*R.DAY,unit="ms"))[:7],g) for (c,d),g in x.groupby(["coin","d"])]; print("coin-days",len(K),flush=True); B=[]
    if len(sys.argv)>2: K=K[:int(sys.argv[2])]
    with Pool(int(sys.argv[1])) as P:
        for b in P.imap_unordered(one,K,chunksize=2): B+=b
    pd.DataFrame(B,columns=["cell","phase","coin","job","pos","sd","t0","lots","t6","kind","k","W","Z","F","N","n","usd","te","mae","mfe","tf","coins","pout","ts"]).to_pickle("ava3x.pkl"); print("done",len(B),flush=True)
