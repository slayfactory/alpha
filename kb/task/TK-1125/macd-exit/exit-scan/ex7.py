# no sitting: early exits of positions in MINUS by the tape, and what leads positions in PLUS. All signals use closed bars only
r=np.arange(N); g=1e4*sd*(pr/pa-1); f6=sd*hist(pr,6,52,21); p6=P(hist(pr,6,52,21)); w12=P(hist(pr,12,104,42))
cv=np.cumsum(bu-se,1); fl=P(hist(cv,16,64,21)); vol=bu+se; imb=lambda k: sd*ema(bu-se,k)/np.maximum(ema(vol,k),1e-9)
i4,i16=imb(4),imb(16); c4,c16,c64=ema(ct,4),ema(ct,16),ema(ct,64); worst=np.minimum.accumulate(np.where(BI>=A,g,1e9),1); newlow=(g<=worst)&(BI>A)
pk=np.maximum.accumulate(np.where(BI>=A,f6,-1e9),1); weak=armed(f6>0,f6<.7*pk); dead=(c16<1.0*c64)&(BI>=A+8); rate=(c4<.7*c16)&(BI>=A+4)
def first(s):
    s=s.copy(); s[:,:A]=False; s[:,L-3]=True; return s.argmax(1)
cum=stop&(BI>=A); i6=first(p6|cum); minus=g[r,i6]-4.9<=0     # known at the bar close
def run(nm,early=None,lead=None):
    i=i6.copy()
    if lead is not None: i=np.where(minus,i6,np.maximum(i6,first((lead&(BI>=i6[:,None]))|cum)))
    if early is not None: i=np.minimum(i,first(early&(g<0)&(BI>A)))
    y=(1e4*o.sd.values*(px[r,i]/o.pa.values-1)-o.slip.values-4.9)*.05*n; h=(tb[r,i]-o.t0.values)/1e3; rep(nm,y,h); rep("    calm+impulse",y,h,CALM); return y
run("book rule"); run("plus -> wide 12/104/42",None,w12); run("plus -> flow MACD",None,fl); run("plus -> hump 30% off, wide",None,(lambda F:F<.7*np.maximum.accumulate(np.where(BI>=A,F,-1e9),1))(sd*hist(pr,12,104,42)))
run("plus -> trades faded",None,dead); run("plus -> flow turned (16)",None,i16<0); run("plus -> wide or trades faded+flow against",None,w12|(dead&(i16<0)))
print("== minus leaves early")
for z in (.3,.5,.7): run(f"minus: flow 1 s against > {z}, new low",(i4<-z)&newlow)
for z in (.2,.4): run(f"minus: flow 4 s against > {z}, new low",(i16<-z)&newlow)
run("minus: new low, trades speed up",newlow&(c4>1.5*c16)); run("minus: new low after 2 s",newlow&(BI>A+8)); run("minus: new low after 4 s",newlow&(BI>A+16))
run("minus: trades faded, no bounce",rate&(BI>A+8)); run("minus: 2 s, bounce < 0, flow against",(BI>=A+8)&(i16<0))
