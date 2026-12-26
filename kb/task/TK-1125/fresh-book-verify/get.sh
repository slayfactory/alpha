BOX="u677479@u677479.your-storagebox.de:tk1125-tardis-2026-11/days"
for x in XPLUSDT-20758 MAGMAUSDT-20762 1000CATUSDT-20759 MAGMAUSDT-20758 MAGMAUSDT-20759 BTWUSDT-20759 BTWUSDT-20760 JCTUSDT-20758 JCTUSDT-20759 ARIAUSDT-20762 ARIAUSDT-20763; do echo $x; done | xargs -P 3 -I{} rsync -q -e "ssh -p 23 -i /root/.ssh/id_box -o BatchMode=yes" "$BOX/incremental_book_L2-{}.csv.gz" /dev/shm/tk1125-ev18/d/
echo done > /dev/shm/tk1125-ev18/d/ok
