#!/bin/bash
# TK-986 final re-run of the liquidation tables over every compact hour file present at the end (srv; systemd-run --nice=10 -p CPUQuota=100% -p MemoryMax=8G)
cd /data/tk986/code
D=/data/tk931/liq/all,/data/tk934/liq/all,/data/tk985/s1b/liq/all,/data/liq-vendor/all,/data/tk986/liq-switch/all; O=/data/tk986/out
date -u +%FT%TZ > $O/liq_final.stamp
for d in ${D//,/ }; do echo $d $(ls $d | wc -l); done >> $O/liq_final.stamp
/usr/bin/python3 liq_all_hours.py $D /data/tk931/coverage.csv,$O/fresh.csv $O/liq_hours_f.csv $O/liq_months_f.md > $O/liq_final.log 2>&1
/usr/bin/python3 liq_fix_clock.py $D $O/vendor_sizes.csv $O/liq_fix_clock_f.md $O/liq_fix_clock_f.json >> $O/liq_final.log 2>&1
/usr/bin/python3 liq_fix_cluster.py $D $O/liq_fix_cluster_f.md $O/liq_fix_cluster_f.json >> $O/liq_final.log 2>&1
/usr/bin/python3 liq_clusters.py $D $O/liq_clusters_f.md $O/liq_clusters_f.csv >> $O/liq_final.log 2>&1
echo done >> $O/liq_final.log
