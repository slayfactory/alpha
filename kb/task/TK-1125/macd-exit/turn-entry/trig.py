# TK-1125: enter on a RETURN TRIGGER after the blow instead of catching it with resting orders. 0.25-s grid of every position of cell 4034, four phases; causal: decided at a bar's close, taker 100 ms later
import numpy as np,pandas as pd,warnings; warnings.filterwarnings("ignore")
R="/data/tk1125/top-loss/"; o=pd.read_pickle(R+"gmeta.pkl").reset_index(drop=True); G=np.load(R+"grid.npy",mmap_mode="r"); A=800; N,_,L=G.shape
sd=o.sd.values[:,None].astype(np.float32); pr,px,hi,lo,bu,se,ct=[np.array(G[:,k]) for k in range(7)]
BI=np.arange(L)[None,:]; r=np.arange(N); f0=A+(o.t0.values-o.e0.values)//250+1; ok=(f0>=140)&(f0<=A); print("events",N/4,"dropped (first fill out of the grid)",(~ok).sum()/4)
def ema(x,n):
    a=2/(n+1); y=np.empty_like(x); y[:,0]=x[:,0]
    for i in range(1,L): y[:,i]=a*x[:,i]+(1-a)*y[:,i-1]
    return y
def hist(x,f,s,g): m=ema(x,f)-ema(x,s); return m-ema(m,g)
def roll(x,n): c=np.cumsum(x,1,dtype=np.float64); d=c.copy(); d[:,n:]-=c[:,:-n]; return d
prev=lambda x:np.concatenate([x[:,:1],x[:,:-1]],1)
F0=f0[:,None]; mask=(BI>=F0)
h=sd*hist(pr,6,52,21); ours=np.where(sd>0,bu,se); their=np.where(sd>0,se,bu)
adv=np.where(sd>0,lo,-hi); adv=np.where(mask,adv,np.inf); ext=np.minimum.accumulate(adv,1)          # signed worst price since the first fill
new=mask&(adv<prev(ext)-1e-12); last=np.maximum.accumulate(np.where(new|(BI==F0),BI,-1),1); quiet=(BI-last)*.25
ref=sd[:,0]*pr[r,np.maximum(f0-21,0)]; back=(sd*pr-ext)/np.maximum(ref[:,None]-ext,1e-12)             # share of the blow given back; ref = price 5 s before the first fill
fl1=roll(ours,4)/np.maximum(roll(ours+their,4),1); rate=roll(ct,4); pk=np.maximum.accumulate(np.where(mask,rate,0),1)
flow=sd*hist(np.cumsum(bu-se,1,dtype=np.float64),16,64,21)
T={}
T["at once (0.25 s after the first fill)"]=mask
T["MACD: the hump against us weakens"]=mask&(h<0)&(h>prev(h))
T["MACD: colour turns to our side"]=mask&(h>0)&(prev(h)<=0)
T["flow MACD: weakens"]=mask&(flow<0)&(flow>prev(flow))
for s in (1,2,3): T[f"no new extreme {s} s"]=mask&(quiet>=s)
for b in (.2,.35,.5): T[f"{int(b*100)} % of the blow is back"]=mask&(back>=b)
T["our side 65 % of the last second"]=mask&(fl1>=.65)&(quiet>=.5)
sc=(quiet>=1).astype(int)+(fl1>=.55)+(rate<=.5*pk)+(back>=.2)+((h>prev(h))*1)
for k in (3,4,5): T[f"synthetic: {k} of 5 signs"]=mask&(sc>=k)&(quiet>=.5)
p_exit=h; pn=prev(h); day=((o.t0.values+4*3600000)//86400000); B3=day//3; mon=o.job.values; n=o.n.values; rng=np.random.default_rng(1)
tr=(o.t0<pd.Timestamp("2026-11-15 20:00").value//10**6).values
def sim(sig,mw=30):
    s=sig&(BI<F0+int(mw*4)); s[:,L-60:]=False; has=s.any(1)&ok; i=s.argmax(1); e=px[r,i]; ex=ext[r,i]          # stop: 0.1 % beyond the extreme so far
    af=BI>i[:,None]; arm=np.logical_or.accumulate(af&(h>0),1); x=(af&prev(arm)&(h<pn))|(af&(np.where(sd>0,lo,-hi)<(ex-1e-3*e)[:,None])); x[:,L-3]=True
    j=x.argmax(1); q=px[r,j]; net=1e4*sd[:,0]*(q/e-1)-2*o.slip.values-7.0
    w=af&(BI<=j[:,None]); fav=np.where(sd>0,hi,-lo); mf=1e4*(np.where(w,fav,-np.inf).max(1)/(sd[:,0]*e)-1)*np.sign(sd[:,0]); 
    up=np.where(w,sd*np.where(sd>0,hi,lo),-np.inf).max(1); dn=np.where(w,sd*np.where(sd>0,lo,hi),np.inf).min(1); mf=1e4*(up-sd[:,0]*e)/e; ma=1e4*(dn-sd[:,0]*e)/e
    return has,net,(i-f0)*.25,(j-i)*.25,mf,ma
def band(v,m):
    t=pd.Series(np.where(m,v*.05,0)).groupby(B3).sum().values/4; return np.quantile(t[rng.integers(0,len(t),(2000,len(t)))].sum(1),(.025,.975))
def rep(nm,z):
    m,v,wa,ho,mf,ma=z; u=v*.05; q=lambda c:round(u[m&c].sum()/4); a,b=band(v,m)
    print(f"{nm:40s} {m.sum()/4:5.0f} | {v[m].mean():+6.1f} bps | {q(m):+6d} $ [{a:+.0f}..{b:+.0f}] | {' '.join('%+d'%q(mon==k) for k in sorted(set(mon)))} | tr/te {q(tr):+d} {q(~tr):+d} | L {q(o.sd.values==1):+d} S {q(o.sd.values==-1):+d} | 6+ {q(n>5):+d} ({(m&(n>5)).sum()/4:.0f}) | wr {100*(v[m]>0).mean():.0f} wait {np.median(wa[m]):.1f} hold {np.median(ho[m]):.1f} MPP {mf[m].mean():.0f} MPU {ma[m].mean():.0f}")
if __name__=="__main__":
    print("one order of 500 $ per event; book for scale: +2 278 $, 4 911 lots, +9.3 bps")
    for k,s in T.items(): rep(k,sim(s))
    # recognition: is the position still falling? what the trigger state says about the grid's own lots
    print("\nstate 1 / 2 s after the first fill -> net of the book's position, share 6+")
    for t in (4,8):
        k=np.minimum(f0+t,L-1); al=(o.te.values>o.t0.values+t*250)
        for nm,c in (("new extreme in the last 0.5 s",quiet[r,k]<.5),("no new extreme >= 1 s",quiet[r,k]>=1),("less than 10 % back",back[r,k]<.1),("10 - 35 % back",(back[r,k]>=.1)&(back[r,k]<.35)),("35 %+ back",back[r,k]>=.35),("their flow > 60 %",fl1[r,k]<.4),("our flow > 60 %",fl1[r,k]>.6)):
            m=al&ok&c; print(f"  {t/4:.0f} s {nm:32s} pos {m.sum()/4:5.0f} net {o.net.values[m].sum()/4:+6.0f} avg {o.net.values[m].mean():+5.2f} 6+ {100*(n[m]>5).mean():.0f} %")
