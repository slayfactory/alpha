import numpy as np,pandas as pd,warnings; warnings.filterwarnings("ignore")
R="/data/tk1125/top-loss/"; M=pd.read_pickle(R+"gmeta.pkl"); G=np.load(R+"grid.npy",mmap_mode="r"); A=800; N,_,L=G.shape
K=["phase","job","coin","pos","sd"]; o=M.merge(pd.read_pickle(R+"storm.pkl")[K+["m5","rng60"]],on=K,how="left").merge(pd.read_pickle(R+"exits.pkl")[K+["pre3600"]],on=K,how="left"); assert len(o)==N
sd=o.sd.values[:,None]; pr=np.array(G[:,0]); px=np.array(G[:,1]); hi=np.array(G[:,2]); lo=np.array(G[:,3]); bu=np.array(G[:,4]); se=np.array(G[:,5]); ct=np.array(G[:,6]); pa=o.pa.values[:,None]
fav=np.where(sd>0,hi,lo); bad=np.where(sd>0,lo,hi)
def ema(x,n,a=None):
    a=2/(n+1) if a is None else a; y=np.empty_like(x); y[:,0]=x[:,0]
    for i in range(1,x.shape[1]): y[:,i]=a*x[:,i]+(1-a)*y[:,i-1]
    return y
def hist(x,f,s,g): m=ema(x,f)-ema(x,s); return m-ema(m,g)
day=(o.t0.values+4*3600000)//86400000; TR=(o.t0<pd.Timestamp("2026-11-15 20:00").value//10**6).values; mon=o.job.values; ph=o.phase.values; n=o.n.values; BI=np.arange(L)[None,:]
tb=o.e0.values[:,None]+250*(BI-A); ext=(sd*bad)[:,A-40:A+41].min(1)[:,None]; stop=(BI>A+40)&(sd*bad<ext-1e-3*pa)   # the book's stop: 0.1 % beyond the extreme of the wick, 10 s after the last fill (critic, exit-scan item 1)
def out(sig,stp=True):   # sig: bool N x L, the bar at whose close the exit is decided; only bars after the entry count
    s=sig.copy(); s[:,:A]=False; s[:,L-3]=True
    if stp: s|=stop&(BI>=A)
    i=s.argmax(1); r=np.arange(N); return (1e4*o.sd.values*(px[r,i]/o.pa.values-1)-o.slip.values-4.9)*.05*n,(tb[r,i]-o.t0.values)/1e3
BASE=None
def rep(nm,y,h,m=None):
    m=np.ones(N,bool) if m is None else m; z=np.where(m,y,0); d=pd.Series(z).groupby(day).sum()/4; q=d.cumsum(); mo=pd.Series(z).groupby(mon).sum()/4; s=y[m]
    print(f"{nm:40s} net {z.sum()/4:6.0f} tr {z[TR].sum()/4:6.0f} te {z[~TR].sum()/4:5.0f} | loss {s[s<0].sum()/4:7.0f} w50 {np.sort(s)[:200].sum()/4:6.0f} dd {(q-q.cummax()).min():6.0f} sh {d.mean()/d.std()*19.1:4.1f} | {' '.join(f'{v:.0f}' for v in mo)} | hold {np.median(h[m]):5.1f} mean {h[m].mean():5.1f} | ph {' '.join(f'{z[ph==p].sum()/4*4:.0f}' for p in (0,250,500,750))}",flush=True)
def armed(sg,cond):   # cond counts from the first bar after the entry on which sg is true (that bar not included)
    a=np.logical_or.accumulate(np.where(BI>=A,sg,False),axis=1); a=np.concatenate([np.zeros((N,1),bool),a[:,:-1]],1); return a&cond
prev=lambda x:np.concatenate([x[:,:1],x[:,:-1]],1)
def P(h): f=sd*h; return armed(f>0,f<prev(f))
CALM=((o.pre3600<=300)&(o.m5>=187)).values
