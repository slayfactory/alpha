exec(open("recount.py").read().split("for base,cell in")[0])
for base,cell in [("c0","c0f30s20t24")]:
  for y,W in [("2025",W25),("2026",W26)]:
    B=load(base,W); C=load(cell,W); M=defaultdict(lambda:[0,0.,0,0.,0,0.,0,0.])
    for k in set(B)|set(C):
      b=B.get(k); c=C.get(k); m=ds((c or b)["ext"])[:7]; d=(c["usd"] if c else 0)-(b["usd"] if b else 0)
      M[m][6]+=1 if b else 0; M[m][7]+=d
      if c and b and c["takes"]>b["takes"]: M[m][0]+=1; M[m][1]+=d
      elif c and c["kind"]=="stop" and (b is None or b["kind"]!="stop"): M[m][2]+=1; M[m][3]+=d
      elif abs(d)>1e-9: M[m][4]+=1; M[m][5]+=d
    print(y, "month: base n | far hits n,D | new stops n,D | other n,D | sumD | reach%")
    for m in sorted(M):
      v=M[m]; r=100*v[0]/(v[0]+v[2]) if v[0]+v[2] else float("nan")
      print(f"  {m}: {v[6]:3d} | {v[0]:2d} {v[1]:+6.0f} | {v[2]:2d} {v[3]:+6.0f} | {v[4]:2d} {v[5]:+5.0f} | {v[7]:+6.0f} | {r:4.0f}")
