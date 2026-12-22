# sitting through a loss: МПУ / МПП of every exit and where its gain over 6/52/21 P comes from (positions in minus / in plus at that exit)
r=np.arange(N)
rb=np.maximum.accumulate(np.where(BI>=A,1e4*sd*(fav/pa-1),-1e9),1); rw=np.minimum.accumulate(np.where(BI>=A,1e4*sd*(bad/pa-1),1e9),1)
def run(sig,stp=True):
    s=sig.copy(); s[:,:A]=False; s[:,L-3]=True
    if stp: s|=stop&(BI>=A)
    i=s.argmax(1); g=1e4*o.sd.values*(px[r,i]/o.pa.values-1); return i,g,(g-o.slip.values-4.9)*.05*n
C={"P 6/52/21":(P(hist(pr,6,52,21)),True),"P 9/78/32":(P(hist(pr,9,78,32)),True),"P 12/104/42":(P(hist(pr,12,104,42)),True),"P 12/104/42 no stop":(P(hist(pr,12,104,42)),False),"P 20/170/70":(P(hist(pr,20,170,70)),True),"P 20/170/70 no stop":(P(hist(pr,20,170,70)),False)}
cv=np.cumsum(np.where(BI>=0,bu-se,0),1); C["flow 16/64 P"]=(P(hist(cv,16,64,21)),True)
h6=hist(pr,6,52,21); f=sd*h6; k=f<prev(f); C["6/52/21 three weaker"]=(armed(f>0,k&prev(k)&prev(prev(k))),True)
B=None
for msk,t in ((np.ones(N,bool),"ALL"),(CALM,"CALM+IMPULSE")):
    print("==",t,"$ per phase; МПУ / МПП in bps from the average price, weighted by lots")
    for nm,(sg,st) in C.items():
        i,g,y=run(sg,st)
        if nm=="P 6/52/21": i0,g0,y0=i,g,y
        w=n*msk; mae=np.minimum(rw[r,i],0); mfe=np.maximum(rb[r,i],0); D=(y-y0)*msk; neg=y0<0; late=i>i0
        q=lambda x:(x*w).sum()/w.sum()
        m=[(y*msk)[mon==c].sum()/4 for c in pd.unique(mon)]
        print(f"{nm:22s} net {(y*msk).sum()/4:6.0f} ({m[0]:.0f}/{m[1]:.0f}/{m[2]:.0f}) win {100*(y>0)[msk].mean():.0f}% МПУ {q(mae):6.1f} МПП {q(mfe):6.1f} taken {100*q(g)/q(mfe):3.0f}% МПП/МПУ {q(mfe)/-q(mae):.2f} | МПУ worst 5% {np.percentile(mae[msk],5):.0f} | gain {D.sum()/4:6.0f}: from minus {D[neg].sum()/4:6.0f} from plus {D[~neg].sum()/4:6.0f} | minus held longer {100*(late&neg&msk).sum()/(neg&msk).sum():.0f}%, of them deeper {100*((rw[r,i]<rw[r,i0]-1)&late&neg&msk).sum()/max((late&neg&msk).sum(),1):.0f}%",flush=True)
# the same wide exits, but a position in minus at the 6/52/21 break leaves there: no sitting through a loss
print("== no sitting: in minus at the 6/52/21 break -> out there; in plus -> the wide exit, back at zero -> out")
i0,g0,y0=run(*C["P 6/52/21"])
net=1e4*sd*(pr/pa-1)-o.slip.values[:,None]-4.9; be=(net<=0)&(BI>i0[:,None])
for nm in ("P 9/78/32","P 12/104/42","P 20/170/70","flow 16/64 P"):
    i1,_,_=run(*C[nm])
    for z in (False,True):
        b=np.where(be.any(1),be.argmax(1),L-3) if z else np.full(N,L-3); i=np.where(y0<0,np.minimum(i0,i1),np.minimum(np.maximum(i1,0),b)); g=1e4*o.sd.values*(px[r,i]/o.pa.values-1); y=(g-o.slip.values-4.9)*.05*n
        for msk,t in ((np.ones(N,bool),"all"),(CALM,"calm")):
            rep(f"{nm} {'+zero stop' if z else ''} {t}",y*1.0,(tb[r,i]-o.t0.values)/1e3,msk)
