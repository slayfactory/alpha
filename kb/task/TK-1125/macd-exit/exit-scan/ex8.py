# МПУ / МПП of the state handover, wick stop, bar-close state
r=np.arange(N); g=1e4*sd*(pr/pa-1); W=(BI>=A); cum=stop&W
def first(s):
    s=s.copy(); s[:,:A]=False; s[:,L-3]=True; return s.argmax(1)
p6=P(hist(pr,6,52,21)); i6=first(p6|cum); minus=g[r,i6]-4.9-o.slip.values<=0
rb=np.maximum.accumulate(np.where(W,1e4*sd*(fav/pa-1),-1e9),1); rw=np.minimum.accumulate(np.where(W,1e4*sd*(bad/pa-1),1e9),1); cv=np.cumsum(bu-se,1); f=sd*hist(pr,6,52,21); k=f<prev(f)
for nm,l in (("now",None),("plus->flow",P(hist(cv,16,64,21))),("plus->wide",P(hist(pr,12,104,42))),("plus->3 weaker",armed(f>0,k&prev(k)&prev(prev(k))))):
    i=i6 if l is None else np.where(minus,i6,np.maximum(i6,first((l&(BI>=i6[:,None]))|cum))); q=1e4*o.sd.values*(px[r,i]/o.pa.values-1); y=(q-o.slip.values-4.9)*.05*n
    a=np.minimum(rw[r,i],0); b=np.maximum(rb[r,i],0); print(nm,"net",round(y.sum()/4),[round(y[mon==c].sum()/4) for c in pd.unique(mon)],"win %.1f%%"%(100*(y>0).mean()),"МПП mean %.2f%% МПУ mean %.2f%% worst5 %.2f%% worst1 %.2f%% taken %.1f%%"%((b*n).sum()/n.sum()/100,(a*n).sum()/n.sum()/100,np.percentile(a,5)/100,np.percentile(a,1)/100,100*(q*n).sum()/(b*n).sum()),flush=True)
