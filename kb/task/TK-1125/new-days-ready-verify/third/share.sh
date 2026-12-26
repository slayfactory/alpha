# the 99 % stop alone: read_share.py on the seen days' own lists, days taken out of the engine's side
set -eu; W=/dev/shm/vq-share; mkdir -p $W; D=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; R=/dev/shm/vq-nd3/read_share.py; cd $W
t() { python3 -I $R $1 $2 miss.tsv | tr '\n' ' '; echo "| $3"; }
t $D/coverage/archive.tsv $D/list/days.tsv "as it is"
awk -F'\t' 'NR==1||NR%110!=0' $D/list/days.tsv > d1; t $D/coverage/archive.tsv d1 "one day of 110 out: 0.9 % lost, every name read"
awk -F'\t' 'NR==1||NR%90!=0' $D/list/days.tsv > d2; t $D/coverage/archive.tsv d2 "one day of 90 out: 1.1 % lost, every name read"
awk -F'\t' '$2!="AGTUSDT"' $D/list/days.tsv > d3; t $D/coverage/archive.tsv d3 "one name not read, 0.2 %"
{ cat $D/coverage/archive.tsv; printf 'ZZZFAKEUSDT\t2026-12-01\n'; } > a1; t a1 $D/list/days.tsv "a made-up name with one day"
: > e; t e $D/list/days.tsv "an empty archive list"
