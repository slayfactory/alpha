# TK-1125 batch 16: a mark after the fill made into a real exit: at t0+a the middle of the real book stands Y or more beyond the middle 1 s before the blow -> everything filled by then leaves at t0+b through the real depth (taker 3.5 bps), later limits are cancelled; else the position runs as stored. Ladder books: t0 = first fill; entry without a ladder: t0 = the blow
import pandas as pd,numpy as np
B=pd.read_pickle("obq-out.pkl").drop_duplicates(["coin","T"]).set_index(["coin","T"]); BN=np.array([.05,.1,.2,.3,.5,.75,1,1.5,2,3,4,5,7,10])/100; bc=[f"b{v*100:g}" for v in BN]; ac=[f"a{v*100:g}" for v in BN]; rng=np.random.default_rng(1)
def book(c,T): return B.reindex(pd.MultiIndex.from_arrays([c,T]))
def px(z,sd,coins):   # the mean price of selling (sd>0) / buying `coins`
    top=np.where(sd>0,z.bid,z.ask); D=np.where((sd>0)[:,None],z[bc].values,z[ac].values); h=np.concatenate([np.zeros((len(z),1)),D],1); lv=np.concatenate([[0],BN]); usd=coins*top; g=np.clip(usd[:,None]-h[:,:-1],0,np.diff(h,axis=1)); w=np.diff(h,axis=1); c=(g*(lv[:-1]+(lv[1:]-lv[:-1])*np.where(w>0,g/np.maximum(w,1e-9),0)/2)).sum(1)+np.clip(usd-h[:,-1],0,None)*.12; return top*(1-sd*c/np.maximum(usd,1e-9))
