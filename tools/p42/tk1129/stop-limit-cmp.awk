# glue: each send-ahead arm beside the ordinary order made larger / smaller to the same fall (ord curve = eq-steps/*.ord)
# usage: awk -f stop-limit-cmp.awk ordinary-larger-r2.tsv(no header) FS="\t" rows-r2.tsv > equal-fall-r2.tsv
NR==FNR{key=$1" "$2; i=++n[key]; f[key,i]=$4; u[key,i]=$6; if($4>fm[key])fm[key]=$4; if($6>um[key])um[key]=$6; if($3==1)one[key]=$6; next}
function at(key,F,   i,lf,lu,hf,hu){
  if(F>=fm[key]) return um[key]
  lf=0; lu=0; hf=1e9
  for(i=1;i<=n[key];i++){ if(f[key,i]<=F && f[key,i]>lf){lf=f[key,i];lu=u[key,i]} if(f[key,i]>F && f[key,i]<hf){hf=f[key,i];hu=u[key,i]} }
  if(hf==1e9) return um[key]
  return lu+(hu-lu)*(F-lf)/(hf-lf)
}
$3=="all" && $1~/^r-/ { split($1,p,"-"); key=p[5]" "$2; e=at(key,$6); printf "%s\t%s\t%d\t%.2f\t%.2f\t%.0f\t%.0f\t%.0f\t%.2f\t%d\n",$1,$2,$4,$6,$7,$5,one[key],e,$5/e,($6>fm[key]) }
