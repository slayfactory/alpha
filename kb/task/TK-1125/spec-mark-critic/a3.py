# Glue: review tables over stored lots; no tape, no book, no rule rests on it.
from base import *
L["wait"]=L.t_in_ms-L.t_arr; L["nx"]=L.t_arr+L.arr_dt1; L=L[L.arr_dt1.notna()].copy(); L["bf"]=L.t_in_ms<L.nx
print("## by the wait alone")
for a,b in ((0,5),(5,50),(50,250),(250,1000),(1000,2000),(2000,99999)): q=L[(L.wait>=a)&(L.wait<b)]; print(a,b,mb(q),"before the row %.0f of 100"%(100*q.bf.mean()))
print("## one wait, before / after the row")
for a,b in ((5,1000),(50,1000),(1,1000)):
    q=L[(L.wait>=a)&(L.wait<b)]; print(a,b,"\n  before",mb(q[q.bf]),"\n  after ",mb(q[~q.bf]),"\n  diff",diff(q[q.bf],q[~q.bf]))
print("## placebo: a false stamp x ms after the true second, all lots; difference before - after")
for x in (0,125,250,375,500,625,750,875):
    nx=L.t_arr+((x-L.t_arr%1000)%1000).replace(0,1000); b=L.t_in_ms<nx; print(x,"before %.1f after %.1f"%(b.sum()/4,(~b).sum()/4),diff(L[b],L[~b]),"| waits 5 - 1000 only:",diff(L[b&L.wait.between(5,999)],L[~b&L.wait.between(5,999)]))
print("wait under 1 s / over:",mb(L[L.wait<1000]),"\n",mb(L[L.wait>=1000]),"\n",diff(L[L.wait<1000],L[L.wait>=1000]))
print("## the state: a 1%+ row that way in the 60 s before the fill, against none"); s=L.fill_since1.notna(); n=L.fill_since1.isna()&L.fill_m0.notna()
print("yes",mb(L[s]),"\nno ",mb(L[n]),"\ndiff",diff(L[n],L[s]))
for m in (10,11,12): print(m,"yes",mb(L[s&(L.mo==m)]),"\n   no",mb(L[n&(L.mo==m)]))
print("the same inside waits under 1 s: yes",mb(L[s&(L.wait<1000)]),"\n no",mb(L[n&(L.wait<1000)]))
print("## MACD exits: hold s",((L.t_out_ms-L.t_in_ms)[L.how==30]/1000).quantile([0,.05,.1,.25,.5,.75,.9,.95,1]).round(1).tolist()); print("36",((L.t_out_ms-L.t_in_ms)[L.how==36]/1000).quantile([0,.5,1]).round(1).tolist())
q=L[L.how==30]; print("MACD exits in minus",(q.usd<=0).sum()/4,q.usd[q.usd<=0].sum()/4,"in plus",(q.usd>0).sum()/4,q.usd[q.usd>0].sum()/4)
