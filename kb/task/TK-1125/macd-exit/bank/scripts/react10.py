# TK-1125 batch 30: the ladder keeps its distance: a limit stands in the book only while the price of W ms ago was at least X % away from it (pull and put arrive W ms late). Of the stored lots stay those whose price W ms before the fill was X % or more from the limit; the position is replayed from them: own MACD from the last fill, stop 5 % from the average awake at once
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import numpy as np,pandas as pd
from multiprocessing import Pool
from react9r import load,bars,sim,usd,MO,DAY,NONE
XS=(0.,.3,.5,.75,1.,1.5,2.); WS=(50,200,500)
def one(a):
    c,d,G=a; r=load(c,d); B=[]
    if r is None: return B
    t,p,cs,tk=r
    for (ce,ph,job,pos,sd),g in G.groupby(["cell","phase","job","pos","sd"]):
        g=g.assign(o=-sd*g.p_in).sort_values(["t_in_ms","o"]); ti,pi=g.t_in_ms.values.astype(np.int64),g.p_in.values.astype(float); E,X=bars(t,p,cs,int(ti[0]),MO[ph],sd); e=np.searchsorted(t,E[-1])
        for W in WS:
            q=p[np.maximum(np.searchsorted(t,ti-W,"right")-1,0)]; w=100*sd*(q/pi-1)
            for x in XS:
                if x==0 and W!=200: continue
                m=w>=x if x>0 else np.ones(len(ti),bool)
                if not m.any(): continue
                a1,b1=ti[m],pi[m]; k0=np.searchsorted(t,a1[0]); T,V=t[k0:e],sd*p[k0:e]
                if len(T)<2: continue
                for ex in ("p6","p12"):
                    for N in (1,3,5,99):
                        u=usd(t,p,tk,sd,sim(T,V,0,sd,a1,b1,0,.01,N,.05,E,X[ex],X[ex],0,V[0]))
                        if u: B.append((ce,ph,c,job,pos,sd,int(ti[0]),len(ti),ex,W,x,N,*u))
    return B
if __name__=="__main__":
    L=[]
    for nm,cells in (("two-set",[4034]),("state-exit",[4220]),("ladder",[4350])):
        for ph in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/{nm}/p{ph}/fills.tsv",sep="\t",usecols=["cell","job","coin","pos","sd","t_in_ms","p_in","net_usd"]); L.append(x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")].assign(phase=ph))
    x=pd.concat(L,ignore_index=True); x["d"]=x.groupby(["cell","phase","job","coin","pos"]).t_in_ms.transform("min")//DAY; K=[(c,int(d),g) for (c,d),g in x.groupby(["coin","d"])]; print("coin-days",len(K),flush=True); B=[]
    with Pool(int(sys.argv[1])) as P:
        for i,b in enumerate(P.imap_unordered(one,K,chunksize=2)):
            B+=b
            if i%200==0: print(i,flush=True)
    pd.DataFrame(B,columns=["cell","phase","coin","job","pos","sd","t0","lots","ex","W","X","N","n","usd","te","mae","mfe","tf","coins","pout"]).to_pickle("/data/tk1125/top-loss/react10.pkl"); print("done",len(B))
