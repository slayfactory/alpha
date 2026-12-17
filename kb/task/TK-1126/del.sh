#!/bin/bash
# TK-1126 srv cleanup: DELETE rows of kb/task/TK-1126/inventory.md. Usage: del.sh <worker 1|2|3>
# Owner delete: «все стопаем кроме задачи вот новой по шпилям. и чистим сервер от барахла»
W=$1; LOG=/root/tk1126/del-$W.log; : > "$LOG"
# never remove anything inside these (the KEEP rows)
guard() {
  case "$1" in
    /data/p42-tk599|/data/p42-tk599/*|/data/tk901|/data/tk901/*|/data/collect|/data/collect/*|/data/p42-sigcache|/data/p42-sigcache/*|/data/market|/data/market/*|/data/tk1054|/data/tk1054/*|/data/tk1055|/data/tk1055/*|/data/tk855|/data/tk855/*|/data/chron/chron.sqlite*|/data/tk1115/sets/u16|/data/tk1115/sets/u16/*|/data/tk1116/cube/u16|/data/tk1116/cube/u16/*|/data/tk1108/run5|/data/tk1108/run5/*|/data/tk1108/run7|/data/tk1108/run7/*|/data/tk1108b/sigcache|/data/tk1108b/sigcache/*|/data/tk1112/vf|/data/tk1112/vf/*|/data/tk1110/runs|/data/tk1110/runs/*|/data/spot/tick-store|/data/spot/tick-store/*) return 1;;
    /data/*|/tmp/*|/root/*) return 0;;
    *) return 1;;
  esac
}
row() { # row <id> <path>...
  id=$1; shift; kb=0; n=0
  for p in "$@"; do
    if [ ! -e "$p" ] && [ ! -L "$p" ]; then echo "$id MISSING $p" >> "$LOG"; continue; fi
    if ! guard "$p"; then echo "$id REFUSED-guard $p" >> "$LOG"; continue; fi
    s=$(du -sk --one-file-system "$p" 2>/dev/null | cut -f1); kb=$((kb+${s:-0})); n=$((n+1))
    [ -n "$DRY" ] || rm -rf --one-file-system -- "$p"
  done
  av=$(df --output=avail -k / | tail -1)
  awk -v id="$id" -v n="$n" -v kb="$kb" -v av="$av" -v p="$*" 'BEGIN{printf "%s removed=%d du_before=%.2fG avail_now=%.1fG paths: %s\n", id, n, kb/1048576, av/1048576, substr(p,1,300)}' >> "$LOG"
}
cd /data
case "$W" in
1)
  row D01 /data/tk1117/sets/*
  row D02 /data/tk1117/rc-gate16 /data/tk1117/rc-gate4 /data/tk1117/rc-tA /data/tk1117/rc-tB
  row D03 /data/tk1117/work/u16
  row D04 /data/tk1117/prof
  # D21: the weekly full Chronicle copy, only when box:chron/ has the same file with the same size
  L=/data/chron/backup/chron-full-2026-12-13.sqlite
  RS=$(rclone --config /etc/rclone/box.conf lsl box:chron/chron-full-2026-12-13.sqlite 2>/dev/null | awk '{print $1}')
  LS=$(stat -c %s "$L" 2>/dev/null)
  if [ -n "$RS" ] && [ "$RS" = "$LS" ]; then echo "D21 size-check OK local=$LS box=$RS" >> "$LOG"; row D21 "$L"; else echo "D21 SKIPPED size mismatch local=$LS box=$RS" >> "$LOG"; fi
  row D22 /data/spot/klines
  ;;
2)
  row D05 /data/tk1116/reh/sets/*
  row D06 /data/tk1116/reh/work/rh8_a /data/tk1116/reh/work/rh8_b /data/tk1116/reh/work/rh8_c /data/tk1116/reh/work/rh9_delay90 /data/tk1116/reh/work/rh9_ident /data/tk1116/reh/work/rh9_oneday /data/tk1116/reh/work/rh9_round /data/tk1116/reh/work/u16
  row D07 /data/tk1116/cube/u4v
  row D08 /data/tk1115/sets/ll_one3 /data/tk1115/sets/u16ll /data/tk1115/sets/u16ll2
  row D09 /data/tk1115x/*-y10 /data/tk1115x/*-m03
  row D10 /data/tk1115p/eq/fwd /data/tk1115p/eq/wb /data/tk1115p/eq/y08
  row D11 /data/tk1115pc/sets/r0 /data/tk1115pc/sets/r1
  ;;
3)
  row D12 /data/tk1108/run6 /data/tk1108/h8 /data/tk1108/src-r8 /data/tk1108/tgt-plain /data/tk1108/tgt-prof
  # run4: keep tables/y08 (symlink target of /data/tk1108/xcols/neg)
  row D12b $(ls -d /data/tk1108/run4/* | grep -v '/tables$') $(ls -d /data/tk1108/run4/tables/* | grep -v '/y08$')
  row D13 /data/tk1108b/r/*
  row D14 /data/tk1108r12/h /data/tk1108r12/tgt-exp /data/tk1108r12/tgt-mst /data/tk1108r12/tgt-plain /data/tk1108r12/tgt-prof /data/tk1108r12/tgt-test
  row D15 /data/tk1108t/h /data/tk1108t/src-* /data/tk1108t/tgt /data/tk1108t/tgt-test
  row D16 /data/tk1108e/rec /data/tk1108e/src /data/tk1108e/tgt
  row D17 /data/tk1110/batch /data/tk1110/pgo /data/tk1110/src-g0
  row D18 /data/tk1112/bench /data/tk1112/null /data/tk1112c/h /data/tk1112c/src /data/tk1112c/tgt-plain /data/tk1112c/tgt-test
  row D19 /data/tk1113x/h /data/tk1113x/src /data/tk1113x/src-cg /data/tk1113x/tgt-cg /data/tk1113x/tgt-check /data/tk1113x/tgt-plain /data/tk1113x/tgt-prof /data/tk1113x/tgt-test
  row D20 /data/tk1114/f4/eng_mask /data/tk1114/f4/eng_mask_a /data/tk1114/f4/eng_mask_yh0 /data/tk1114/f4/eng_mask_yh1 /data/tk1114/f4/eng_mask_zl0 /data/tk1114/f4/eng_mask_zl1 /data/tk1114/f4/eng_rule /data/tk1114/mut-target
  # D23: /tmp top-level entries untouched for more than 24 h (not dot-names)
  t0=$(du -sk --one-file-system /tmp 2>/dev/null | cut -f1); cnt=0
  while IFS= read -r -d '' p; do
    guard "$p" || continue
    [ -n "$DRY" ] || rm -rf --one-file-system -- "$p"; cnt=$((cnt+1))
  done < <(find /tmp -mindepth 1 -maxdepth 1 -mtime +0 ! -name '.*' ! -name 'systemd-private-*' ! -name 'tmux-*' ! -name 'ssh-*' ! -name 'snap-private-tmp*' -print0 2>/dev/null)
  t1=$(du -sk --one-file-system /tmp 2>/dev/null | cut -f1)
  awk -v c="$cnt" -v a="$t0" -v b="$t1" 'BEGIN{printf "D23 removed=%d tmp_before=%.2fG tmp_after=%.2fG freed=%.2fG\n", c, a/1048576, b/1048576, (a-b)/1048576}' >> "$LOG"
  row D24 /root/.debug /root/xgbench /root/tk686 /root/tk694 /root/perf711 /root/tk675 /root/p40pgo526 /root/bnws-smoke16 /root/bnws-smoke64
  ;;
esac
echo "worker $W done $(date -u +%H:%M:%S) avail=$(df -h --output=avail / | tail -1)" >> "$LOG"
touch /root/tk1126/del-$W.done
