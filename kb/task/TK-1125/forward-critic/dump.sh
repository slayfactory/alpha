#!/bin/bash
# my own dump of the stored lots; no engine run
cd /tmp/tk1125-fwdcrit; mkdir -p out; s=$(date +%s); N=/data/tk1125/newdays
FWD_DUMP=1 nice -n 15 ./look assembly --forward --flights 4 --threads 3 --out out \
  --range $N/2026-02-01_2026-07-31 2026-02-01 2026-07-31 work/fj 2151.579 1163.25 69.370 \
  --range $N/2026-10-01_2026-12-18-warm 2026-10-01 2026-12-18 work/oct 910.71 453.25 71.01 > out/log 2>&1
echo "rc $? $(( $(date +%s) - s )) s" > out/rc
gzip -1 out/lots-*.tsv; mv out/lots-2026-02*.gz out/lots-fj.tsv.gz; mv out/lots-2026-10*.gz out/lots-oct.tsv.gz
