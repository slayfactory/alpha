# Glue: stored lots of the mark-fade study, OPEN HALF ONLY, beside stored live lots; looks for file names of the book store, reads no book; no rule rests on it.
from base import *
import os
G=pd.read_pickle(P+"lots4.pkl"); D=pd.read_csv("/data/tk1125/mark-fade/out/lots.tsv",sep="\t"); D=D[(D.half==0)&(D.rule==1)].copy(); D["day"]=D.stamp_ms//86400000
def one(z,hold=10000):
    e=0;o=[]
    for a,l in zip(z.stamp_ms,z.lot_pct):
        if a<e: continue
        e=a+hold; o.append(0. if l!=l else (l-.07)*5)
    c=np.r_[0,np.cumsum(o)]; return len(o),round(c[-1]),round((np.maximum.accumulate(c)-c).max())
S=D.sort_values("stamp_ms"); f=S[S.fine_step==1]
print("no 500 $:",D.lot_pct.isna().sum()); print("open half, 500 $, one at a time (lots, $, fall): fine",one(f),"rest",one(S[S.fine_step==0]),"all",one(S))
print("fine: coins",f.coin.nunique(),"best coin's share",round((f.groupby("coin").lot_pct.sum()/f.lot_pct.sum()).max(),2),"worst lot %",round(f.lot_pct.min(),1),"SD",round(f.lot_pct.std(),2),"days",S.day.nunique())
A=G[G.phase==0]; ti,to=A.t_in_ms.values,A.t_out_ms.values; print("fine wave lots with a live lot open in their 10 s: %d of %d"%(sum(((ti<=a+10000)&(to>=a)).any() for a in f.stamp_ms.values),len(f)))
def has(c,t): return os.path.exists("/data/tk1125/book-store/%s/%s.bk"%(c,pd.Timestamp(t,unit="ms").strftime("%Y-%m-%d-%H")))
D["bk"]=[has(c,t) for c,t in zip(D.coin,D.stamp_ms)]; print("open-half lots with a stored book of their hour: all %d of %d, fine %d of %d"%(D.bk.sum(),len(D),D.bk[D.fine_step==1].sum(),(D.fine_step==1).sum())); print(D.groupby(["fine_step","bk"]).lot_pct.agg(["mean","size"]).round(3).to_string())
D["blk"]=(D.day-B0)//3; D["cd"]=D.coin+"_"+D.day.astype(str); D["usd"]=0.; D["net"]=D.lot_pct-.07; F=D[D.fine_step==1]
print("fine, book",mb(F[F.bk],"net")); print("fine, no book",mb(F[~F.bk],"net"))
# paired noise of two exits whose lots differ by a random 1 % a lot: what a choice of six can see
s=F.groupby("blk").net.sum(); print("blocks",len(s),"SE of the mean by blocks",round(np.std([F.groupby('blk').net.mean().sample(len(s),replace=True,random_state=i).mean() for i in range(500)]),3))
