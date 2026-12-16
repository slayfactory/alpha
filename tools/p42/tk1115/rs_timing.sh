#!/bin/bash
# TK-1115 part RS: the restricted universe (`RESTRICT_SYMS=1`) against master, PAIRED, equality and throughput in one pass. One command list -> tables -> native columns -> answer (`idea.sh`), the engine lock held by the lane,
# run ALONE (waits for a quiet machine; a pass with foreign CPU over 6 % of ours is repeated). Sets, work dirs and the row caches on tmpfs (nothing is written to /data).
#   systemd-run --unit=tk1115rs-timing --collect -p MemoryMax=20G -p Nice=10 bash rs_timing.sh      (UNIT below must match the unit's name)
# TK-1115 part PT: BIN_R=<binary> RS_ON=0 turns the `r` arm into "this branch's BINARY, no restriction" (master binary BIN vs BIN_R, the same scripts, the same list): lists / hour of a Rust change.
# env: CODE_M (a `git archive master tools/p42` tree: <dir>/tools/p42/…), CODE_N (the branch tree, default: this file's own tree), BIN, FEAT, OLD (the list dir of the equality / timing passes), MOD (the changed list),
#      T (tmpfs root), REPS (3), CELLS (cold warm mod), UNIT, NOCACHE (1: no row cache; CELLS=cold only), KEEP (0: after a pass only the digests by coin name are kept, the set is deleted — 3 GB of tmpfs a pass count against the unit; 1: both sets are kept for the full compare), EQUIV_DIR (KEEP=1 only: the formal `guard.py equiv` over every pair, a private ledger in <dir>/reg; GUARD = the guard.py to use)
# per rep and cell, both arms (the arm that goes first alternates by rep): `m` = master scripts, `r` = RESTRICT_SYMS=1 on this branch's scripts, the same binary, the same list, the same feature.
#   cold  = an empty row cache         warm = the cache the cold pass of the same arm filled, the same list         mod = a changed list on a COPY of that warm cache (the real use: the coins of the list move)
# after each pair: `cmp_bynames.py` over the 16 windows (tables by coin name: `sym` remapped, everything else md5) and the lane's answer (answer.txt and signal_null.txt, with the wall seconds and the set name removed) md5.
# prints per pass `PASS <label> rc wall s = lists/hour, our CPU, foreign CPU` and per pair `PAIR <cell> rep <n>: tables <equal>/<n>, answer equal|DIFFERENT`; the table of medians at the end (`SUMMARY`).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CODE_N=${CODE_N:-$(cd "$HERE/../../.." && pwd)}; CODE_M=${CODE_M:?CODE_M = a tree with the master tools tree}
BIN=${BIN:-/data/tk1115/alpha-ls2-plain}; FEAT=${FEAT:-/data/tk1116/reh/feat/rh1_one.py}
OLD=${OLD:-/data/tk1115ll/dump16/lists}; MOD=${MOD:-/data/tk1117/lists-mod}
T=${T:-/dev/shm/tk1115rs/t}; REPS=${REPS:-3}; CELLS=${CELLS:-cold warm mod}; UNIT=${UNIT:-tk1115rs-timing.service}
mkdir -p "$T"; RCM=$T/rcm; RCR=$T/rcr
[ "${NOCACHE:-0}" = 1 ] && { RCM=; RCR=; }   # NOCACHE=1: P42_ROWCACHE is empty = the row cache is off (the `cold` cell only; the `equiv` run keeps two sets and has no room for two caches)
cpu_busy() { read -r _ a b c d e f g h _ < /proc/stat; t1=$((a+b+c+d+e+f+g+h)); i1=$((d+e)); sleep 5; read -r _ a b c d e f g h _ < /proc/stat; t2=$((a+b+c+d+e+f+g+h)); i2=$((d+e)); echo $(( 100*((t2-t1)-(i2-i1))/(t2-t1) )); }
quiet() { local ok=0; for i in $(seq 1 36); do b=$(cpu_busy); if [ "$b" -lt 8 ]; then ok=$((ok+1)); [ $ok -ge 2 ] && return 0; else ok=0; fi; done; echo "NOT QUIET (busy $b %)"; return 1; }
busy_j() { read -r _ a b c d e f g h i _ < /proc/stat; echo $((a+b+c+f+g+h)); }   # user nice system irq softirq steal (jiffies, no idle / iowait)
declare -A WALL
pass1() {  # label arm(m|r) list [env…]; the set stays in $T/t_<label> until `drop`; returns 1 when foreign CPU beside it was over 6 % of ours
  local L=$1 ARM=$2 LST=$3; shift 3
  local CODE=$CODE_M; local RS=(); local BX=$BIN; [ "$ARM" = r ] && { CODE=$CODE_N; BX=${BIN_R:-$BIN}; [ "${RS_ON:-1}" = 1 ] && RS=(RESTRICT_SYMS=1); }   # BIN_R / RS_ON=0 (TK-1115 part PT): the r arm = another BINARY, no restriction
  rm -rf "$T/t_$L" "$T/work/t_$L"
  quiet || echo "!! pass $L: the machine never went quiet"
  local lb=$(cut -d' ' -f1-3 /proc/loadavg) s=$(date +%s.%N) j1=$(busy_j) u1=$(systemctl show -p CPUUsageNSec --value "$UNIT")
  env SETS_ROOT=$T WORKROOT=$T/work THREADS=8 PRIORITY=speed BIN=$BX SIGLIST=$LST SET=t_$L "${RS[@]}" "$@" bash "$CODE/tools/p42/tk1115/idea.sh" "$FEAT" > "$T/$L.out" 2> "$T/$L.log"; local rc=$?
  local e=$(date +%s.%N) j2=$(busy_j) u2=$(systemctl show -p CPUUsageNSec --value "$UNIT") w; w=$(awk -v a=$s -v b=$e 'BEGIN{printf "%.1f", b-a}')
  local mine foreign bad=0; mine=$(awk -v a=$u1 -v b=$u2 'BEGIN{printf "%.1f", (b-a)/1e9}'); foreign=$(awk -v j1=$j1 -v j2=$j2 -v m=$mine 'BEGIN{f=(j2-j1)/100-m; if (f<0) f=0; printf "%.1f", f}')
  awk -v f=$foreign -v m=$mine 'BEGIN{exit !(f > 0.06*m)}' && bad=1
  WALL[$L]=$w
  echo "PASS $L rc=$rc wall $w s = $(awk -v w=$w 'BEGIN{printf "%.1f", 3600/w}') lists/hour; our CPU $mine s, foreign CPU $foreign s ($([ $bad = 1 ] && echo CONTAMINATED || echo alone)); load before $lb, after $(cut -d' ' -f1-3 /proc/loadavg); arm $ARM; env: ${RS[*]:-} $*; /data free $(df -BG --output=avail /data | tail -1 | tr -d ' ')"
  grep -E "^idea:|batches wall|native columns wall|list rows|WARN|FAIL" "$T/$L.log" | cut -c1-200 | head -10
  grep -hE "^rowcache " "$T/t_$L"/*/log "$T/t_$L"/*.xcols 2>/dev/null | sed -E 's/^rowcache [^:]*: //' | awk '{ cur=""; for (i=1;i<NF;i++) { k=$i; v=$(i+1); gsub(/[,;]/,"",k); gsub(/[,;]/,"",v); if (k=="ext"||k=="row"||k=="cols") cur=k; else if ((k=="hit"||k=="miss")&&cur!="") s[cur" "k]+=v; else if (k=="stored"||k=="verified"||k=="differing") s[k]+=v } } END { printf "  rowcache counters:"; for (k in s) printf " [%s %d]", k, s[k]; printf "\n" }'
  [ "$rc" = 0 ] || echo "!! pass $L: rc $rc"
  if [ "${KEEP:-0}" != 1 ]; then   # the tables of a pass are 3 GB of tmpfs charged to the unit: keep only their digests (by coin name) and the answer's, delete the set at once
    python3 "$CODE_N/tools/p42/tk1115/cmp_bynames.py" manifest "$T/t_$L" "$T/man_$L.json" || echo "!! pass $L: no manifest"
    ans "$L" > "$T/ans_$L"; rm -rf "$T/t_$L" "$T/work/t_$L"
  fi
  return $bad
}
pass() {  # up to 2 tries (a pass that had foreign CPU beside it is repeated; the cache state of the pass is reset by `pre_<label>` through $PRE)
  local n; for n in 1 2; do [ -n "${PRE:-}" ] && eval "$PRE"; pass1 "$@" && return 0; echo "-- pass $1 try $n was contaminated, repeating"; done; return 1
}
ans() {  # the normalized answer of a pass: sweep wall, set name and run path removed
  local L=$1 d; d=$(ls -d "$T/work/t_$L/runs"/* 2>/dev/null | head -1); [ -n "$d" ] || { echo "no-answer"; return; }
  { cat "$d/answer.txt" "$d/xgrid/signal_null.txt" 2>/dev/null; } | sed -E "s/sweep wall [0-9.]+ s/sweep wall X s/g; s#[A-Za-z0-9_/.-]*t_${L}[A-Za-z0-9_/.-]*#PATH#g; s/t_${L}/SET/g" | md5sum | cut -c1-12
}
pair() {  # cell rep labelM labelR: the tables by coin name and the answer (from the digests of the two passes; KEEP=1: from the two sets themselves, then the sets are dropped)
  local cell=$1 rep=$2 a=$3 b=$4 r1 r2 r3 neq
  if [ "${KEEP:-0}" = 1 ]; then
    python3 "$CODE_N/tools/p42/tk1115/cmp_bynames.py" "$T/t_$a" "$T/t_$b" > "$T/cmp_${a}_${b}.txt" 2>&1; r1=$?; r2=$(ans "$a"); r3=$(ans "$b")
  else
    python3 "$CODE_N/tools/p42/tk1115/cmp_bynames.py" compare-manifests "$T/man_$a.json" "$T/man_$b.json" > "$T/cmp_${a}_${b}.txt" 2>&1; r1=$?; r2=$(cat "$T/ans_$a" 2>/dev/null || echo no-answer); r3=$(cat "$T/ans_$b" 2>/dev/null || echo no-answer)
  fi
  neq=$(tail -1 "$T/cmp_${a}_${b}.txt")
  echo "PAIR $cell rep $rep: $neq (cmp rc $r1); answer md5 $r2 / $r3 $([ "$r2" = "$r3" ] && [ "$r2" != no-answer ] && echo equal || echo DIFFERENT)"
  [ "$r1" = 0 ] || grep -v " EQUAL" "$T/cmp_${a}_${b}.txt" | head -6
  if [ "${KEEP:-0}" = 1 ] && [ -n "${EQUIV_DIR:-}" ] && [ "$r1" = 0 ]; then   # the formal gate: `guard.py equiv` over the six table files of every window (the restricted run's three index-carrying files in their canonical form), a private ledger
    local cn="$EQUIV_DIR/canon_$cell$rep" w f g pairs=(); mkdir -p "$EQUIV_DIR/reg"; rm -rf "$cn"
    python3 "$CODE_N/tools/p42/tk1115/cmp_bynames.py" "$T/t_$a" "$T/t_$b" --canon "$cn" > /dev/null
    for w in $(ls "$T/t_$a"); do [ -d "$T/t_$a/$w/batch" ] || continue
      for f in batch/xbatch.json batch/xmask.bin batch/super/xtable.bin batch/super/xtable.json batch/super/xcols.bin batch/super/xcols.json; do
        g=$T/t_$b/$w/$f; [ -f "$cn/$w/$f" ] && g=$cn/$w/$f; pairs+=(--pair "$T/t_$a/$w/$f" "$g"); done; done
    REG_DIR="$EQUIV_DIR/reg" python3 "${GUARD:-/data/tk1115/regtools/guard.py}" equiv --new "$BIN" --old "$BIN" --scope list-restrict-syms "${pairs[@]}" > "$EQUIV_DIR/equiv-$cell$rep.json" 2> "$EQUIV_DIR/equiv-$cell$rep.err"
    echo "EQUIV $cell rep $rep: rc $?, $(python3 -c 'import json,sys; r=json.load(open(sys.argv[1])); print("files", r["files"], "digest", r["digest"])' "$EQUIV_DIR/equiv-$cell$rep.json" 2>&1 | tail -1)"; rm -rf "$cn"
  fi
  [ "${KEEP:-0}" = 1 ] && rm -rf "$T/t_$a" "$T/t_$b" "$T/work/t_$a" "$T/work/t_$b"
}
echo "binary $(md5sum "$BIN" | cut -c1-8)${BIN_R:+, r arm $(md5sum "$BIN_R" | cut -c1-8)}; master scripts $CODE_M, branch scripts $CODE_N; reps $REPS, cells $CELLS; /data free $(df -BG --output=avail /data | tail -1 | tr -d ' ')"
for rep in $(seq 1 "$REPS"); do
  if [ $((rep % 2)) = 1 ]; then ORD="m r"; else ORD="r m"; fi
  for cell in $CELLS; do
    case $cell in
      cold)  for x in $ORD; do case $x in m) PRE="rm -rf $RCM"; pass cold_m$rep m "$OLD" P42_ROWCACHE=$RCM ;; r) PRE="rm -rf $RCR"; pass cold_r$rep r "$OLD" P42_ROWCACHE=$RCR ;; esac; done; PRE=""; pair cold $rep cold_m$rep cold_r$rep ;;
      warm)  PRE=""; for x in $ORD; do case $x in m) pass warm_m$rep m "$OLD" P42_ROWCACHE=$RCM ;; r) pass warm_r$rep r "$OLD" P42_ROWCACHE=$RCR ;; esac; done; pair warm $rep warm_m$rep warm_r$rep ;;
      mod)   for x in $ORD; do case $x in
               m) PRE="rm -rf $T/rcm_mod; cp -r $RCM $T/rcm_mod"; pass mod_m$rep m "$MOD" P42_ROWCACHE=$T/rcm_mod; rm -rf "$T/rcm_mod" ;;
               r) PRE="rm -rf $T/rcr_mod; cp -r $RCR $T/rcr_mod"; pass mod_r$rep r "$MOD" P42_ROWCACHE=$T/rcr_mod; rm -rf "$T/rcr_mod" ;; esac; done; PRE=""; pair mod $rep mod_m$rep mod_r$rep ;;
    esac
  done
done
echo "SUMMARY (wall s, median of $REPS; ratio r/m per rep, then its median)"
for cell in $CELLS; do
  ms=""; rs=""; rt=""
  for rep in $(seq 1 "$REPS"); do m=${WALL[${cell}_m$rep]:-}; r=${WALL[${cell}_r$rep]:-}; [ -n "$m" ] && [ -n "$r" ] || continue; ms="$ms $m"; rs="$rs $r"; rt="$rt $(awk -v m=$m -v r=$r 'BEGIN{printf "%.3f", r/m}')"; done
  med() { printf '%s\n' "$@" | sort -n | awk '{a[NR]=$1} END{print (NR%2)?a[(NR+1)/2]:(a[NR/2]+a[NR/2+1])/2}'; }
  [ -n "$ms" ] && echo "SUMMARY $cell: master [$ms ] median $(med $ms) s = $(awk -v w=$(med $ms) 'BEGIN{printf "%.1f", 3600/w}') lists/hour; restricted [$rs ] median $(med $rs) s = $(awk -v w=$(med $rs) 'BEGIN{printf "%.1f", 3600/w}') lists/hour; r/m per rep [$rt ] median $(med $rt)"
done
echo TIMING-DONE
