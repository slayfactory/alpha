set -u
R=/data/tk898/sample; rm -rf $R; mkdir -p $R
python3 - <<'PY'
import random, collections
random.seed(898)
agg=collections.defaultdict(dict); kl=collections.defaultdict(dict)
tradfi=set(open("/data/p42-tk695/tradfi.txt").read().split())
for l in open("/data/tk898/list/files.tsv"):
    k,s,p,z,e=l.rstrip("\n").split("\t")
    if s in tradfi: continue
    if k=="aggTrades": agg[s][p]=(z,e)
    elif k=="klines1m": kl[s][p]=(z,e)
out=[]
for D in ("2025-03-12","2025-06-16","2025-10-10"):
    alive=sorted(s for s in agg if D in agg[s] and D in kl[s])
    tot=sum(int(agg[s][D][0]) for s in alive)
    pick=random.sample(alive,40)
    ps=sum(int(agg[s][D][0]) for s in pick)
    print(D,"alive",len(alive),"day agg GB",round(tot/1e9,2),"sample",len(pick),"MB",round(ps/1e6,1),flush=True)
    for s in pick:
        out.append(("aggTrades",s,D,agg[s][D][0],agg[s][D][1])); out.append(("klines",s,D,kl[s][D][0],kl[s][D][1]))
open("/data/tk898/sample/missing.tsv","w").write("\n".join("\t".join(r) for r in out)+"\n")
PY
python3 /data/p42-tk695/code/tk621_dl.py $R $R/dl 8 > $R/dl.log 2>&1; tail -2 $R/dl.log
for D in 2025-03-12 2025-06-16 2025-10-10; do
  mkdir -p $R/tree-$D/aggtrades $R/tree-$D/klines
  for s in $(ls $R/dl/aggtrades); do [ -e $R/dl/aggtrades/$s/$s-aggTrades-$D.zip ] || continue
    mkdir -p $R/tree-$D/aggtrades/$s $R/tree-$D/klines/$s
    ln -s $R/dl/aggtrades/$s/$s-aggTrades-$D.zip $R/tree-$D/aggtrades/$s/
    ln -s $R/dl/klines-csv/$s/$D.csv $R/tree-$D/klines/$s/$D.csv
  done
  BIN=/data/p42-tk616/alpha-mk.396989e9
  P42_T0=$D $BIN breakout convert --src $R/tree-$D/klines --out $R/cache-$D --threads 2 > $R/convert-$D.log 2>&1
  P42_T0=$D $BIN breakout store-fill --trades $R/tree-$D/aggtrades --store $R/store --threads 2 --min-free-gb 45 --report $R/sf-$D > $R/sf-$D.log 2>&1
  echo "$D zipB $(cat $R/tree-$D/aggtrades/*/*.zip | wc -c) csvB $(cat $R/tree-$D/klines/*/*.csv | wc -c) tkB $(ls -l $R/store/*/*-$D.tk | awk '{s+=$5;n++} END{print s, n}') b42B $(ls -l $R/cache-$D/*.b42 | awk '{s+=$5;n++} END{print s, n}') klzipB $(cat $R/dl/klines/*/*-1m-$D.zip | wc -c)"
done
cat $R/sf-2025-10-10/report.txt | head -8
du -sh $R
