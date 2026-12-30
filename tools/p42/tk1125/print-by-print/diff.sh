#!/bin/bash
# Glue: TK-1125 print by print, item 4: where P's sends differ from the present rule's on one range, counts a grid from the
# engine's orders (`sn/p*/blow-orders.tsv`, one order a blow) and the raw $ of their lots from the 4 ms lots tables (size x
# net: before the brake, the room and one lot a coin). Joins two stored outputs, computes no result of its own.
# usage: diff.sh <fj|oct|as|dec>
set -euo pipefail
R=${1:?fj|oct|as|dec}; P=/data/tk1125/print-by-print/p
case $R in
  fj) V=/tmp/tk1125-dset/fj/v; T=/dev/shm/tk1125-rows/tables/lots-2026-02-01_2026-07-31-4ms.tsv.zst ;;
  oct) V=/tmp/tk1125-dset/oct/v; T=/dev/shm/tk1125-rows/tables/lots-2026-10-01_2026-12-18-4ms.tsv.zst ;;
  as) V=/tmp/tk1125-dd/as/v; T=/tmp/tk1125-dd/tables/lots-2026-08-01_2026-09-30-4ms.tsv.zst ;;
  dec) V=/tmp/tk1125-dd/dec/v; T=/tmp/tk1125-dd/tables/lots-2026-12-19_2026-12-29-4ms.tsv.zst ;;
  *) echo "range $R"; exit 2 ;;
esac
# orders: side (now|p), cell, grid, coin, sd, blow ms, send ms, price, extreme, rejected, filled
orders() { awk -F'\t' -v who=$1 'BEGIN{OFS="\t"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_bounce_ms" in h) || !("extreme" in h) || !("rejected" in h)) exit 1; next}
  $h["cell"]=="8504" || $h["cell"]=="8704"{print "O",who,$h["cell"],$h["phase"],$h["coin"],$h["sd"],$h["t_blow_ms"],$h["t_bounce_ms"],$h["price"],$h["extreme"],$h["rejected"],$h["gone"]=="filled"}' "${@:2}"; }
# lots: side, cell, grid, coin, sd, send ms, $
lots() { zstdcat $2 | awk -F'\t' -v who=$1 'BEGIN{OFS="\t"} $1=="stream"{for(i=1;i<=NF;i++) h[$i]=i; next} /^#/{next}
  {print "L",who,($h["stream"]=="v4"?"8504":"8704"),$h["grid"],$h["coin"],$h["sd"],$h["send"],$h["size"]*$h["net"]}'; }
{
  lots now $T; lots p $P/tables/$(basename $T)
  orders now $V/sn/p0/blow-orders.tsv $V/sn/p250/blow-orders.tsv $V/sn/p500/blow-orders.tsv $V/sn/p750/blow-orders.tsv
  orders p $P/$R/v/sn/p0/blow-orders.tsv $P/$R/v/sn/p250/blow-orders.tsv $P/$R/v/sn/p500/blow-orders.tsv $P/$R/v/sn/p750/blow-orders.tsv
} | awk -F'\t' -v range=$R '
  $1=="L"{k=$2 SUBSEP $3 SUBSEP $4 SUBSEP $5 SUBSEP $6 SUBSEP $7; usd[k]+=$8; lot[k]++; all[$2,$3]+=$8/4; next}
  {k=$3 SUBSEP $4 SUBSEP $5 SUBSEP $6 SUBSEP $7; keys[k]=1; sent[$2,k]=$8; price[$2,k]=$9; ext[$2,k]=$10; rej[$2,k]=$11; filled[$2,k]=$12}
  function add(cls, side,   s){ for(s=1;s<=2;s++){ t=(s==1?"all":side); n[c,t,cls]+=0.25; np[c,t,cls]+=pl/4; nn[c,t,cls]+=nl/4; up[c,t,cls]+=pu/4; un[c,t,cls]+=nu/4; if(g!=""){ gs[c,t,cls]+=g; gn[c,t,cls]++ } } }
  END{
    for(k in keys){
      split(k,a,SUBSEP); c=a[1]; side=(a[4]>0?"long":"short")
      a_=sent["now",k]+0; b=sent["p",k]+0
      kn="now" SUBSEP c SUBSEP a[2] SUBSEP a[3] SUBSEP a[4] SUBSEP a_
      kp="p" SUBSEP c SUBSEP a[2] SUBSEP a[3] SUBSEP a[4] SUBSEP b
      nl=(a_>0?lot[kn]+0:0); nu=(a_>0?usd[kn]+0:0); pl=(b>0?lot[kp]+0:0); pu=(b>0?usd[kp]+0:0)
      used[kn]=(a_>0); used[kp]=(b>0)
      if(a_==0 && b==0) continue
      if(a_==0) cls="1 sent by P only"
      else if(b==0) cls="6 sent now only"
      else if(b<a_) cls="2 sent by P at an earlier ms"
      else if(b>a_) cls="5 sent by P at a later ms"
      else if(price["p",k]!=price["now",k] || ext["p",k]!=ext["now",k]) cls="3 same ms, earlier print (other extreme)"
      else cls="4 the same send"
      g=""; if(a_>0 && b>0 && cls!="4 the same send") g=100*(a[4]>0?1:-1)*(ext["p",k]-ext["now",k])/ext["now",k]
      add(cls, side)
      if(cls!="4 the same send"){ sd=(a[4]>0?1:-1); if(a_>0 && b>0 && ext["p",k]!=ext["now",k]) { if(sd*(ext["p",k]-ext["now",k])>0) shallow[c]+=0.25; else deeper[c]+=0.25 } }
      if(rej["p",k]>0){ rn[c]+=0.25; rl[c]+=pl/4; ru[c]+=pu/4 }
    }
    for(k in lot) if(!(k in used) || !used[k]){ split(k,a,SUBSEP); stray[a[1]]+=lot[k]; straytot+=lot[k] }
    printf "#range\tstream\tside\tclass\torders_a_grid\tlots_p\tlots_now\tusd_p\tusd_now\tusd_delta\tp_extreme_less_deep_pct_mean\n"
    for(x in n){ split(x,a,SUBSEP); printf "%s\t%s\t%s\t%s\t%.2f\t%.2f\t%.2f\t%.1f\t%.1f\t%.1f\t%s\n", range, (a[1]=="8504"?"version 4":"sticks"), a[2], a[3], n[x], np[x], nn[x], up[x], un[x], up[x]-un[x], (gn[x] ? sprintf("%.3f", gs[x]/gn[x]) : "-") }
    printf "#after a refusal (P, orders / lots / raw $ a grid): version 4 %.2f / %.2f / %.1f; sticks %.2f / %.2f / %.1f\n", rn["8504"], rl["8504"], ru["8504"], rn["8704"], rl["8704"], ru["8704"]
    printf "#P extreme less deep than now / deeper (orders a grid): version 4 %.2f / %.2f; sticks %.2f / %.2f\n", shallow["8504"], deeper["8504"], shallow["8704"], deeper["8704"]
    printf "#lots tables, raw $ a grid: version 4 now %.1f, P %.1f; sticks now %.1f, P %.1f; lots with no order joined: %d\n", all["now","8504"], all["p","8504"], all["now","8704"], all["p","8704"], straytot
  }'
