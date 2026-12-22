# the owner: «это у нас проблима или действительно это так работает». PORTAL 9 Dec 06:35:29 UTC, 9 of our limits: the best bid / ask as OUR collector received them from Binance, beside the trades of the tick store
import sys,subprocess; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np
D="/data/collect/binance/data/2026-12-09/"; t0=1796798129067; sym="PORTALUSDT"; bk=[]; tr=[]
def rd(f,out,kind):
    p=subprocess.Popen(f"zstd -dc {D}{f} | awk -F'\\t' -v S={sym} '{{n+=$2; if($5==S && $1==\"{kind}\"){{T=int(n/1000000)-$3-$4; if(T>{t0-5000}&&T<{t0+20000}) print T\"\\t\"$0}} if(n/1000000>{t0+60000}) exit}}'",shell=True,stdout=subprocess.PIPE,text=True)
    for l in p.stdout: out.append(l.rstrip().split("\t"))
rd("book06-1796775094.tsv.zst",bk,"b"); rd("trade08-1796775094.tsv.zst",tr,"t"); print("book updates",len(bk),"collector trades",len(tr))
T=np.array([int(x[0]) for x in bk]); b=np.array([float(x[7]) for x in bk]); bs=np.array([float(x[8]) for x in bk]); a=np.array([float(x[9]) for x in bk]); az=np.array([float(x[10]) for x in bk]); sp=100*(a/b-1)
print("spread %: before",np.median(sp[T<t0-1000]).round(3)); 
for w0,w1 in ((-50,0),(0,20),(20,100),(100,500),(500,1000),(1000,5000),(5000,20000)):
    m=(T>=t0+w0)&(T<t0+w1); print(f"  {w0}..{w1} ms: updates {m.sum()}",*( ("median",sp[m].median() if hasattr(sp[m],'median') else np.median(sp[m]).round(2),"max",sp[m].max().round(2)) if m.any() else ()))
t,p,q,bm=S.rd(sym,t0//86400000); i,j=np.searchsorted(t,[t0-60,t0+400]); print("store trades",j-i); ev=[(int(t[k]),1,k) for k in range(i,j)]+[(int(T[k]),0,k) for k in range(len(T)) if t0-60<=T[k]<t0+400]; ev.sort(key=lambda x:(x[0],))
last=None
for (tt,kind,k) in ev[:260]:
    if kind==0: print(f"\n{tt-t0:5d} BOOK bid {b[k]:g} ({b[k]*bs[k]:.0f}$) ask {a[k]:g} ({a[k]*az[k]:.0f}$) spread {sp[k]:.2f}%",end=" || ")
    else: print(f"{tt-t0}:{'s' if bm[k] else 'B'}{p[k]:g}",end=" ")
# do the prints sit on the book: each store trade against the last book state of an earlier or the same ms
print(); k=np.searchsorted(T,t[i:j],"right")-1; ok=k>=0; P=p[i:j][ok]; B=bm[i:j][ok]>0; k=k[ok]; print("sells within 0.2 % of the bid:",np.mean(np.abs(P[B]/b[k[B]]-1)<.002).round(2),"buys within 0.2 % of the ask:",np.mean(np.abs(P[~B]/a[k[~B]]-1)<.002).round(2))
