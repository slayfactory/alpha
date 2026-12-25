// verifier's own count of H-561, TK-1125. No code of alpha is linked. Reads rows561.tsv (my own rows), the stored not-held flags, the live orders. Open half only; no $.
use std::collections::*;use std::fs;
const DAY:i64=86_400_000;const D0:i64=20_727;const D1:i64=20_805;const OPEN:[i64;14]=[1,2,3,5,6,8,10,11,12,17,21,23,26,27];
fn open(d:i64)->bool{(D0..=D1).contains(&d)&&OPEN.contains(&((d-D0)/3+1))}
struct X(u64);impl X{fn n(&mut self,k:usize)->usize{self.0=self.0.wrapping_add(0x9E3779B97F4A7C15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9);z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB);z^=z>>31;((z as u128*k as u128)>>64)as usize}}
#[derive(Clone)]struct R{c:String,s:i64,w:f64,step:f64,tick:f64,sv:f64,s7:f64,s17:f64,gap:f64,f60:f64,b10:f64,b60:f64,push:f64,age:f64,vol:f64,kind:u8}
impl R{fn d(&self)->i64{self.s.div_euclid(DAY)}fn t(&self)->bool{self.sv<0.3}fn night(&self)->bool{self.d()==D0+22||self.d()==D0+23}fn fine(&self)->bool{self.tick<0.01}}
fn cut(v:&[&R],k:usize,f:&dyn Fn(&R)->f64)->Vec<usize>{let mut o:Vec<usize>=(0..v.len()).collect();o.sort_by(|&a,&b|f(v[a]).total_cmp(&f(v[b])));let mut c=vec![0;v.len()];for(r,&i)in o.iter().enumerate(){c[i]=r*k/v.len()}c}
fn stat(m:&[[f64;4]])->(f64,f64){let(mut a,mut b,mut w)=(0.,0.,0.);for q in m{if q[1]>0.&&q[3]>0.{a+=q[0];b+=q[2]/q[3]*q[1];w+=q[1]}}(a/w,b/w)}
struct O{d:f64,lo:f64,hi:f64,se:[f64;2]}
fn say(nm:&str,v:&[&R],cell:&[usize],y:&dyn Fn(&R)->bool,t:&dyn Fn(&R)->bool)->O{let mut ids:HashMap<usize,usize>=HashMap::new();let ce:Vec<usize>=cell.iter().map(|c|{let n=ids.len();*ids.entry(*c).or_insert(n)}).collect();let nc=ids.len();let mut m=vec![[0.;4];nc];
 for(r,&c)in v.iter().zip(&ce){let k=if t(r){0}else{2};m[c][k]+=y(r)as u8 as f64;m[c][k+1]+=1.}let(a,b)=stat(&m);let mut o=O{d:(a-b)*100.,lo:0.,hi:0.,se:[0.;2]};let mut r=X(7);
 for bl in 0..2{let mut g:BTreeMap<(String,i64),BTreeMap<usize,[f64;4]>>=BTreeMap::new();for(x,&c)in v.iter().zip(&ce){let e=g.entry(if bl==1{(String::new(),(x.d()-D0)/3)}else{(x.c.clone(),x.d())}).or_default().entry(c).or_insert([0.;4]);let k=if t(x){0}else{2};e[k]+=y(x)as u8 as f64;e[k+1]+=1.}
  let g:Vec<Vec<(usize,[f64;4])>>=g.into_values().map(|x|x.into_iter().collect()).collect();let mut z:Vec<f64>=(0..2500).filter_map(|_|{let mut m=vec![[0.;4];nc];for _ in 0..g.len(){for(c,q)in &g[r.n(g.len())]{for k in 0..4{m[*c][k]+=q[k]}}}let(a,b)=stat(&m);Some((a-b)*100.).filter(|x|x.is_finite())}).collect();z.sort_by(f64::total_cmp);let q=|x:f64|z[((z.len()-1)as f64*x)as usize];
  if bl==0||q(0.975)-q(0.025)>o.hi-o.lo{o.lo=q(0.025);o.hi=q(0.975)}let u=z.iter().sum::<f64>()/z.len()as f64;o.se[bl]=(z.iter().map(|x|(x-u).powi(2)).sum::<f64>()/z.len()as f64).sqrt()}
 let nt=v.iter().filter(|r|t(r)).count();println!("{nm:<58} {:5.1} ({nt:5}) | {:5.1} ({:5}) | {:+5.1} [{:+5.1}; {:+5.1}] se cd {:.1} bl {:.1}",a*100.,b*100.,v.len()-nt,o.d,o.lo,o.hi,o.se[0],o.se[1]);o}
fn main(){let part=std::env::args().nth(1).unwrap();let mut held:HashMap<(String,i64),bool>=HashMap::new();let mut nousd:HashSet<(String,i64)>=HashSet::new();let mut hd:Vec<String>=vec![];
 for(i,l)in fs::read_to_string("/data/tk1125/mark-fade/held/rows.tsv").unwrap().lines().enumerate(){let c:Vec<&str>=l.split('\t').collect();if i==0{hd=c.iter().map(|x|x.to_string()).collect();continue}let k=(c[0].to_string(),c[1].parse::<i64>().unwrap());if c[6]=="NaN"{nousd.insert(k.clone());}held.insert(k,c[4]=="1");}
 let mut all:Vec<R>=vec![];for l in fs::read_to_string("rows561.tsv").unwrap().lines().skip(1){let c:Vec<&str>=l.split('\t').collect();let f=|i:usize|c[i].parse::<f64>().unwrap();let s:i64=c[1].parse().unwrap();assert!(open(s.div_euclid(DAY)));let kind=match held.get(&(c[0].to_string(),s)){Some(false)=>1,Some(true)=>2,None=>0};
  all.push(R{c:c[0].into(),s,w:f(2),step:f(3),tick:f(4),sv:f(5),s7:f(6),s17:f(7),gap:f(8),f60:f(9),b10:f(10),b60:f(11),push:f(12),age:f(14),vol:f(16),kind})}
 let ok:Vec<&R>=all.iter().filter(|r|r.sv.is_finite()).collect();let rows:Vec<&R>=ok.iter().filter(|r|r.kind==1).copied().collect();let fine:Vec<&R>=ok.iter().filter(|r|r.fine()).copied().collect();let co:Vec<&R>=ok.iter().filter(|r|!r.fine()).copied().collect();
 let e=|r:&R|r.b60<=0.;let e10=|r:&R|r.b10<=0.;let ep=|r:&R|r.b60<=r.push;let t=|r:&R|r.t();let g=|r:&R|r.gap;
 let five=|v:&[&R]|cut(v,5,&g);let cross=|v:&[&R],a:usize,b:usize,f:&dyn Fn(&R)->f64|->Vec<usize>{let x=cut(v,a,&g);let y=cut(v,b,f);x.iter().zip(y).map(|(p,q)|p*100+q).collect()};
 let no=|v:&[&R]|->Vec<R>{v.iter().filter(|r|!r.night()).map(|r|(*r).clone()).collect()};
 let S=|nm:&str,v:&[&R]|say(nm,v,&five(v),&e,&t);

 // part d: the unit of the distance. v3 = the wobble (sum of 1 s moves, 60 s) without the last 3 s, so S has no part in it.
 let mut w3:HashMap<(String,i64),f64>=HashMap::new();for l in fs::read_to_string("rows561b.tsv").unwrap().lines().skip(1){let c:Vec<&str>=l.split('\t').collect();w3.insert((c[0].into(),c[1].parse().unwrap()),c[16].parse().unwrap());}
 let v3=|r:&R|w3[&(r.c.clone(),r.s)];let nf=no(&fine);let nf:Vec<&R>=nf.iter().collect();let nc=no(&co);let nc:Vec<&R>=nc.iter().collect();

 let na=no(&ok);let na:Vec<&R>=na.iter().collect();let cw=|v:&[&R]|->Vec<usize>{let x=cut(v,10,&g);let y=cut(v,5,&v3);x.iter().zip(y).map(|(p,q)|p*100+q).collect()};
 if part=="p"{for(nm,v)in[("fine",&fine),("coarse",&co),("rule 1",&rows)]{for k in[true,false]{let mut a:Vec<f64>=v.iter().filter(|r|r.t()==k).map(|r|r.push).collect();a.sort_by(f64::total_cmp);let z=a.iter().filter(|&&x|x<0.05).count();println!("{nm} {}: push % 25/50/75 {:.2} {:.2} {:.2} | under 0.05 % {:.0} of 100",if k{"turned"}else{"others"},a[a.len()/4],a[a.len()/2],a[a.len()*3/4],100.*z as f64/a.len()as f64)}}
  let mut m:BTreeMap<i64,(usize,usize)>=BTreeMap::new();for r in &ok{let z=m.entry((r.d()-D0)/3).or_default();z.0+=1;z.1+=r.t()as usize}println!("rows a block {:?}",m.values().map(|x|x.0).collect::<Vec<_>>());return}
 let v=if part=="an"{&na}else{&ok};let c=cw(v);println!("\n## all steps {part}");say("distance x wobble (3 s), ended",v,&c,&e,&t);say("  not by 0.5 %",v,&c,&|r|r.b60<=0.5,&t);say("  not by 1 %",v,&c,&|r|r.b60<=1.,&t);say("  by one push",v,&c,&ep,&t);
 let mut id:HashMap<(String,i64),usize>=HashMap::new();let c3=cut(v,5,&g);let cc:Vec<usize>=v.iter().zip(&c3).map(|(r,q)|{let n=id.len();*id.entry((r.c.clone(),r.d())).or_insert(n)*10+q}).collect();say("inside a coin-day x distance fifth, ended",v,&cc,&e,&t);say("  not by 0.5 %",v,&cc,&|r|r.b60<=0.5,&t);
}
