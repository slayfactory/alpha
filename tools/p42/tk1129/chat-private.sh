#!/bin/bash
# Glue: TK-1129 chat-checks item 2: our account stream's messages against the public prints of the same coin near the same
# exchange stamp, both heard on the bot's own monotonic-anchored ns clock (the difference is free of the clock offset).
# usage: chat-private.sh <dir with the bot's live files>
cd "$1"
{
  # P coin T heard   (public, the first copy of a trade)
  awk -F'\t' '$1=="p" && !seen[$3 FS $9]++ {print "P", $3, $4, $5}' trigger-prints-*.tsv dummy-prints-*.tsv
  awk -F'\t' 'FNR>1 { for (i=1;i<=3;i++) {} 
      if ($12>0 && $13>0) print "E", "new", $1, $12, $13, $25
      if ($16>0 && $17>0) print "E", "triggered", $1, $16, $17, $25
      if ($19>0 && $20>0) print "E", "expired", $1, $19, $20, $25 }' trigger-dummies-*.tsv
  awk -F'\t' 'FNR>1 && $13>0 { print "E", "new", $1, $13, $14, "own-stop" }' own-stops-*.tsv
} | gawk '
$1=="P"{n++; c[n]=$2; t[n]=$3; h[n]=$4; next}
{ kind=$2; coin=$3; T=$4; heard=$5; r=$6; m=0; split("",a); best=""
  for(i=1;i<=n;i++) if(c[i]==coin && t[i]>=T-50 && t[i]<=T+50){ a[++m]=(h[i]-t[i]*1000000)/1e6; if(t[i]==T && (best=="" || h[i]<best)) best=h[i] }
  k=asort(a)
  printf "%s\t%s\t%s\t%d\t%.2f\t%d\t%s\t%s\n", kind, coin, r, (k?k:0), (heard-T*1000000)/1e6, m, (m? sprintf("%.2f", a[int((m+1)/2)]):"-"), (best!=""? sprintf("%.2f",(heard-best)/1e6):"-") }
'
