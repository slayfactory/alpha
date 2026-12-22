# TK-1125: the pullback entry under other stops: the book's own (0.1 % beyond the extreme, live 10 s after the first fill) and deeper ones; the loss tail beside each
import sys; which=int(sys.argv[1]); src=open("/data/tk1125/top-loss/late.py").read(); sys.argv=["x",str(which)]; exec(src[:src.index("def lv(")])
Z=(BI-A)*.05; bx=np.minimum.accumulate(np.where(BI>=A,wors,np.inf),1); f0=ext[r,np.minimum(k,L-1)]; o5=s1*pr[:,A-20]; size=np.maximum(o5-f0,0)
P1=np.concatenate([np.full((N,1),np.inf),bx[:,:-1]],1); x10=bx[:,A+200][:,None]
ST={"book: 0.1 %, live after 10 s":(BI>A+200)&(wors<x10-1e-3*e[:,None])}
for q in (.2,.3,.5,.8,1.2): ST[f"{q} % beyond the extreme at once"]=wors<(f0-q/100*e)[:,None]
for q in (.25,.5,1.): ST[f"{q} of the blow beyond the extreme"]=wors<(f0-q*size)[:,None]
ST["none (control)"]=np.zeros((N,L),bool)
for n_ in ("6/52/21","12/104/42","24/208/84"):
    h=M[n_]; sg=q5&armed(k,h)&(h<P5(h)); print("  exit",n_,"weaker")
    for s_,S_ in ST.items():
        x=(BI>k[:,None])&(sg|S_); x[:,L-3]=True; j=x.argmax(1); res(s_,m,i,j,c,e); v=(1e4*s1*(px[r,j]/e-1)-c)[m]; print(f"        worst 1 %: {np.sort(v)[:len(v)//100].mean():+.0f} bps, worst {v.min():+.0f}; stopped {S_[r,j][m].mean()*100:.0f} %")
