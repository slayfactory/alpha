# self-slowing MACD (activity clock), weighted breaks; each against its own hold shuffled inside day x volatility tercile
rng=np.random.default_rng(1125); r=np.arange(N)
ter=pd.Series(o.rng60.fillna(0).values).groupby(day).rank(pct=True).mul(3).clip(upper=2.999).astype(int).values; grp=day*10+ter
order=np.lexsort((r,grp)); 
def pnl(i): return (1e4*o.sd.values*(px[r,i]/o.pa.values-1)-o.slip.values-4.9)*.05*n
def ix(sig,stp):
    s=sig.copy(); s[:,:A]=False; s[:,L-3]=True
    if stp: s|=stop&(BI>=A)
    return s.argmax(1)
def show(nm,sig,stp=True):
    i=ix(sig,stp); y=pnl(i); h=(tb[r,i]-o.t0.values)/1e3; rep(nm,y,h)
    D=[]
    for _ in range(40):
        q=np.lexsort((rng.random(N),grp)); j=np.empty(N,int); j[order]=i[q]; D.append(pnl(j))
    d=y-np.mean(D,0); w=.05*n; dd=pd.DataFrame(dict(d=d,w=w,day=day)).groupby("day").sum(); b=rng.integers(0,len(dd),(1000,len(dd))); bs=dd.d.values[b].sum(1)/dd.w.values[b].sum(1)
    m=[d[mon==k].sum()/w[mon==k].sum() for k in pd.unique(mon)]; print("      over own hold, bps %+.1f [%.1f .. %.1f] | by month"%(d.sum()/w.sum(),*np.percentile(bs,[5,95])),*["%+.1f"%z for z in m],flush=True)
vol=bu+se
def emav(x,k,w):
    a=2/(k+1); y=np.empty_like(x); y[:,0]=x[:,0]
    for i in range(1,x.shape[1]): c=1-(1-a)**w[:,i]; y[:,i]=y[:,i-1]+c*(x[:,i]-y[:,i-1])
    return y
def hv(f,s,g,w): m=emav(pr,f,w)-emav(pr,s,w); return m-emav(m,g,w)
for p in ((6,52,21),(12,104,42),(20,170,70)):
    h=hist(pr,*p); show(f"P {p}",P(h)); show(f"P {p} no stop",P(h),False)
print("== activity clock: speed 1 at the level of the impulse, slower when volume or trades fade")
for nm,x in (("volume",vol),("trades",ct)):
    for e in (8,32):
        E=ema(x,e); top=np.maximum.accumulate(np.where(BI>=A-20,E,0),axis=1)
        for fl in (.1,.3):
            w=np.where(BI>=A-20,np.clip(E/np.maximum(top,1e-9),fl,1),fl)
            for p in ((6,52,21),): show(f"clock {nm} EMA{e} floor {fl} {p}",P(hv(*p,w)),True)
print("== break with weight on the first and the wide sets")
for p in ((6,52,21),(9,78,32),(12,104,42)):
    f=sd*hist(pr,*p); pk=np.maximum.accumulate(np.where(BI>=A,f,-1e9),axis=1)
    for s in (.15,.3,.45): show(f"{p} gave back {s} of peak",armed(f>0,f<(1-s)*pk))
    d=np.abs(f-prev(f)); nz=ema(d,40)
    for z in (1,2): show(f"{p} drop > {z} usual steps",armed(f>0,(prev(f)-f)>z*prev(nz)))
