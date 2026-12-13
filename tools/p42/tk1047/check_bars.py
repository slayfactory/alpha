# TK-1047: bar check of the daily window cache vs the TK-1000 cache (first 36 days equal) and per-day bars of day idx 35..37; run on srv under systemd-run.
import numpy as np, os
A="/data/tk1000/w/n2/cache"; B="/data/p42-daily/win/cache"; N=80*1440
fs=sorted(f for f in os.listdir(B) if f.endswith(".b42")); print("files",len(fs),len(os.listdir(A)))
cnt={d:[] for d in (35,36,37)}; diff=0; ident=0
for f in fs:
    b=np.fromfile(B+"/"+f,dtype="<i8",count=5*N,offset=8).reshape(5,N)
    a=np.fromfile(A+"/"+f,dtype="<i8",count=5*N,offset=8).reshape(5,N)
    if not np.array_equal(a[:,:36*1440],b[:,:36*1440]): diff+=1
    for d in cnt: cnt[d].append(int(np.count_nonzero(b[0,d*1440:(d+1)*1440])))
    assert not b[0,38*1440:].any()
print("contracts with first 36 days differing from the TK-1000 cache:",diff)
for d,v in cnt.items(): v=np.array(v); print("day idx",d,"contracts with bars",int((v>0).sum()),"min/max/sum bars",v.min(),v.max(),v.sum(),"full-1440 contracts",int((v==1440).sum()))
