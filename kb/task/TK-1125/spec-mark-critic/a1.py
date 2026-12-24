# Glue: review tables over stored lots; no tape, no book, no rule rests on it.
from base import *
bins=[0,50,250,500,750,1000]; lab=["0-50","50-250","250-500","500-750","750-1000"]
print("lots with a row at the fill",L.fill_dt0.notna().sum()/4,"of",len(L)/4,"; usable (not reset)",L.fill_m0.notna().sum()/4, "$ of those without", L.usd[L.fill_m0.isna()].sum()/4)
print("## ms of the second, share % (uniform 5/20/25/25/25)")
for k,c in (("blow","t_blow_ms"),("send","t_bounce_ms"),("arr","t_arr"),("fill","t_in_ms"),("out","t_out_ms")):
    p=pd.cut(L[c]%1000,bins,right=False,labels=lab); o=(p.value_counts(normalize=True).reindex(lab)*100).round(1).tolist(); big=L[(L[k+"_m0"]>=1)]; pb=pd.cut(big[c]%1000,bins,right=False,labels=lab); print(k,o,"| row 1%+ that way:",len(big)/4,(pb.value_counts(normalize=True).reindex(lab)*100).round(1).tolist())
B2=B.join(ev("t0"),on="id").join(ev("te"),on="id"); B2["dep"]=(B2.ext/B2.ref-1).abs()*100
for nm,q in (("2.5%+",B2),("5%+",B2[B2.dep>=5])):
    for k,c in (("t0","t0"),("te","t_e")):
        p=pd.cut(q[c]%1000,bins,right=False,labels=lab); big=q[q[k+"_m0"]>=1]; pb=pd.cut(big[c]%1000,bins,right=False,labels=lab); print("blows",nm,k,len(q),(p.value_counts(normalize=True).reindex(lab)*100).round(1).tolist(),"| row 1%+",len(big),(pb.value_counts(normalize=True).reindex(lab)*100).round(1).tolist())
L["ph"]=pd.cut(L.fill_dt0,[0,50,250,500,750,1501],right=False,labels=lab)
print("## R by the fill's place after the row, row 1%+ that way")
for z in lab: print(" ",z,mb(L[(L.fill_m0>=1)&(L.ph==z)]))
print("## the same, row 0.3 - 1"); 
for z in lab: print(" ",z,mb(L[(L.fill_m0>=.3)&(L.fill_m0<1)&(L.ph==z)]))
print("## the same, row under 0.3 or against");
for z in lab: print(" ",z,mb(L[(L.fill_m0<.3)&(L.ph==z)]))
print("## the same, any row");
for z in lab: print(" ",z,mb(L[(L.ph==z)]))
W=(L.fill_m0>=1)&(L.fill_dt0>=50)&(L.fill_dt0<250); Q=L.fill_m0.notna()&~W
print("wave lots",mb(L[W])); print("other known",mb(L[Q])); print("diff",diff(L[W],L[Q])); print("no row held",mb(L[L.fill_m0.isna()]))
print("## before / after the next row since the order's arrival")
L["nx"]=L.t_arr+L.arr_dt1; bf=L.t_in_ms<L.nx; kn=L.arr_dt1.notna()
print("before",mb(L[kn&bf])); print("after",mb(L[kn&~bf])); print("diff",diff(L[kn&bf],L[kn&~bf]))
for z in ("mo",):
    for m in (10,11,12): print(m,"before",mb(L[kn&bf&(L.mo==m)]),"\n   after",mb(L[kn&~bf&(L.mo==m)]))
fast=(L.t_in_ms-L.t_arr)<=4
print("before, fill within 4 ms",mb(L[kn&bf&fast])); print("before, later",mb(L[kn&bf&~fast])); print("after",mb(L[kn&~bf]))
