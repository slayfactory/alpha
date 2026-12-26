# lots-mine.tsv (own rebuild) against the stored lots: usual clock (usual.tsv) and one clock (one-live.tsv), fine and every step
cd /data/tk1125/newdays-lookverify
for w in usual one-live; do awk -F'\t' -v w=$w 'BEGIN{o=(w=="usual")?11:14}
 NR==FNR{if(FNR>1){k=$3 FS $1 FS $2 FS $6; a[k]=$0} next}
 FNR==1{next}
 {f=($21==1)?"fine":"rest"; n[f]++; k=$1 FS $2 FS $3 FS $5; if(!(k in a)){miss[f]++; if($21==1&&nm++<12)print w,"not in mine:",$1,$2,$3,$4,$5,$6,$15; next}
  split(a[k],m,FS); seen[k]=1; pin=(m[7]-$7)/$7; pi[f]+=(pin<1e-9&&pin>-1e-9); s=m[9]/$8-1; sz[f]+=(s<1e-3&&s>-1e-3); tt=(m[o]==$6); to[f]+=tt; px=(m[o+1]-$17)/$17; pp=(px<1e-8&&px>-1e-8); po[f]+=pp;
  um=(($3*(m[o+1]-m[7])/m[7])-4.9e-4)*m[9]; us=$9*1e-4*$8; U[f]+=um/4; S[f]+=us/4; if(!pp||!tt||s>1e-3||s<-1e-3){d=um-us; D[f]+=d/4; if($21==1&&(d>1||d<-1)&&nd++<14)printf "%s differs: g%s %s %s tin %s size %.1f/%.1f out %s/%s px %s/%s usd %.2f/%.2f\n",w,$1,$2,$3,$5,m[9],$8,m[o],$6,m[o+1],$17,um,us}}
 END{for(f in n)printf "%s %s: stored %d, found %d, price in equal %d, size equal %d, exit ms equal %d, exit price equal %d; $ a grid mine %.1f stored %.1f\n",w,f,n[f],n[f]-miss[f],pi[f],sz[f],to[f],po[f],U[f],S[f]; c=0; for(k in a)if(!(k in seen))c++; print w,"mine not stored",c}' lots-mine.tsv $w.tsv; done
