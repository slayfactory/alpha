import csv,collections,glob
T=list(csv.DictReader(open("/data/tk911/tickf.csv")))
R="/data/tk914/run"
def load(w,c):
    d=f"{R}/fwd/{c}" if w=="fwd" else f"{R}/hist/{w}/{c}"
    return {(x["sym"],int(x["sig_min"])):x for x in csv.DictReader(open(f"{d}/short-trades.csv"))}
memo={}
def get(w,c):
    if (w,c) not in memo: memo[(w,c)]=load(w,c)
    return memo[(w,c)]
out=[]
for r in T:
    for cl in ("h10",):
        b=get(r["w"],r["cell"]); h=get(r["w"],r["cell"]+cl)
        k=(r["sym"],int(r["sig_min"]))
        bx=b[k]; hx=h.get(k)
        bp=float(bx["net"])*5
        assert abs(bp-float(r["pnl"]))<0.01, (k,bp,r["pnl"])
        cp=float(hx["net"])*5 if hx else 0.0
        out.append(dict(year=r["year"],base=r["cell"],w=r["w"],sym=r["sym"],day=r["day"],sig=r["sig_min"],sig_abs=r["sig_abs"],bk=bx["kind"],ck=hx["kind"] if hx else "gone",bp=bp,cp=cp,d=cp-bp,
          dur=(int(hx["exit_ms"])-int(hx["entry_ms"]))/3.6e6 if hx else 0,listed=r["listed"],sp=r["sp12_24h"],natr=r["natr"]))
w=csv.DictWriter(open("/data/tk914-ver/h10.csv","w"),list(out[0].keys())); w.writeheader(); w.writerows(out)
for base in ("cn","c5n"):
  for y in ("2025","2026"):
    rs=[x for x in out if x["base"]==base and x["year"]==y]
    D=sum(x["d"] for x in rs); B=sum(x["bp"] for x in rs); C=sum(x["cp"] for x in rs)
    hit=[x for x in rs if x["ck"]=="takes" and x["bk"]!="takes"]
    ns=[x for x in rs if x["ck"]=="stop" and x["bk"]!="stop"]
    gone=[x for x in rs if x["ck"]=="gone"]
    oth=[x for x in rs if x not in hit and x not in ns and x not in gone]
    ds=sorted((x["d"] for x in rs),reverse=True)
    print(base,y,"n",len(rs),"base",round(B,1),"cell",round(C,1),"dD",round(D,1),
      "| hits",len(hit),round(sum(x["d"] for x in hit),1),"newstops",len(ns),round(sum(x["d"] for x in ns),1),"reach %.1f"%(100*len(hit)/(len(hit)+len(ns))),
      "| gone",len(gone),round(sum(x["d"] for x in gone),1),"other",len(oth),round(sum(x["d"] for x in oth),1),
      "| w/o top10",round(D-sum(ds[:10]),1),"top10",[round(v) for v in ds[:10]])
    cc=collections.Counter(); 
    for x in rs: cc[x["sym"]]+=x["d"]
    top=cc.most_common(5); print("   coins top5",[(s[:-4],round(v)) for s,v in top],"w/o top5 coins",round(D-sum(v for _,v in top),1),"ncoins",len(cc))
    mo=collections.defaultdict(float)
    for x in rs: mo[x["day"][:7]]+=x["d"]
    print("   months",{k:round(v) for k,v in sorted(mo.items())})
