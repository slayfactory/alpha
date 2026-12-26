# coin-hours to look at, by file NAMES and SIZES of the tick store only: per month N at random and N on a hot day (the day's file at least 5 times
# the coin's middle one); the hour at random. -> list.txt: label coin day hour
set -eu
S=/data/p42-tk599/tick-store; cd /dev/shm/vq-ks
{ cut -f1 /data/tk1125/newdays/cov-febjul/archive.tsv | uniq; tr , '\n' < /data/tk1125/newdays/2026-10-01_2026-12-18/list/symbols.txt; } | sort -u > names.txt
for c in $(cat names.txt); do ls -l "$S/$c" 2>/dev/null | awk -v c="$c" 'NF>8{d=substr($9,length(c)+2,10); if((d>="2026-02-01"&&d<="2026-07-31")||(d>="2026-10-01"&&d<="2026-12-18")) print c, d, $5}'; done > sizes.txt
awk 'BEGIN{srand(7)} {n[$1]++; v[$1,n[$1]]=$3; row[NR]=$0}
 END{for(c in n){m=n[c]; for(i=1;i<=m;i++) a[i]=v[c,i]; for(i=2;i<=m;i++){x=a[i]; j=i-1; while(j>0&&a[j]>x){a[j+1]=a[j]; j--} a[j+1]=x} med[c]=a[int((m+1)/2)]}
 for(r=1;r<=NR;r++){split(row[r],f," "); mo=substr(f[2],1,7); print rand(), mo, (f[3]>=5*med[f[1]]?"hot":"any"), f[1], f[2], int(rand()*23)+1; if(f[3]>=5*med[f[1]]) print rand(), mo, "any", f[1], f[2], int(rand()*23)+1}}' sizes.txt | sort -n |
 awk '{k=$2" "$3; lim=($2<"2026-08"?7:14); if(n[k]++<lim) print $2"_"$3, $4, $5, $6}' | sort > list.txt
wc -l sizes.txt list.txt; cut -d' ' -f1 list.txt | sort | uniq -c | tr '\n' ' '
