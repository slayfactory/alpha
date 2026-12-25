// verifier TK-1127 H-576: totals, a paired expectation, permutation, bands by post, what the count can tell.
// usage: st looks.tsv [extra_out.tsv]
use std::collections::*;
struct R{h:u64} impl R{fn n(&mut self)->u64{self.h^=self.h<<13;self.h^=self.h>>7;self.h^=self.h<<17;self.h} fn f(&mut self)->f64{(self.n()>>11) as f64/(1u64<<53) as f64} fn u(&mut self,k:usize)->usize{(self.f()*k as f64) as usize}}
type Row=(String,Vec<(i32,[u8;4])>);
fn main(){let a:Vec<String>=std::env::args().collect();let mut m:BTreeMap<(String,String,String),Vec<(i32,[u8;4])>>=BTreeMap::new();
 for (k,f) in a[1..].iter().enumerate(){let t=std::fs::read_to_string(f).unwrap();let mut l=t.lines();let h:Vec<&str>=l.next().unwrap().split('\t').collect();let c=|n:&str|h.iter().position(|x|*x==n).unwrap();
  let (io,ih,iw,ish,isw)=(c("off"),c("hour"),c("win"),c("sec_hour"),c("sec_win"));
  for r in l{let v:Vec<&str>=r.split('\t').collect();if v[0]!="open"||v.len()<=isw{continue} let g=|i:usize|v[i].parse::<u8>().ok();
   if let (Some(p),Some(q),Some(s),Some(w))=(g(ih),g(iw),g(ish),g(isw)){m.entry((format!("{}",v[1]),v[2].into(),format!("{}{}",v[3],if k>9{"x"}else{""}))).or_default().push((v[io].parse().unwrap(),[p,q,s,w]));}}}
 let rows:Vec<Row>=m.into_iter().map(|(k,v)|(k.0,v)).filter(|r|r.1.iter().any(|x|x.0==0)).collect();
 let mut rg=R{h:88172645463325252};
 for (k,n) in ["hour","wide","sec_hour","sec_wide"].iter().enumerate(){
  let tot=|rs:&[&Row]|{let (mut d,mut dn,mut o,mut on)=(0.,0.,0.,0.);for r in rs{for x in &r.1{if x.0==0{d+=x.1[k] as f64;dn+=1.}else{o+=x.1[k] as f64;on+=1.}}}(d,dn,o,on)};
  let all:Vec<&Row>=rows.iter().collect();let (d,dn,o,on)=tot(&all);
  let (mut e,mut dp,mut np)=(0.,0.,0);for r in &rows{let ot:Vec<f64>=r.1.iter().filter(|x|x.0!=0).map(|x|x.1[k] as f64).collect();if ot.is_empty(){continue}np+=1;e+=ot.iter().sum::<f64>()/ot.len() as f64;dp+=r.1.iter().find(|x|x.0==0).unwrap().1[k] as f64;}
  let it=100_000;let mut ge=0;for _ in 0..it{let mut s=0.;for r in &rows{if r.1.len()<2{continue}s+=r.1[rg.u(r.1.len())].1[k] as f64}if s>=dp{ge+=1}}
  let mut by:BTreeMap<&str,Vec<&Row>>=BTreeMap::new();for r in &rows{by.entry(&r.0).or_default().push(r)}let g:Vec<_>=by.values().collect();
  let (mut df,mut ra)=(vec![],vec![]);for _ in 0..20_000{let mut s:Vec<&Row>=vec![];for _ in 0..g.len(){s.extend(g[rg.u(g.len())].iter())}let (a,b,c,e)=tot(&s);if b==0.||e==0.{continue}df.push(100.*(a/b-c/e));ra.push(if c==0.{if a==0.{1.}else{99.}}else{(a/b)/(c/e)})}
  df.sort_by(|a,b|a.total_cmp(b));ra.sort_by(|a,b|a.total_cmp(b));let q=|v:&Vec<f64>,p:f64|v[((v.len()-1) as f64*p) as usize];
  println!("{n}\trows {} posts {}\tday {d}/{dn} {:.2}\tother {o}/{on} {:.2}\tratio {:.2}\tdiff [{:.1} {:.1}]\tratio band [{:.2} {:.2}] share>=2 {:.2}\tpaired: rows {np} day {dp} expected {:.2}, chance of >= {:.3}",rows.len(),g.len(),100.*d/dn,100.*o/on,(d/dn)/(o/on),q(&df,0.025),q(&df,0.975),q(&ra,0.025),q(&ra,0.975),ra.iter().filter(|x|**x>=2.).count() as f64/ra.len() as f64,e,ge as f64/it as f64);
  // independent looks: base rate = pooled other; the true ratio r; the observed ratio seen in 200000 draws
  if k<2{for r in [1.,1.5,2.,3.]{let p=o/on;let (mut a2,mut le)=(0,0);let ob=(d/dn)/(o/on);let it=40_000;for _ in 0..it{let mut x=0;let mut y=0;for _ in 0..dn as usize{if rg.f()<p*r{x+=1}}for _ in 0..on as usize{if rg.f()<p{y+=1}}let z=if y==0{99.}else{(x as f64/dn)/(y as f64/on)};if z>=2.{a2+=1}if z<=ob+1e-9{le+=1}}println!("  true ratio {r}: expected day hits {:.1}; observed >= 2 in {:.0} %; observed <= {ob:.2} in {:.0} %",p*r*dn,100.*a2 as f64/it as f64,100.*le as f64/it as f64)}}
 }}
