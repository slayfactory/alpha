# Glue: review draws over stored lots: money, furthest fall, won of 100 on 79 new days; no tape, no book, no rule rests on it.
from base import *
G=pd.read_pickle(P+"lots4.pkl"); GL=pd.read_pickle(O+"/glate.pkl"); GL["day"]=GL.t_in_ms//86400000; print("late set",len(GL)/4,GL.usd.sum()/4,"won %.1f"%(100*(GL.usd>0).mean()))
r=np.random.default_rng(1); print("won seen %.1f"%(100*(G.usd>0).mean()),"Nov-Dec %.1f"%(100*(G.usd[G.mo>10]>0).mean()))
def sim(G,cut,draws=2500,scale=1.0,twice=True):
    lots=[[g.sort_values("t_out_ms") for _,g in [(p,q) for p,q in G.groupby("phase")]]]; bl=(G.day-B0)//3; A={}
    for p,q in G.groupby("phase"):
        q=q.sort_values("t_out_ms"); bb=(q.day-B0)//3; A[p]=[q.usd.values[bb.values==i]*scale-cut for i in range(27)]
    ph=list(A); S=np.array([[x.sum() for x in A[p]] for p in ph]); n=np.array([[len(x) for x in A[p]] for p in ph]); w=np.array([[(x>0).sum() for x in A[p]] for p in ph])
    out=[]
    for _ in range(draws):
        i=r.integers(0,27,27); 
        if twice: i=i[r.integers(0,27,27)]
        p=r.integers(0,4); c=np.r_[0,np.cumsum(np.concatenate([A[ph[p]][j] for j in i]))]; out.append((S[:,i].sum(1).mean(),(np.maximum.accumulate(c)-c).max(),100*w[p,i].sum()/max(1,n[p,i].sum())))
    o=np.array(out); return o
def say(nm,o): print(nm,"$ %.0f"%o[:,0].mean(),np.percentile(o[:,0],[2.5,16,84,97.5]).round(0),"under 0 %.1f"%(100*(o[:,0]<0).mean()),"| fall mean %.0f median %.0f"%(o[:,1].mean(),np.median(o[:,1])),np.percentile(o[:,1],[16,84,95]).round(0),"| won %.1f"%o[:,2].mean(),np.percentile(o[:,2],[2.5,16,84,97.5]).round(1))
n=len(G)/4; say("cut 1.10 a lot",sim(G,1.10)); say("scaled",sim(G,0,scale=500/947.7)); say("late set to 500",sim(GL,(GL.usd.sum()/4-500)/(len(GL)/4)))
Z=G[~(G.hc>=20)]; say("without the 15 crowded hours, cut 1.10",sim(Z,1.10))
# a crash hour more: each path gets one hour of 20+ coins drawn from the 15, with the stops of the crowd
Q=G[G.hc>=20]; hrs=[g.groupby("phase").usd.sum().reindex([0,250,500,750],fill_value=0).mean() for _,g in Q.groupby("hr")]; print("$ of each crowded hour with lots",np.round(sorted(hrs),1),"hours with lots",len(hrs),"of 15; lots a grid by hour",np.round(sorted(len(g)/4 for _,g in Q.groupby("hr")),1))
k=G.arr_since1>=250; o=G[~k]; say("without the lots 0.25 - 60 s behind a 1%+ row, cut 1.10",sim(o,1.10))
