# TK-1125 hypothesis bank, batch 3 on the tape. (A) leaving by a resting order at the exit signal instead of by market; (B) entries around the hole and after it, each left by the book's rule P (6/52/21) and by 12/104/42, stop 0.1 % beyond the blow's extreme 10 s after the fill, order 100 ms after the bar, taker 3.5 + 2 ticks
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
DAY=86400000; ST=250; SETS=((6,52,21),(12,104,42))
def ema(x,n):
    a=2/(n+1); y=np.empty(len(x)); v=x[0]
    for i,z in enumerate(x): v+=a*(z-v); y[i]=v
    return y
def hist(x,s): m=ema(x,s[0])-ema(x,s[1]); return m-ema(m,s[2])
def one(a):
    (c,d),lots,ev=a; d=int(d); mx=max(lots.t_out_ms.max() if len(lots) else 0,ev.t0.max()+300000 if len(ev) else 0); mn=min(lots.t0.min() if len(lots) else 9e15,ev.t0.min() if len(ev) else 9e15); parts=[x for x in (S.rd(c,k) for k in ([d-1] if mn-d*DAY<260000 else [])+[d]+([d+1] if mx+200000>(d+1)*DAY else [])) if x is not None]; A=[];B=[]
    if not parts: return A,B
    t,p,q,b=[np.concatenate([x[i] for x in parts]) for i in range(4)]; b=b>0; tk=np.diff(np.unique(p[:200000])); tk=tk[tk>1e-12].min(); isl,iby=np.flatnonzero(b),np.flatnonzero(~b); at=lambda m:p[max(np.searchsorted(t,m,"right")-1,0)]
    def side(m,buy): z=iby if buy else isl; k=np.searchsorted(z,np.searchsorted(t,m,"right"))-1; return p[z[max(k,0)]]
    for (ce,ph,job,pos),z in lots.groupby(["cell","phase","job","pos"]):
        sd=z.sd.iloc[0]; to=int(z.t_out_ms.max()); m=z.t_out_ms.values==to; r=dict(cell=ce,phase=ph,job=job,coin=c,pos=pos,sd=sd,t0=z.t0.iloc[0],n1=z.n1.iloc[0],how=z.how.iloc[-1],base=z.net_usd.sum()); rest=z.net_usd[~m].sum(); pin=z.p_in.values[m]; ts=to-100; ask=side(ts,sd>0); bid=side(ts,sd<0); i0=np.searchsorted(t,to); W=sd*p[i0:np.searchsorted(t,to+10100,"right")]; TT=t[i0:i0+len(W)]; r["half"]=sd*1e4*(ask/bid-1)
        val=lambda px,fee:rest+(500*(sd*(px/pin-1)-fee/1e4)).sum()
        for nm,L in (("ask",ask),("mid",(ask+bid)/2),("ask+",ask*(1+sd*5e-4))):
            h=np.flatnonzero(W>sd*L*(1+sd*1e-9)); th=TT[h[0]] if len(h) else 9e15
            for keep in (300,1000,3000,10000): r[f"{nm}|{keep}"]=val(L,2.8) if th<=to+keep else val(at(to+keep+100)-sd*2*tk,4.9)
            g=np.flatnonzero(W<sd*bid*(1-sd*1e-3)); tg=TT[g[0]] if len(g) else 9e15      # give up when the bid falls 0.1 %, at the latest after 10 s
            r[f"{nm}|give up"]=val(L,2.8) if th<=min(tg,to+10000) else val(at(min(tg,to+10000)+100)-sd*2*tk,4.9)
        A.append(r)
    for t0,sd,tl in zip(ev.t0,ev.sd,ev.tl):
        E=(int(t0)//ST)*ST+ST*np.arange(-800,1200); i=np.searchsorted(t,E,"left"); pr=p[np.maximum(i-1,0)]; ix0=np.searchsorted(t,t0); a0=max(np.searchsorted(t,t0-1000,"right")-1,0); p0=p[a0]; i1=np.searchsorted(t,E[-1]); T=t[a0:i1]; V=sd*p[a0:i1]; H=[sd*hist(pr,s) for s in SETS]; r=dict(coin=c,sd=sd,t0=t0,n1=0)
        def leave(tf,px,ext,h):      # rule P after a fill at tf / px
            j=np.searchsorted(E,tf,"right"); up=np.flatnonzero(h[j:]>0); te=E[-1]
            if len(up): w=np.flatnonzero(h[j+up[0]+1:]<h[j+up[0]:-1]); te=E[j+up[0]+1+w[0]] if len(w) else te
            k=np.searchsorted(T,tf+10000); st=np.flatnonzero(V[k:np.searchsorted(T,te)]<=ext-1e-3*p0); te=min(te,T[k+st[0]]) if len(st) else te
            return 500*(sd*((at(te+100)-sd*2*tk)/px-1)-4.9e-4),te
        def put(nm,ta,px,keep):      # a limit live from ta
            j=np.searchsorted(T,ta); je=np.searchsorted(T,ta+keep,"right"); h=np.flatnonzero(V[j:je]<sd*px*(1-sd*1e-9))
            if not len(h): return
            if j and V[j-1]<sd*px: return       # already beyond: a post-only order is refused
            tf=T[j+h[0]]; ext=V[:j+h[0]+1].min(); 
            for s,h_ in zip(SETS,H): v,te=leave(tf,px,ext,h_); r[f"{nm}|{s[0]}"]=v; r[f"{nm}|{s[0]}|hold"]=(te-tf)/1e3
        k1=np.searchsorted(T,tl+1000,"right"); e1=V[:k1].min(); blow=sd*p0-e1
        for dl in (0,.1,.25): 
            for ke in (10000,60000): put(f"retouch {dl:.0%} above the extreme, {ke//1000} s",tl+1100,sd*(e1+dl*blow),ke)
        for x in (.25,.5,1.): put(f"second wave, {x:.0%} of the blow deeper, 60 s",tl+1100,sd*(e1-x*blow),60000)
        for la in (5,20,50,100):
            j=np.searchsorted(T,t0+la,"right"); bidp=side(t0+la-1,sd<0); put(f"bid in the hole, {la} ms, 1 s",t0+la,bidp+sd*tk,1000)
        for x in (.2,.5): put(f"half-way back, {x:.0%} of the blow above the extreme, 10 s",tl+1100,sd*(e1+x*blow+0*blow),10000)
        for w in (1000,3000,10000):      # after the blow has settled: by market if the price holds the upper half of the way
            m=at(tl+w); share=(sd*m-e1)/blow if blow>0 else 0
            for lo_,hi_ in ((-9,.25),(.25,.5),(.5,9)):
                if lo_<=share<hi_:
                    px=at(tl+w+100)+sd*2*tk
                    for s,h_ in zip(SETS,H): v,te=leave(tl+w+100,px,e1,h_); r[f"market {w//1000} s after, back {lo_ if lo_>0 else 0}..{hi_ if hi_<9 else 1}|{s[0]}"]=v-500*2.1e-4
        for s,h_ in zip(SETS,H): v,te=leave(t0,p[ix0],V[:ix0-a0+1].min(),h_); r[f"check: the first print|{s[0]}"]=v
        B.append(r)
    return A,B
if __name__=="__main__":
    L=[]
    for p_ in (0,250,500,750):
        x=pd.read_csv(f"/data/tk1125/two-set/p{p_}/fills.tsv",sep="\t"); x=x[x.cell.isin([4034,4005])&~x.coin.str.startswith("LYN")]; x["phase"]=p_; L.append(x)
    x=pd.concat(L,ignore_index=True); k=["cell","phase","job","coin","pos"]; g=x.groupby(k); x["t0"]=g.t_in_ms.transform("min"); x["n1"]=((x.t_in_ms-x.t0)<=1000).groupby([x[c] for c in k]).transform("sum"); x["d"]=x.t0//DAY
    y=x[(x.cell==4034)].assign(tl=lambda z:z.t_in_ms.where(z.t_in_ms-z.t0<=1000)).groupby(["phase","job","coin","pos"]).agg(sd=("sd","first"),t0=("t0","first"),tl=("tl","max"),n1=("n1","first")).reset_index(); y["d"]=y.t0//DAY; ev=y.drop_duplicates(["coin","sd","t0"]); K_=set(x[["coin","d"]].itertuples(index=False,name=None)); xl=dict(list(x.groupby(["coin","d"]))); yl=dict(list(ev.groupby(["coin","d"]))); A=[];B=[]
    with Pool(6) as P:
        for a,b_ in P.imap_unordered(one,[(z,xl.get(z,x[:0]),yl.get(z,ev[:0])) for z in K_],chunksize=2): A+=a; B+=b_
    pd.DataFrame(A).to_pickle("sim2a.pkl"); B=pd.DataFrame(B).drop(columns="n1"); y.merge(B,on=["coin","sd","t0"],how="left").to_pickle("sim2b.pkl"); print("done",len(A),len(B))
