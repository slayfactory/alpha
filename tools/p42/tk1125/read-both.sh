#!/bin/sh
# Glue: the repaired walk over the joint row and the border cells and the two tables (TK-1125, PS-1489 / PS-1490 / PS-1487);
# computes nothing. Walk tables and fetched hours stay in RAM (/dev/shm); the book store on disk is not written.
set -eu
P=/data/tk1125/border; M=/data/tk1125/line-flight/run; S=/dev/shm/tk1125-border-store; W=/dev/shm/tk1125-border-walk; cd $P
B=$P/alpha-wickentry; JOINT=401,402,403,404,421,422,423,424,425,426,434
md5sum $B
mkdir -p $S $W && cp -rsn /data/tk1125/book-store/. $S/
F=""; G=""; R=""; BR=""
for p in 0 250 500 750; do F="$F run/p$p/fills.tsv"; G="$G $M/p$p/fills.tsv"; R="$R run/p$p"; BR="$BR $M/p$p"; done
walk() { # $1 = out, $2 = store, the rest = flags and fills
  out=$1; store=$2; shift 2
  $B book walk --store $store --threads 6 --streams 8 --out $out "$@" > $out.summary 2> $out.err || { tail -20 $out.err; exit 1; }
}
# the hours the store lacks, counted before anything is fetched
walk $W/count-b.tsv /data/tk1125/book-store --stored-only --fills $F
walk $W/count-j.tsv /data/tk1125/book-store --stored-only --fills $G --cells $JOINT
n=$(awk -F'\t' 'FNR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $h["status"]!="walked"{print $h["coin"]" "int($h["t_out_ms"]/3600000)}' $W/count-b.tsv $W/count-j.tsv | sort -u | wc -l)
echo "coin-hours without a book in the store: $n"
[ "$n" -le 400 ] || { echo "over 400, nothing fetched"; exit 1; }
rm $W/count-*
set -a; . /root/.chft.env; set +a
walk $W/walk-border.tsv $S --fills $F
walk $W/walk-joint.tsv $S --fills $G --cells $JOINT
echo "hours fetched to RAM $(find $S -type f | wc -l), $(du -sh $S | cut -f1)"
awk -F'\t' 'BEGIN{print "cell\tname\tlabel\tbase"} NR>1 && $1 ~ /^(40[1-4]|42[1-6]|434)$/{print $1"\t"$2"\t"$3"\t0"}' /data/tk1125/line-flight/names.tsv > names-joint.tsv
$B book flight --joint --run $BR --walk $W/walk-joint.tsv --names names-joint.tsv --store $S --out out-both
$B book flight --border --run $R --walk $W/walk-border.tsv --base-run $BR --base-walk $W/walk-joint.tsv --names names.tsv --store $S --out out
for f in walk-border walk-joint; do awk -F'\t' -v f=$f 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} {n++; if($h["status"]!="walked") u++} END{print f" lots "n", without a book "u}' $W/$f.tsv; done
md5sum $W/walk-border.tsv $W/walk-joint.tsv out/*.tsv out-both/*.tsv
rm -r $S $W
du -sh $P; df -B1M --output=avail / | tail -1
