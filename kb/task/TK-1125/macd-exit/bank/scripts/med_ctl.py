exec(open("/data/tk1125/top-loss/exw.py").read())
# is the gain of the median-of-3-bars price only a longer hold? Control: the book's own exit delayed by the SAME number of bars, drawn from the median rule's own delays (shuffled over positions), and by a constant
med3=pd.DataFrame(pr).T.rolling(3,min_periods=1).median().T.values; hl=(hi+lo)/2; rng=np.random.default_rng(1); B3=(o.t0.values+4*3600000)//86400000//3; s1=o.sd.values
def idx(sig): s=sig.copy(); s[:,:A]=False; s[:,L-3]=True; s|=stop&(BI>=A); return s.argmax(1)
def val(i): r=np.arange(N); i=np.minimum(i,L-3); return (1e4*s1*(px[r,i]/o.pa.values-1)-o.slip.values-4.9)*.05*n
def dstop(i0,dl):      # the delayed exit still obeys the stop
    s=stop&(BI>=A); f=np.where(s.any(1),s.argmax(1),10**9); return np.minimum(i0+dl,np.maximum(f,i0))
i0=idx(P(hist(pr,6,52,21))); y0=val(i0); print(f"book's rule {y0.sum()/4:+.0f}")
for nm,x in (("median of 3 bars",med3),("middle of the bar",hl)):
    i1=idx(P(hist(x,6,52,21))); y1=val(i1); d=i1-i0; print(f"\n{nm}: {y1.sum()/4:+.0f} (gain {(y1-y0).sum()/4:+.0f}); exit bars later: mean {d.mean():.2f}, earlier {np.mean(d<0):.0%} same {np.mean(d==0):.0%} later {np.mean(d>0):.0%} | gain where earlier {(y1-y0)[d<0].sum()/4:+.0f}, where later {(y1-y0)[d>0].sum()/4:+.0f}")
    c=[]
    for k in range(200): z=np.maximum(i0+rng.permutation(d),A+1); c.append(val(np.where(z>i0,dstop(i0,np.maximum(z-i0,0)),z)).sum()/4)
    c=np.array(c); print(f"   control, the same delays dealt at random: {c.mean():+.0f} [{np.quantile(c,.025):+.0f}..{np.quantile(c,.975):+.0f}] → above the control {y1.sum()/4-c.mean():+.0f}, share of controls above {np.mean(c>=y1.sum()/4):.1%}")
print("\nconstant delay of the book's exit, bars of 0.25 s: "+" ".join(f"{k}:{val(dstop(i0,k)).sum()/4:+.0f}" for k in (1,2,3,4,6,8,12,16,24,40)))
