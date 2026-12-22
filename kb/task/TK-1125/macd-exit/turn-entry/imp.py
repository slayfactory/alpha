# TK-1125: the owner's idea «макди привязать к импульсу и смену тренда как заход»: MACD 1/67/28 on 0.05-s bars, entry AFTER the blow at the turn of the hump. Causal: decided at a bar's close, order 100 ms later
import numpy as np,pandas as pd
R="/data/tk1125/top-loss/"; o=pd.read_pickle(R+"gmeta.pkl").reset_index(drop=True); G=np.load(R+"g50.npy"); A=600; N,_,L=G.shape; good=G[:,0,0]>0; print("events",N/4,"without tape",(~good).sum()/4)
pr,px,hi,lo=[G[:,k] for k in range(4)]; s1=o.sd.values.astype(float); sd=s1[:,None]; BI=np.arange(L)[None,:]; r=np.arange(N); n=o.n.values; mon=o.job.values; B3=(o.t0.values+4*3600000)//86400000//3; rng=np.random.default_rng(1)
slip=o.slip.values; tr=(o.t0<pd.Timestamp("2026-11-15 20:00").value//10**6).values
def hist(f,s,g,w=1,seed=None):   # seed: bar whose close starts the EMAs (the anchor); before it the series is 0
    a,b,c=2/(f*w+1),2/(s*w+1),2/(g*w+1); i0=0 if seed is None else seed; H=np.zeros((N,L)); e1=pr[:,i0].copy(); e2=e1.copy(); e3=np.zeros(N)
    for i in range(i0+1,L): e1+=a*(pr[:,i]-e1); e2+=b*(pr[:,i]-e2); m=e1-e2; e3+=c*(m-e3); H[:,i]=m-e3
    return sd*H                 # < 0: the hump of the blow against us
prev=lambda x:np.concatenate([x[:,:1],x[:,:-1]],1)
wors=np.where(sd>0,lo,-hi); ext=np.minimum.accumulate(np.where(BI>=A,wors,np.inf),1)
def band(v): t=pd.Series(v).groupby(B3).sum().values/4; return np.quantile(t[rng.integers(0,len(t),(2000,len(t)))].sum(1),(.025,.975))
def first(s,T=30): s=s&(BI>=A)&(BI<A+int(T*20)); return s.any(1)&good,s.argmax(1)
def entry(nm,m,i):
    e=px[r,i]; d={t:1e4*s1*(pr[r,np.minimum(i+2+int(t*20),L-1)]/e-1)[...] for t in (.5,1,2,5,10,30)}; dep=1e4*s1*(e/o.p1.values-1)
    print(f"\n{nm}: events {m.sum()/4:.0f}, wait median {np.median((i-A)[m])*.05:.2f} s, our price against the first limit {np.median(dep[m]):+.0f} bps | GROSS drift after the entry, bps: "+" ".join(f"{t}s {v[m].mean():+.1f}" for t,v in d.items())+f" | 6+ blows 5 s {d[5][m&(n>5)].mean():+.1f}")
def leave(i,sig,e):              # sig counts after the entry; stop 0.1 % beyond the blow's extreme so far
    af=BI>(i+2)[:,None]; x=(af&sig)|(af&(wors<(ext[r,i]-1e-3*e)[:,None])); x[:,L-3]=True; return x.argmax(1)
def armed(i,h): return np.logical_or.accumulate((BI>i[:,None])&(h>0),1)
def res(nm,m,i,j,cost,e=None):
    e=px[r,i] if e is None else e; v=1e4*s1*(px[r,j]/e-1)-cost; u=np.where(m,v*.05,0); b=band(u); q=lambda c:u[c].sum()/4
    w=(BI>(i+2)[:,None])&(BI<=j[:,None]); P=1e4*(np.where(w,np.where(sd>0,hi,-lo),-np.inf).max(1)-s1*e)/e; U=1e4*(np.where(w,wors,np.inf).min(1)-s1*e)/e
    print(f"   {nm:34s} {m.sum()/4:5.0f} | {v[m].mean():+6.1f} bps | {u.sum()/4:+6.0f} $ [{b[0]:+.0f}..{b[1]:+.0f}] | {' '.join('%+.0f'%q(mon==k) for k in sorted(set(mon)))} | tr/te {q(tr):+.0f} {q(~tr):+.0f} | L {q(s1>0):+.0f} S {q(s1<0):+.0f} | 6+ {q(n>5):+.0f} | wr {100*(v[m]>0).mean():.0f} hold {np.median((j-i)[m])*.05:.1f}s MPP {P[m&np.isfinite(P)].mean():.0f} MPU {U[m&np.isfinite(U)].mean():.0f}")
import sys; part=sys.argv[1]
H={"his 1/67/28":None,"anchored at the blow (1 s before)":None,"slower 6/67/28":None}
if part!="candle": k_=list(H)[int(part)]; H[k_]=(hist(1,67,28),) [0] if part=="0" else hist(1,67,28,seed=A-20) if part=="1" else hist(6,67,28)
slow=hist(6,52,21,5); wide=hist(12,104,42,5); q5=(BI-A)%5==4; p5=np.concatenate([slow[:,:5],slow[:,:-5]],1); w5=np.concatenate([wide[:,:5],wide[:,:-5]],1)
print("$ = one 500 $ order an event a phase; book for scale +9.3 bps, +2 278 $ on 4 911 lots")
if part=="candle":   # «смену динамики роста свечи»: the candle against us stops growing. ad = the signed worst price of a bar
    bar=lambda k:(lambda o_:sd*(pr-o_))(np.concatenate([pr[:,:k],pr[:,:-k]],1))          # move of the last k bars, < 0 = against us
    grow=lambda k:np.concatenate([np.full((N,k),0.),ext[:,k:]-ext[:,:-k]],1)              # how much the extreme moved in the last k bars (<= 0)
    ext=np.where(np.isfinite(ext),ext,(sd*pr)); S={}
    for k,nm in ((2,"0.1 s"),(5,"0.25 s"),(20,"1 s")):
        g=-grow(k); pk=np.maximum.accumulate(np.where(BI>=A,g,0),1); S[f"extreme grows 3 times slower than at its fastest, {nm}"]=(g<=pk/3)&(pk>0)
        v=-bar(k); pv=np.maximum.accumulate(np.where(BI>=A,v,0),1); S[f"candle of {nm} turns our way"]=(v<0)&(pv>0)
    o5=sd*pr[:,[A-20]]; size=np.maximum(o5-ext,1e-15); shadow=(sd*pr-ext)/size
    for q in (.2,.35,.5): S[f"shadow of the blow's candle {int(q*100)} %"]=(shadow>=q)&(BI>=A+1)
    sp5=-bar(5); ps=np.maximum.accumulate(np.where(BI>=A,sp5,0),1); S["shadow 20 % and speed fell 3 times"]=(shadow>=.2)&(sp5<=ps/3)
    for nm,s in S.items():
        m,i=first(s); e=px[r,i]; entry(nm,m,i); c=2*slip+7
        res("exit: 6/52/21 (0.25 s) weaker",m,i,leave(i,q5&armed(i,slow)&(slow<p5),e),c); res("exit: 12/104/42 (0.25 s) weaker",m,i,leave(i,q5&armed(i,wide)&(wide<w5),e),c)
    H={}
else: H={k:v for z,(k,v) in enumerate(H.items()) if z==int(part)}
for hn,h in H.items():
    pk=np.minimum.accumulate(np.where(BI>=A,h,0),1); W=(h<0)&(h>prev(h)); W2=W&prev(W)
    for en,s in (("first weaker bar",W),("two weaker bars",W2),("hump 30 % off its peak",(h<0)&(h>=.7*pk)&(pk<0)),("colour turns",(h>0)&(prev(h)<=0))):
        m,i=first(s); e=px[r,i]; entry(hn+" | "+en,m,i); c=2*slip+7
        res("exit: same MACD, next hump weaker",m,i,leave(i,prev(armed(i,h))&(h<prev(h)),e),c)
        res("exit: same MACD, colour back",m,i,leave(i,prev(armed(i,h))&(h<=0),e),c)
        res("exit: 6/52/21 (0.25 s) weaker",m,i,leave(i,q5&armed(i,slow)&(slow<p5),e),c)
        res("exit: 12/104/42 (0.25 s) weaker",m,i,leave(i,q5&armed(i,wide)&(wide<w5),e),c)
        # the same signal with a limit order at the bar's close: filled only if a later print goes through it within 3 s
        if en=="first weaker bar":
            lim=pr[r,i]; f=(BI>(i+2)[:,None])&(BI<=(i+62)[:,None])&(wors<(s1*lim)[:,None]); mf=m&f.any(1); k=f.argmax(1); res("LIMIT entry, exit 6/52/21",mf,k,leave(k,q5&armed(k,slow)&(slow<p5),lim),slip+4.9,lim)
