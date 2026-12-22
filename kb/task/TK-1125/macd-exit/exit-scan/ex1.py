rep("stored book (rule P)",o.net.values,(o.te-o.t0).values/1e3)
H={}
for p in((6,52,21),(9,78,32),(12,104,42),(15,130,53),(20,170,70),(2,39,15)): H[p]=hist(pr,*p); rep(f"MACD P {p}",*out(P(H[p])))
print("-- shape of the hump, 6/52/21 and 12/104/42")
for p in((6,52,21),(12,104,42)):
    f=sd*H[p]; pk=np.maximum.accumulate(np.where(BI>=A,np.maximum(f,0),0),1)
    for x in(.1,.25,.5): rep(f"{p} fell {x} of the peak",*out(armed(f>0,(f<(1-x)*pk))))
    w=f<prev(f); rep(f"{p} two weaker in a row",*out(armed(f>0,w&prev(w)))); w3=w&prev(w)&prev(prev(w)); rep(f"{p} three weaker",*out(armed(f>0,w3)))
    rep(f"{p} back to zero (T)",*out(armed(f>0,f<=0)))
print("-- volatility trail from the best price")
r1=np.abs(np.diff(np.log(pr),axis=1,prepend=np.log(pr[:,:1])))*1e4; v=np.sqrt(ema(r1**2,20)); best=np.where(sd>0,np.maximum.accumulate(np.where(BI>=A,fav,-1e30),1),np.minimum.accumulate(np.where(BI>=A,fav,1e30),1)); back=1e4*sd*(best/pr-1)
for k in(2,4,6,8): rep(f"trail {k} sigma",*out((BI>=A)&(back>k*v)))
dep=1e4*sd*(o.ce.values[:,None]/pa-1); prog=1e4*sd*(best/pa-1)
for k in(.2,.35,.5): rep(f"giveback {k} of the run, after 0.3 depth",*out((prog>.3*dep)&(back>k*(prog+1e-9))&(BI>=A)))
print("-- order flow / intensity")
fl=sd*(bu-se); tot=bu+se
for a,b in((4,16),(8,32),(16,64)):
    z=ema(fl,a)/(ema(tot,b)+1); rep(f"flow EMA{a}/{b} turns against",*out(armed(z>0,z<0)))
    f=sd*hist(np.cumsum(bu-se,1),a,b,b//2); rep(f"MACD of CVD {a}/{b} P",*out(armed(f>0,f<prev(f)))); rep(f"MACD of CVD {a}/{b} zero",*out(armed(f>0,f<=0)))
for hl in(8,16,32):
    it=ema(tot,hl); pk=np.maximum.accumulate(np.where(BI>=A,it,0),1); base=ema(tot,240)[:,A-40][:,None]
    for x in(.5,.3,.15): rep(f"burst energy EMA{hl} < {x} of peak",*out((BI>=A+2)&(it<x*pk)))
