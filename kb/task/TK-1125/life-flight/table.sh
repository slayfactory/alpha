#!/bin/sh
# Glue: TK-1125 H-574, the two tables of `life-flight.md` from the stored `rows-<flight>.tsv` (`book hold`, $ on one 500 $ deposit; / 5 = %
# of it) and `place.tsv` (`book stick-share`). Prints markdown. Computes nothing but the unit (% of the deposit).
# cd kb/task/TK-1125/life-flight && sh table.sh
set -eu
for s in fine all; do
  [ $s = fine ] && echo "Fine step:" || echo "Every contract:"
  echo "| life, flight ms | lots | % | dd % | at live's dd % | Sharpe | won | +/- | worst \$ | MFE/MAE R | long/short % | Oct/Nov/Dec % | minus live, %: 3-day; coin-days | A 5th/4th/3rd | B | further |"
  echo "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
  p=$s; [ $s = fine ] || p=every
  awk -F'\t' -v s=$s -v p=$p '
    FILENAME=="place.tsv"{ if(FNR==1){for(i=1;i<=NF;i++) c[$i]=i; next}
      if($3!="all" || index($1,p)!=1) next; k=$2"|"substr($1,length(p)+1); t=$4
      v[k,t]=sprintf("%.0f/%.0f/%.0f",$(c["of100_fifth"]),$(c["of100_quarter"]),$(c["of100_third"])); fur[k]=sprintf("%.0f",$(c["live_further"])); next }
    FNR==1||$1!=s{next}
    { k=$3"|"$4 }
    $2=="long"{L[k]=$5/5; next} $2=="short"{S[k]=$5/5; next}
    { row[k]=$0; order[++n]=k }
    END{ for(i=1;i<=n;i++){ k=order[i]; split(row[k],f,"\t")
      d=sprintf("%+.0f [%+.0f; %+.0f]; [%+.0f; %+.0f]", f[9]/5, f[10]/5, f[11]/5, f[28]/5, f[29]/5); if(f[3]=="live") d="-"
      name=f[3]=="live"?"live":(f[3]=="ms50"?"50 ms":"1 s"); far=f[3]=="live"?"-":fur[k]
      printf "| %s, %d | %.0f | %.0f | %.1f | %.0f | %.1f | %.0f | %.2f | %.1f | %.2f/%.2f | %.0f/%.0f | %.0f/%.0f/%.0f | %s | %s | %s | %s |\n", name, f[4], f[15], f[6], f[13]/5, f[12]/5, f[14], 100*f[16], f[17], f[18], f[19], f[20], L[k], S[k], f[21]/5, f[22]/5, f[23]/5, d, v[k,"half"], v[k,"whole"], far } }
  ' place.tsv rows-4.tsv rows-5.tsv rows-6.tsv rows-8.tsv
  echo
done
