set -u
R=/data/tk898/gateA; D=2026-03-10
mkdir -p $R/tree/aggtrades; for s in $(ls $R/dl/aggtrades); do mkdir -p $R/tree/aggtrades/$s; ln -sf $R/dl/aggtrades/$s/$s-aggTrades-$D.zip $R/tree/aggtrades/$s/; done
P42_T0=$D /data/p42-tk616/alpha-mk.396989e9 breakout store-fill --trades $R/tree/aggtrades --store $R/store --threads 2 --min-free-gb 45 --report $R/sf > $R/sf.log 2>&1; tail -1 $R/sf.log
python3 - <<'PY'
import glob, os
R="/data/tk898/gateA/store"; P="/data/p42-tk599/tick-store"; D="2026-03-10"
full=body=hdr_only=0; n=0
for p in glob.glob(R+f"/*/*-{D}.tk"):
    s=p.split("/")[-2]; q=f"{P}/{s}/{s}-{D}.tk"
    a=open(p,"rb").read(); b=open(q,"rb").read(); n+=1
    if a==b: full+=1
    elif len(a)==len(b) and a[96:]==b[96:] and a[:16]==b[:16]: body+=1
    else: print("DIFF",s,len(a),len(b))
print("n",n,"byte-equal",full,"equal except header mtime bytes 16:96",body)
PY
