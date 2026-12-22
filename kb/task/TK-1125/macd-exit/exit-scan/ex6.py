# МПУ / МПП as levers, no sitting: how deep winners go against how deep losers go; a stop there; a resting take
r=np.arange(N); m5=np.maximum(o.m5.fillna(0).values,30.); f=sd*hist(pr,6,52,21); s0=P(hist(pr,6,52,21)); s0=s0.copy(); s0[:,:A]=False; s0[:,L-3]=True; s0|=stop&(BI>=A); i0=s0.argmax(1)
g0=1e4*sd[:,0]*(px[r,i0]/pa[:,0]-1); y0=(g0-o.slip.values-4.9)*.05*n
B=1e4*sd*(bad/pa-1); F=1e4*sd*(fav/pa-1); W=(BI>A)&(BI<=i0[:,None])   # the bar of the last fill itself is left out: order inside it is unknown
mae=np.where(W,B,0).min(1); mfe=np.where(W,F,0).max(1)
a=(1e4*sd*(pr/pa-1))[:,A]   # where the price stands against the average right after the last fill
for t,m in (("all",np.ones(N,bool)),("calm+impulse",CALM)):
    for k,c in (("win",y0>0),("lose",y0<=0)):
        q=m&c; print(t,k,q.sum()//4,"start against average",np.percentile(a[q],[25,50,75]).round(),"МПУ",np.percentile(mae[q],[5,25,50,75]).round(),"МПП",np.percentile(mfe[q],[25,50,75,95]).round(),"extra depth below the start / m5",np.percentile(((np.minimum(a,mae)-a)/m5)[q],[5,25,50,75]).round(2))
def sim(st=None,tp=None,part=1.):
    ks=np.full(N,L+9) if st is None else np.where((h:=W&(B<=(a-st*m5)[:,None])).any(1),h.argmax(1),L+9)
    kt=np.full(N,L+9) if tp is None else np.where((h:=W&(F>=(tp*m5+2)[:,None])).any(1),h.argmax(1),L+9)
    i=np.minimum(ks,i0); g=1e4*sd[:,0]*(px[r,i]/pa[:,0]-1)-o.slip.values-4.9; T=(kt<ks)&(kt<=i0)   # same bar: the stop first
    z=np.where(T,part*(tp or 0)*m5-part*2.8+(1-part)*g,g); return z*.05*n,(tb[r,np.where(T&(part==1),kt,i)]-o.t0.values)/1e3
for t,m in (("all",np.ones(N,bool)),("calm",CALM)):
    print("==",t)
    rep("P 6/52/21",*sim(),m)
    for s in (.1,.2,.35,.5,.8): rep(f"stop {s} of the 5-s move below the last fill",*sim(st=s),m)
    for p in (.1,.2,.3,.5,.75): rep(f"take all at {p} of the 5-s move",*sim(tp=p),m)
    for p in (.2,.3,.5): rep(f"take half at {p}",*sim(tp=p,part=.5),m)
    for s,p in ((.35,.3),(.35,.5),(.5,.5)): rep(f"stop {s} take {p}",*sim(st=s,tp=p),m)
