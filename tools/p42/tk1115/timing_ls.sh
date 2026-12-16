#!/bin/bash
# TK-1115 part LS: the timed passes of the row cache + lean bars (srv: copy to /data/tk1115/, run as `systemd-run --unit=tk1115-ls-timing3 --collect -p MemoryMax=40G bash timing_ls.sh`; the UNIT name inside must match). Result: kb/task/TK-1115/ls-proof/timing3.out
# TK-1115 LS TIMED passes: list -> tables -> native columns -> answer in ONE command (idea.sh), the engine lock held by the lane, run ALONE (waits for a quiet machine). Sets and work dirs on tmpfs, the row cache on tmpfs.
CODE=/data/tk1115/code-ls/tools/p42/tk1115; NEW=/data/tk1115/alpha-ls-plain; MST=/data/tk1116/reh/alpha-m490; FEAT=/data/tk1116/reh/feat/rh1_one.py
OLD=/data/tk1115ll/dump16/lists; ONE=/data/tk1116/reh/lists/oneday; MOD=/data/tk1117/lists-mod
T=/dev/shm/tk1115ls-t; RC=$T/rc; mkdir -p $T
cpu_busy() { read -r _ a b c d e f g h _ < /proc/stat; t1=$((a+b+c+d+e+f+g+h)); i1=$((d+e)); sleep 5; read -r _ a b c d e f g h _ < /proc/stat; t2=$((a+b+c+d+e+f+g+h)); i2=$((d+e)); echo $(( 100*((t2-t1)-(i2-i1))/(t2-t1) )); }
quiet() { local ok=0; for i in $(seq 1 18); do b=$(cpu_busy); if [ "$b" -lt 8 ]; then ok=$((ok+1)); [ $ok -ge 2 ] && return 0; else ok=0; fi; done; echo "NOT QUIET (busy $b %)"; return 1; }
busy_j() { read -r _ a b c d e f g h i _ < /proc/stat; echo $((a+b+c+f+g+h)); }   # user nice system irq softirq steal (jiffies, no idle / iowait)
UNIT=tk1115-ls-timing3.service
pass1() {  # label list bin [env…] ; prints the PASS line; returns 1 when foreign CPU beside it was over 6 % of ours
  local L=$1 LST=$2 B=$3; shift 3
  declare -F pre_$L >/dev/null && pre_$L   # per-pass cache state (cold: an empty cache; changed list: a fresh copy of the warm one), the same on every retry
  quiet || echo "!! pass $L: the machine never went quiet"
  local lb=$(cut -d' ' -f1-3 /proc/loadavg) s=$(date +%s.%N) j1=$(busy_j) u1=$(systemctl show -p CPUUsageNSec --value $UNIT)
  env SETS_ROOT=$T WORKROOT=$T/work THREADS=8 PRIORITY=speed BIN=$B SIGLIST=$LST SET=t_$L "$@" bash $CODE/idea.sh $FEAT > $T/$L.out 2> $T/$L.log; local rc=$?
  local e=$(date +%s.%N) j2=$(busy_j) u2=$(systemctl show -p CPUUsageNSec --value $UNIT) w; w=$(awk -v a=$s -v b=$e 'BEGIN{printf "%.1f", b-a}')
  local mine foreign; mine=$(awk -v a=$u1 -v b=$u2 'BEGIN{printf "%.1f", (b-a)/1e9}'); foreign=$(awk -v j1=$j1 -v j2=$j2 -v m=$mine 'BEGIN{f=(j2-j1)/100-m; if (f<0) f=0; printf "%.1f", f}')
  local bad=0; awk -v f=$foreign -v m=$mine 'BEGIN{exit !(f > 0.06*m)}' && bad=1
  echo "PASS $L rc=$rc wall $w s = $(awk -v w=$w 'BEGIN{printf "%.1f", 3600/w}') lists/hour; our CPU $mine s, foreign CPU $foreign s ($([ $bad = 1 ] && echo CONTAMINATED || echo alone)); load before $lb, after $(cut -d' ' -f1-3 /proc/loadavg); env: $*"
  grep -E "^idea:|batches wall|native columns wall|list rows|WARN|FAIL" $T/$L.log | cut -c1-230 | head -12
  grep -hE "^rowcache " $T/t_$L/*/log $T/t_$L/*.xcols 2>/dev/null | sed -E 's/^rowcache [^:]*: //' | awk '{ cur=""; for (i=1;i<NF;i++) { k=$i; v=$(i+1); gsub(/[,;]/,"",k); gsub(/[,;]/,"",v); if (k=="ext"||k=="row"||k=="cols") cur=k; else if ((k=="hit"||k=="miss")&&cur!="") s[cur" "k]+=v; else if (k=="stored"||k=="verified"||k=="differing") s[k]+=v } } END { printf "counters:"; for (k in s) printf " [%s %d]", k, s[k]; printf "\n" }'
  mkdir -p /data/tk1115/timing-proof; cp -f $T/t_$L/list-stats.tsv /data/tk1115/timing-proof/$L.list-stats.tsv 2>/dev/null
  rm -rf $T/t_$L $T/work/t_$L   # tmpfs only
  return $bad
}
pass() {  # up to 3 tries; a pass that had foreign CPU beside it is repeated (the cache state of a pass is reset by pre_<label> on every try)
  local n; for n in 1 2; do pass1 "$@" && return 0; echo "-- pass $1 try $n was contaminated, repeating"; done; return 1
}
pre_4_cold() { rm -rf $RC; }
pre_7_mod_warm() { rm -rf $T/rc7; cp -r $RC $T/rc7; }
echo "binary new $(md5sum $NEW | cut -c1-8), master $(md5sum $MST | cut -c1-8)"
pass 2_ls_plain     $OLD $NEW WIN_PAR=4 LEAN_BARS=0
pass 3_ls_lean      $OLD $NEW WIN_PAR=4 LEAN_BARS=1
pass 4_cold         $OLD $NEW WIN_PAR=4 LEAN_BARS=1 P42_ROWCACHE=$RC
pass 5_warm         $OLD $NEW WIN_PAR=4 LEAN_BARS=1 P42_ROWCACHE=$RC
pass 6_oneday_warm  $ONE $NEW WIN_PAR=4 LEAN_BARS=1 P42_ROWCACHE=$RC
pass 7_mod_warm     $MOD $NEW WIN_PAR=4 LEAN_BARS=1 P42_ROWCACHE=$T/rc7
pass 8_oneday_nocache $ONE $NEW WIN_PAR=4 LEAN_BARS=1
pass 1_master_seq   $OLD $MST WIN_PAR=1
echo TIMING-DONE
