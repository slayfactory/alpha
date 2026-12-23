#!/bin/sh
# Glue: TK-1125, the walk of moved lots only, shared by read.sh and ceil.sh (needs $BIN and $S). Computes nothing.
# $1 = out dir, then the four fills.tsv: walk the lots that moved since PREV (a walk.tsv; its `notional_usd` is the size walked) and put them
# into it. A row's key is (file, phase, job, coin, pos, lot, side, fill time)
again() {
  D=$1; shift
  n=0; sub=""
  for f in "$@"; do
    [ "$(cat ${f%fills.tsv}fills-parts.tsv 2>/dev/null | wc -l)" -le 1 ] || { echo "$f: lots in parts, the subset walk does not carry them"; exit 4; }
    mkdir -p $D/moved/$n
    awk -F'\t' -v n=$n '
      FNR==1 { delete c; for (i=1;i<=NF;i++) c[$i]=i; if (NR!=1) print; next }
      NR==FNR { if ($c["file"]==n) was[$c["phase"],$c["job"],$c["coin"],$c["pos"],$c["lot"],$c["sd"],$c["t_in_ms"]]=$c["notional_usd"]; next }
      { k=$c["phase"] SUBSEP $c["job"] SUBSEP $c["coin"] SUBSEP $c["pos"] SUBSEP $c["lot"] SUBSEP $c["sd"] SUBSEP $c["t_in_ms"]
        d=$c["size_usd"]-was[k]; if (!(k in was) || d>1 || d<-1) print }' $PREV $f > $D/moved/$n/fills.tsv
    sub="$sub $D/moved/$n/fills.tsv"; n=$((n + 1))
  done
  moved=$(cat $sub | grep -vc "^cell" || true)
  echo "$D walks $moved of $(( $(wc -l < $PREV) - 1 )) lots"
  if [ "$moved" = 0 ]; then cp $PREV $D/walk.tsv; return; fi
  $BIN book walk ${WALK:-} --fills $sub --store $S --threads 3 --out $D/moved/walk.tsv > $D/walk.summary 2> $D/walk.err || { tail -20 $D/walk.err; exit 1; }
  # by column name: a walk of a subset may hold fewer columns (those no lot of it fills); such a column keeps the old row's value
  awk -F'\t' -v OFS='\t' '
    FNR==1 { if (NR==1) { for (i=1;i<=NF;i++) nc[$i]=i } else { for (i=1;i<=NF;i++) { pc[$i]=i; ph[i]=$i }; n=NF; print }; next }
    NR==FNR { new[$nc["file"],$nc["phase"],$nc["job"],$nc["coin"],$nc["pos"],$nc["lot"],$nc["sd"],$nc["t_in_ms"]]=$0; got++; next }
    { k=$pc["file"] SUBSEP $pc["phase"] SUBSEP $pc["job"] SUBSEP $pc["coin"] SUBSEP $pc["pos"] SUBSEP $pc["lot"] SUBSEP $pc["sd"] SUBSEP $pc["t_in_ms"]
      if (k in new) { split(new[k], a, "\t"); for (i=1;i<=n;i++) if (ph[i] in nc) $i=a[nc[ph[i]]]; put++ }
      print }
    END { if (put!=got) { printf "%d walked rows, %d put back\n", got, put > "/dev/stderr"; exit 3 } }' $D/moved/walk.tsv $PREV > $D/walk.tsv
}
