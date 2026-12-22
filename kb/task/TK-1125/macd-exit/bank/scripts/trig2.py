# TK-1125: the return trigger as management of the caught position: at t seconds after the LAST fill, state -> value of leaving now against rule P and against plus -> flow. All lots, taker model of exw.py, right stop
import numpy as np,pandas as pd,sys
from trig import *
pa=o.pa.values; s1=sd[:,0]; ti=sd*pr; base=(BI>A+40)&(sd*np.where(sd>0,lo,hi)<((sd*np.where(sd>0,lo,hi))[:,A-40:A+41].min(1)-1e-3*pa)[:,None])
def leave(x): x=x.copy(); x[:,:A]=False; x|=base; x[:,L-3]=True; return x.argmax(1)
val=lambda j:(1e4*s1*(px[r,j]/pa-1)-o.slip.values-4.9)*.05*n
def armed(f): return np.logical_or.accumulate((BI>=A)&(f>0),1)
xP=prev(armed(h))&(h<prev(h)); jP=leave(xP); vP=val(jP); h2=sd*hist(pr,12,104,42); xF=prev(armed(flow))&(flow<prev(flow)); xW=prev(armed(h2))&(h2<prev(h2))
def after(x): z=x&(BI>jP[:,None]); z|=base&(BI>jP[:,None]); z[:,L-3]=True; return z.argmax(1)
plus=vP>0; vF=np.where(plus,val(after(xF)),vP)
print("model P %.0f, plus->flow %.0f"%(vP.sum()/4,vF.sum()/4))
back2=(ti-ext)/np.maximum(ref[:,None]-ext,1e-12)
def line(nm,m,k):
    d=(val(np.minimum(k,L-1))-vP); a=d[m]; t=pd.Series(np.where(m,d,0)).groupby(B3).sum().values/4; b=np.quantile(t[rng.integers(0,len(t),(2000,len(t)))].sum(1),(.025,.975))
    print(f"  {nm:34s} pos {m.sum()/4:5.0f} 6+ {(m&(n>5)).sum()/4:3.0f} | P gives {vP[m].sum()/4:+6.0f} leave now {val(k)[m].sum()/4:+6.0f} | leaving {a.sum()/4:+6.0f} [{b[0]:+.0f}..{b[1]:+.0f}] | {' '.join('%+.0f'%(d[m&(mon==q)].sum()/4) for q in sorted(set(mon)))} | tr/te {d[m&tr].sum()/4:+.0f} {d[m&~tr].sum()/4:+.0f}")
for t in (.5,1,2,3):
    k=np.full(N,A+int(t*4)); al=jP>k; print(f"\n{t} s after the last fill, still open {al.sum()/4:.0f}")
    q=quiet[r,k]; b=back2[r,k]; f1=fl1[r,k]; g=(ti[r,k]-s1*pa)/pa*1e4
    for nm,c in (("all",al),("new extreme in the last 0.5 s",q<=.25),("< 10 % back",b<.1),("10 - 35 % back",(b>=.1)&(b<.35)),("35 %+ back",b>=.35),("their flow > 60 %",f1<.4),("< 10 % back & their flow > 60 %",(b<.1)&(f1<.4)),("6+ fills, < 10 % back",(n>5)&(b<.1)),("6+ fills, 10 %+ back",(n>5)&(b>=.1)),("4+ fills, their flow > 60 %",(n>3)&(f1<.4))): line(nm,al&c,k)
print("\nLATE ENTRY, the same triggers, wider exits (bps, $ of one 500 $ order a phase)")
def sim2(sig,H,mw=30):
    s=sig&(BI<F0+int(mw*4)); s[:,L-60:]=False; m=s.any(1); i=s.argmax(1); e=px[r,i]; af=BI>i[:,None]; arm=np.logical_or.accumulate(af&(H>0),1)
    x=(af&prev(arm)&(H<prev(H)))|(af&(np.where(sd>0,lo,-hi)<(ext[r,i]-1e-3*e)[:,None])); x[:,L-3]=True; j=x.argmax(1); return m,1e4*s1*(px[r,j]/e-1)-2*o.slip.values-7,(i-f0)*.25,(j-i)*.25,np.zeros(N),np.zeros(N)
for nm in ("no new extreme 1 s","35 % of the blow is back","synthetic: 4 of 5 signs","MACD: colour turns to our side"):
    for hn,H in (("12/104/42",h2),("flow",flow)): rep(nm[:28]+" -> "+hn,sim2(T[nm],H))
