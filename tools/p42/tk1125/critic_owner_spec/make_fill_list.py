import csv, gzip, datetime as dt
R = "C:/visual projects/alpha/kb/task/TK-1125/data/wick-only/"
M0 = int(dt.datetime(2026,10,14,tzinfo=dt.timezone.utc).timestamp()*1000)
M1 = int(dt.datetime(2026,11,14,tzinfo=dt.timezone.utc).timestamp()*1000)
def ms(*a): return int(dt.datetime(*a,tzinfo=dt.timezone.utc).timestamp()*1000)
T = {"AKEUSDT": (ms(2026,9,30,9,0), ms(2026,9,30,9,30)), "ONEUSDT": (ms(2026,9,29,9,15), ms(2026,9,29,9,50))}
cols = ["set","coin","D","sd","rung","mult","t_in","p_in","t_out","p_out","how","usd","level","centre","sigma","unit","k1"]
out = csv.writer(open("fills_in.csv","w",newline="",encoding="utf-8")); out.writerow(cols); n=0
for r in csv.DictReader(gzip.open(R+"k1-own-book/fills.csv.gz",'rt',encoding='utf-8')):
    if M0 <= float(r['t_in']) < M1:
        out.writerow(["all"]+[r[c] for c in cols[1:]]); n+=1
for r in csv.DictReader(gzip.open(R+"h6-leg-depth/h6-fills.csv.gz",'rt',encoding='utf-8')):
    k=r['sym']
    if k in T and T[k][0] <= float(r['t_in']) < T[k][1]:
        r['coin']=k; r['k1']='ex'; out.writerow(["ex"]+[r[c] for c in cols[1:]]); n+=1
print(n)
