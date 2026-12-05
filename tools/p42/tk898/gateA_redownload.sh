set -u
R=/data/tk898/gateA; rm -rf $R; mkdir -p $R
python3 - <<'PY'
import random, json
random.seed(7)
D="2026-03-10"
rows={}
for l in open("/root/tk686/out/files.tsv"):
    k,s,p,z,e=l.rstrip("\n").split("\t")
    if p==D and k in("aggTrades","klines1m"): rows[(k,s)]=(z,e)
tradfi=set(open("/data/p42-tk695/tradfi.txt").read().split())
import os
have=[s for (k,s) in rows if k=="aggTrades" and (("klines1m",s) in rows) and s not in tradfi and os.path.exists(f"/data/p42-tk695/mar/dl/klines-csv/{s}/{D}.csv") and os.path.exists(f"/data/p42-tk695/mar/dl/aggtrades/{s}/{s}-aggTrades-{D}.zip")]
pick=random.sample(sorted(have),40)
out=[]
for s in pick:
    out.append(("aggTrades",s,D,rows[("aggTrades",s)][0],rows[("aggTrades",s)][1])); out.append(("klines",s,D,rows[("klines1m",s)][0],rows[("klines1m",s)][1]))
open("/data/tk898/gateA/missing.tsv","w").write("\n".join("\t".join(r) for r in out)+"\n")
print(len(pick),"coins", D)
PY
python3 /data/p42-tk695/code/tk621_dl.py $R $R/dl 8 > $R/dl.log 2>&1; tail -1 $R/dl.log
D=2026-03-10; z_eq=0; z_ne=0; c_eq=0; c_ne=0; mt=0
for s in $(ls $R/dl/aggtrades); do
  a=$R/dl/aggtrades/$s/$s-aggTrades-$D.zip; b=/data/p42-tk695/mar/dl/aggtrades/$s/$s-aggTrades-$D.zip
  if cmp -s $a $b; then z_eq=$((z_eq+1)); else z_ne=$((z_ne+1)); echo "ZIPDIFF $s $(stat -c %s $a $b | tr '\n' ' ')"; fi
  a=$R/dl/klines-csv/$s/$D.csv; b=/data/p42-tk695/mar/dl/klines-csv/$s/$D.csv
  if cmp -s $a $b; then c_eq=$((c_eq+1)); else c_ne=$((c_ne+1)); echo "CSVDIFF $s"; fi
  [ "$(stat -c %Y $R/dl/aggtrades/$s/$s-aggTrades-$D.zip)" = "$(stat -c %Y /data/p42-tk695/mar/dl/aggtrades/$s/$s-aggTrades-$D.zip)" ] && mt=$((mt+1))
done
echo "zip equal $z_eq diff $z_ne ; klines csv equal $c_eq diff $c_ne ; same mtime-sec $mt"
stat -c '%y' $R/dl/aggtrades/0GUSDT/*2026-03-10.zip /data/p42-tk695/mar/dl/aggtrades/0GUSDT/*2026-03-10.zip 2>&1 | head -2
