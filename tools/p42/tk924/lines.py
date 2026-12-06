import pickle,datetime as dt,math,sys
rows=pickle.load(open(sys.argv[1]+"/trades.pkl","rb"))
def per(m): return "2025" if m<"2026" else "J-O 2026" if m<="2026-10" else "N-D 2026"
def binge(k,n,p): return sum(math.comb(n,i)*p**i*(1-p)**(n-i) for i in range(k,n+1))
def binle(k,n,p): return sum(math.comb(n,i)*p**i*(1-p)**(n-i) for i in range(0,k+1))
for b in ("c0","cn","c5n"):
    agg={}
    for r in rows:
        if r["base"]!=b: continue
        m=dt.datetime.fromtimestamp(r["ent"]/1000,dt.timezone.utc).strftime("%Y-%m"); P=per(m)
        a=agg.setdefault(P,{"hit":[0,0.],"ns":[0,0.],"oth":[0,0.],"van":[0,0.]})
        d=r["cu"]-r["bu"]
        k="hit" if r["hit"] else "ns" if r["ns"] else "van" if not (r["inb"] and r["inc"]) else "oth"
        a[k][0]+=1; a[k][1]+=d
    print(b, {P:{k:f"{v[0]}·{v[1]:+.0f}" for k,v in a.items()} for P,a in agg.items()})
print("K5N squeeze 21/28 at p 0.61:", round(binge(21,28,0.61),3), " K0 27/37 at 0.64:", round(binge(27,37,0.64),3))
print("K5N alt-up 0/10 at 0.33:", round(binle(0,10,0.33),3), " K0 1/12 at 0.285:", round(binle(1,12,0.285),3))
