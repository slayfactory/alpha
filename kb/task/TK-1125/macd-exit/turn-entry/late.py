# TK-1125: entries on the pullback keep drifting our way for 30 s; which exit takes it? Entry from tik.npy (order 50 / 100 ms after the trigger) or the 6/52/21 colour turn. MACDs slower than 12/104/42 start 30 s before the blow (short warm-up): a scan
import sys; which=int(sys.argv[1]); sys.argv=["imp.py","candle"]; src=open("/data/tk1125/top-loss/imp.py").read(); exec(src[:src.index("import sys; part=")])
X=np.load(R+"tik.npy"); e0=(o.t0.values//50+1)*50; c=2*slip+7; q5=(BI-A)%5==4
P5=lambda h:np.concatenate([h[:,:5],h[:,:-5]],1)
M={"6/52/21":hist(6,52,21,5),"12/104/42":hist(12,104,42,5),"24/208/84":hist(24,208,84,5),"48/416/168":hist(48,416,168,5)}
print("cost of a trade, bps: mean %.1f"%c.mean())
E=[("rebound 10 %, 50 ms",1,2),("rebound 10 %, 100 ms",1,3),("no new extreme 100 ms, 50 ms",6,2),("rebound 30 %, 100 ms",3,3),("6/52/21 colour turn",None,None)]
nm,a_,b_=E[which]
if a_ is None:
    h=M["6/52/21"]; m,i=first(q5&(h>0)&np.logical_or.accumulate((BI>=A)&(h<0),1)); e=px[r,i]; k=i+2
else:
    dt,e=X[:,a_,b_].T; m=np.isfinite(e)&good&(dt<20000); k=np.where(m,A+((o.t0.values+np.nan_to_num(dt)-e0)//50+1),A).astype(int); e=np.where(m,e,1.)
i=k-2; print(f"\n######## {nm}: {m.sum()/4:.0f} events")
def lv(sig,stop):
    af=BI>k[:,None]; x=af&sig
    if stop=="ext": x=x|(af&(wors<(ext[r,np.minimum(k,L-1)]-1e-3*e)[:,None]))
    x[:,L-3]=True; return x.argmax(1)
for st in ("ext",None):
    print("  stop 0.1 % beyond the extreme" if st else "  NO STOP (control only: this is sitting it out)")
    for n_,h in M.items():
        if n_=="6/52/21" and a_ is None: continue
        ar=armed(k,h); res(f"{n_} weaker",m,i,lv(q5&ar&(h<P5(h)),st),c,e); res(f"{n_} colour back",m,i,lv(q5&ar&(h<0),st),c,e)
    for T in (5,10,30,55): res(f"control: {T} s",m,i,lv(BI>=(k+T*20)[:,None],st),c,e)
