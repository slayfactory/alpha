# Glue: TK-1125 new-day chain, the variables of one run; sourced by every step after `F L` (the first and the last new day).
export LC_ALL=C
F=${1:?first new day, YYYY-MM-DD}; L=${2:?last new day, YYYY-MM-DD}
# the days the code may open: up to 30.12.2026 (В-400; 30.12 by the owner's word «по вчера»)
[[ $F == 2026-12-?? && $L == 2026-12-?? && ! $F > $L && ! $F < 2026-12-26 && ! $L > 2026-12-30 ]] || { echo "days: 2026-12-26 <= first <= last <= 2026-12-30, not $F .. $L"; exit 2; }
BUILD=${BUILD:-/dev/shm/tk1125-dec30}; BIN=$BUILD/bin; SRC=${SRC:-$BUILD/src}; GLUE=$SRC/tools/p42/tk1125/new-day
# the run before this one (its store files, lots, walk, feeds: what the older days are gated against) and this one
PREV=${PREV:-/dev/shm/tk1125-dec28}; W=${W:-/dev/shm/tk1125-day${L:8:2}}
R=$W/range; S=$W/pass; STORE=$W/store
TICKS=/data/p42-tk599/tick-store; A=/data/tk1125/all-coins; P=${P:-/data/pages/ml}
# the engine lock is waited for up to 8 h (its own default is 2 h): other studies share it
export LOCK_WAIT=${LOCK_WAIT:-28800}
dayno() { echo $(( $(date -u -d "$1" +%s) / 86400 )); }
FD=$(dayno $F); LD=$(dayno $L)
# lots before the cut must be those of the run before: the engine drops a window ending within 1 860 s of the end of its last day
CUT=$(( (FD * 86400 - 1860) * 1000 ))
ram() { while [ "$(free -g | awk '/^Mem/{print $7}')" -lt ${1:-8} ]; do echo "waiting for RAM"; sleep 30; done; }
lock() { . $A/engine-lock.sh; PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1; echo "lock taken $(date -u +%T)"; }
# a run before with a dead link reads as «no book» or «no tick file»: stop before anything reads it (old directories: `drop.sh`)
base_links() {
  local n
  [ -d $PREV/store ] && [ -d $PREV/pass/all/store ] || { echo "STOP: no base store in $PREV (set PREV)"; exit 1; }
  n=$(find $PREV/ -xtype l | wc -l)
  [ $n = 0 ] || { echo "STOP: $n dead links in the base $PREV"; find $PREV/ -xtype l -printf '  %p -> %l\n' | sed -n 1,3p; exit 1; }
}
unlock() { p42_lock_release; exec 9>&-; echo "lock released $(date -u +%T)"; }
wall() { echo "wall $1 $(( $(date +%s) - s )) s"; }
# hours of the new days the quote vendor did not have (`<coin>/<day>-HH.missing` in the warm store; the walk and the judge go on
# without them: sends unjudged, exits on the charge). A coin with an order or a lot that day stops the run, named; W/quotes-ok (the
# gap is the vendor's for good) lets it go on. The list goes to day.log either way.
quotes_check() { # <warm store> <directory of p*/{fills,blow-orders}.tsv>
  local d=$F all hit n=0
  while [[ ! $d > $L ]]; do
    awk -F'\t' -v day=$(dayno $d) 'FNR==1{split("", h); for(i=1;i<=NF;i++) h[$i]=i; t=("t_in_ms" in h) ? h["t_in_ms"] : h["t_blow_ms"]; c=h["coin"]; if(!t || !c) exit 1; next} int($t/86400000)==day{print $c}' $2/p*/fills.tsv $2/p*/blow-orders.tsv | sort -u > $W/quotes-coins.txt
    (cd $1 && find . -name "$d-*.missing") | sed 's|^\./||; s|\.missing$||' | sort > $W/quotes-missing-$d.txt
    awk -F/ 'FILENAME==ARGV[1]{c[$0]=1; next} ($1 in c)' $W/quotes-coins.txt $W/quotes-missing-$d.txt > $W/quotes-hit-$d.txt
    all=$(wc -l < $W/quotes-missing-$d.txt); hit=$(wc -l < $W/quotes-hit-$d.txt); n=$(( n + hit ))
    echo "quotes of $d: $(wc -l < $W/quotes-coins.txt) coins with an order or a lot, $all vendor hours missing, $hit of those coins: $(tr '\n' ' ' < $W/quotes-hit-$d.txt | cut -c1-600)" | tee -a $W/day.log
    d=$(date -u -d "$d +1 day" +%F)
  done
  [ $n = 0 ] || [ -e $W/quotes-ok ] || { echo "STOP: $n vendor hours missing for coins that traded. Late: delete $W/pass/**/<day>-*.missing and $W/done/{engine,gate,merge,walk}, run day.sh again. For good: touch $W/quotes-ok, run day.sh again" | tee -a $W/day.log; return 1; }
}
mkdir -p $W
