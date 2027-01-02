# Glue (nothing rests on it: it only runs the Rust readers or lays out their rows): the Round 2 tables of kb/task/TK-1129/stop-limit.md from rows-r2.tsv and cmp.tsv
FNR==1{file++}
file==1 && FNR>1 { c[$1" "$2" "$3]=sprintf("%.1f / %.2f / %.0f / %d",$6,$7,$5,$4); next }
file==2 { q[$1" "$2]=sprintf("%.0f \\| %.0f \\| %.2f%s",$7,$8,$9,($10?" *":"")); next }
END{
 ns=split("feb-jul oct-18dec",S," ")
 for(s=1;s<=ns;s++){ sp=S[s]; print "\n### " (s==1?"February - July (chosen here)":"1 October - 18 December (read once)") "\n"
  print "| alive, D, fallback | all | long | short | ordinary same door \\$ \\| ordinary of equal fall \\$ \\| ratio |"; print "|---|---|---|---|---|"
  np=split("7 11 15",P," "); nd=split("0 1 2 3",D," "); nf=split("4 11",F," ")
  for(i=1;i<=np;i++)for(j=1;j<=nd;j++)for(k=1;k<=nf;k++){ a="r-19-"P[i]"-"D[j]"-"F[k]"-a"; if(!((a" "sp" all") in c))continue
   printf "| %s, %s, %s | %s | %s | %s | %s |\n",P[i],D[j],F[k],c[a" "sp" all"],c[a" "sp" long"],c[a" "sp" short"],q[a" "sp] } }
}
