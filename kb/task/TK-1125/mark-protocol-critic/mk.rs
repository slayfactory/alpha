use std::collections::{BTreeMap,HashMap,HashSet};
#[derive(Clone)] struct L{h:u8,coin:String,ms:i64,row:f64,way:i8,lot:f64,zero:f64,fine:bool,push:f64}
struct Rng(u64);
impl Rng{fn n(&mut self)->u64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0} fn k(&mut self,n:usize)->usize{(self.n()%(n as u64)) as usize}}
fn mean(x:&[f64])->f64{if x.is_empty(){f64::NAN}else{x.iter().sum::<f64>()/x.len() as f64}}
fn q(v:&mut Vec<f64>,p:f64)->f64{v.sort_by(|a,b|a.partial_cmp(b).unwrap());v[((v.len()-1) as f64*p).round() as usize]}
const D0:i64=20727; // 1 Oct 2026
fn day(ms:i64)->i64{ms/86_400_000-D0}
fn block(ms:i64)->i64{day(ms)/3+1}
fn hour(ms:i64)->i64{ms/3_600_000}
fn hn(h:i64)->String{let d=h/24-D0; let (m,dd)= if d<31{("Oct",d+1)}else if d<61{("Nov",d-30)}else{("Dec",d-60)}; format!("{} {} {:02}h",dd,m,h%24)}
// bootstrap by cluster key: returns (se, lo, hi, share<=0)
fn boot(v:&[(String,f64)],r:&mut Rng)->(f64,f64,f64,f64){
 let mut m:BTreeMap<&str,(f64,f64)>=BTreeMap::new(); for (k,x) in v{let e=m.entry(k).or_insert((0.,0.));e.0+=x;e.1+=1.;}
 let c:Vec<(f64,f64)>=m.values().cloned().collect(); let mut o=vec![];
 for _ in 0..4000{let(mut s,mut n)=(0.,0.);for _ in 0..c.len(){let e=c[r.k(c.len())];s+=e.0;n+=e.1;} o.push(s/n);}
 let mu=mean(&o);let se=(o.iter().map(|x|(x-mu)*(x-mu)).sum::<f64>()/o.len() as f64).sqrt();
 let neg=o.iter().filter(|x|**x<=0.).count() as f64/o.len() as f64;
 (se,q(&mut o,0.025),q(&mut o,0.975),neg)}
fn line(t:&str,v:&[&L],f:&dyn Fn(&L)->f64,r:&mut Rng){
 if v.is_empty(){println!("{t}: none");return}
 let x:Vec<f64>=v.iter().map(|l|f(l)).collect();
 let b:Vec<(String,f64)>=v.iter().map(|l|(format!("{:03}",block(l.ms)),f(l))).collect();
 let c:Vec<(String,f64)>=v.iter().map(|l|(format!("{}{}",l.coin,day(l.ms)),f(l))).collect();
 let h:Vec<(String,f64)>=v.iter().map(|l|(format!("{}",hour(l.ms)),f(l))).collect();
 let (sb,lb,hb,nb)=boot(&b,r);let(sc,lc,hc,_)=boot(&c,r);let(sh,lh,hh,_)=boot(&h,r);
 let sd={let m=mean(&x);(x.iter().map(|a|(a-m)*(a-m)).sum::<f64>()/x.len() as f64).sqrt()};
 let mut xs=x.clone();let md=q(&mut xs,0.5);
 let mut bm:BTreeMap<i64,Vec<f64>>=BTreeMap::new();for l in v{bm.entry(block(l.ms)).or_default().push(f(l));}
 let up=bm.values().filter(|a|mean(a)>0.).count();
 println!("{t}: n {} mean {:+.3} med {:+.3} sd {:.2} | naive se {:.3} | block se {:.3} [{:+.3};{:+.3}] neg {:.4} | coinday se {:.3} [{:+.3};{:+.3}] | hour se {:.3} [{:+.3};{:+.3}] | blocks up {}/{} | sum {:+.0}",x.len(),mean(&x),md,sd,sd/(x.len() as f64).sqrt(),sb,lb,hb,nb,sc,lc,hc,sh,lh,hh,up,bm.len(),x.iter().sum::<f64>());
}
fn main(){
 let t=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
 let mut a:Vec<L>=vec![];let mut skip=0;
 for s in t.lines().skip(1){let f:Vec<&str>=s.split('\t').collect(); if f[0]!="1"{continue}
  let lot:f64=match f[8].parse(){Ok(x)=>x,_=>{skip+=1;continue}}; if lot.is_nan(){skip+=1;continue}
  a.push(L{h:f[1].parse().unwrap(),coin:f[2].into(),ms:f[3].parse().unwrap(),row:f[4].parse().unwrap(),way:f[5].parse::<f64>().unwrap() as i8,lot,zero:f[9].parse().unwrap_or(f64::NAN),fine:f[10]=="1",push:f[11].parse().unwrap()});}
 println!("lots {} skipped without price {}",a.len(),skip);
 let mut r=Rng(88172645463325252);
 let lot=|l:&L|l.lot; let les=|l:&L|l.lot-l.zero;
 let bad=|l:&L|{let h=hour(l.ms);h==(D0+64)*24+22};
 for h in 0..2u8{ let nm=["OPEN","CLOSED"][h as usize]; println!("\n#### {nm}");
  let v:Vec<&L>=a.iter().filter(|l|l.h==h).collect();
  let f:Vec<&L>=v.iter().filter(|l|l.fine).cloned().collect(); let w:Vec<&L>=v.iter().filter(|l|!l.fine).cloned().collect();
  line("all",&v,&lot,&mut r);line("fine",&f,&lot,&mut r);line("rest",&w,&lot,&mut r);line("fine less zero",&f,&les,&mut r);line("rest less zero",&w,&les,&mut r);
  // coins
  for (t,g) in [("fine",&f),("rest",&w)]{let mut m:HashMap<&str,(f64,f64)>=HashMap::new();for l in g.iter(){let e=m.entry(&l.coin).or_insert((0.,0.));e.0+=l.lot;e.1+=1.;}
   let mut k:Vec<_>=m.into_iter().collect();k.sort_by(|x,y|y.1.0.partial_cmp(&x.1.0).unwrap());let up=k.iter().filter(|x|x.1.0>0.).count();
   println!("  {t}: coins {} up {} top {:?} worst {:?}",k.len(),up,&k[..3],&k[k.len()-3..]);
   let big=k[0].0.to_string();let z:Vec<&L>=g.iter().filter(|l|l.coin!=big).cloned().collect();line(&format!("  {t} without {big}"),&z,&lot,&mut r);
   let mut dm:HashMap<i64,f64>=HashMap::new();for l in g.iter(){*dm.entry(day(l.ms)).or_default()+=l.lot;} let bd=*dm.iter().max_by(|x,y|x.1.partial_cmp(y.1).unwrap()).unwrap().0;
   let z:Vec<&L>=g.iter().filter(|l|day(l.ms)!=bd).cloned().collect();line(&format!("  {t} without best day {}",hn((bd+D0)*24)),&z,&lot,&mut r);
   let mut cd:BTreeMap<String,Vec<f64>>=BTreeMap::new();for l in g.iter(){cd.entry(format!("{}|{}",l.coin,day(l.ms))).or_default().push(l.lot);}
   let vv:Vec<f64>=cd.values().map(|x|mean(x)).collect();let s=(vv.iter().map(|x|(x-mean(&vv)).powi(2)).sum::<f64>()/vv.len() as f64).sqrt()/(vv.len() as f64).sqrt();println!("  {t}: one vote a coin-day {:+.3} se {:.3} n {}",mean(&vv),s,vv.len());}
  // hours
  let mut hm:HashMap<i64,(f64,usize,HashSet<&str>,usize,f64)>=HashMap::new();
  for l in &v{let e=hm.entry(hour(l.ms)).or_insert((0.,0,HashSet::new(),0,0.));e.0+=l.lot;e.1+=1;e.2.insert(&l.coin);if l.fine{e.3+=1;e.4+=l.lot}}
  let mut k:Vec<_>=hm.iter().collect();k.sort_by(|x,y|x.1.0.partial_cmp(&y.1.0).unwrap());
  println!("  hours with lots {}; worst five and best three by sum:",k.len());
  for x in k.iter().take(5).chain(k.iter().rev().take(3)){println!("    {}: sum {:+.0} lots {} coins {} fine {} ({:+.0})",hn(*x.0),x.1.0,x.1.1,x.1.2.len(),x.1.3,x.1.4);}
  k.sort_by(|x,y|y.1.1.cmp(&x.1.1)); println!("  most lots in an hour:");for x in k.iter().take(5){println!("    {}: lots {} coins {} sum {:+.0}",hn(*x.0),x.1.1,x.1.2.len(),x.1.0);}
  if h==1{let z:Vec<&L>=v.iter().filter(|l|bad(l)).cloned().collect();
   println!("  the hour: lots {} fine {} buys {}",z.len(),z.iter().filter(|l|l.fine).count(),z.iter().filter(|l|l.way>0).count());
   let mut mm:BTreeMap<i64,(usize,f64)>=BTreeMap::new();for l in &z{let e=mm.entry(l.ms/60000%60).or_insert((0,0.));e.0+=1;e.1+=l.lot;}
   let mut mk:Vec<_>=mm.into_iter().collect();mk.sort_by(|a,b|a.1.1.partial_cmp(&b.1.1).unwrap());println!("  its worst minutes {:?}",&mk[..mk.len().min(8)]);
   println!("  DIAGNOSIS ONLY, without the hour:");for (t,g) in [("all",&v),("fine",&f),("rest",&w)]{let z:Vec<&L>=g.iter().filter(|l|!bad(l)).cloned().collect();line(&format!("  {t} without the hour"),&z,&lot,&mut r);}}
  // the label dealt among coins (coins with lots): difference fine-rest
  let mut m:HashMap<&str,(f64,f64,f64,f64)>=HashMap::new();for l in &v{let e=m.entry(&l.coin).or_insert((0.,0.,0.,0.));if l.fine{e.0+=l.lot;e.1+=1.}else{e.2+=l.lot;e.3+=1.}}
  let real=mean(&f.iter().map(|l|l.lot).collect::<Vec<_>>())-mean(&w.iter().map(|l|l.lot).collect::<Vec<_>>());
  let ks:Vec<(f64,f64,f64,f64)>=m.values().cloned().collect();
  // deal: shuffle coins, take coins until n lots of fine reached
  let nf=f.len() as f64;let tot:(f64,f64)=(v.iter().map(|l|l.lot).sum(),v.len() as f64);let mut hit=0;let mut hi2=0;let fm=mean(&f.iter().map(|l|l.lot).collect::<Vec<_>>());let mut ds=vec![];
  for _ in 0..10000{let mut i:Vec<usize>=(0..ks.len()).collect();for j in (1..i.len()).rev(){let p=r.k(j+1);i.swap(j,p);}let(mut s,mut n)=(0.,0.);for j in i{let e=ks[j];s+=e.0+e.2;n+=e.1+e.3;if n>=nf{break}}let d=s/n-(tot.0-s)/(tot.1-n);ds.push(d);if d>=real{hit+=1}if s/n>=fm{hi2+=1}}
  println!("  fine - rest {:+.3}; label dealt among {} coins: as large {}/10000, group mean as large {}/10000, spread of a dealt gap {:.3}",real,ks.len(),hit,hi2,{let mu=mean(&ds);(ds.iter().map(|x|(x-mu)*(x-mu)).sum::<f64>()/ds.len() as f64).sqrt()});
  // block bootstrap of the difference
  let mut bm:BTreeMap<i64,(f64,f64,f64,f64)>=BTreeMap::new();for l in &v{let e=bm.entry(block(l.ms)).or_insert((0.,0.,0.,0.));if l.fine{e.0+=l.lot;e.1+=1.}else{e.2+=l.lot;e.3+=1.}}
  let bs:Vec<_>=bm.values().cloned().collect();let mut o=vec![];for _ in 0..4000{let mut e=(0.,0.,0.,0.);for _ in 0..bs.len(){let x=bs[r.k(bs.len())];e.0+=x.0;e.1+=x.1;e.2+=x.2;e.3+=x.3;}o.push(e.0/e.1-e.2/e.3);}
  println!("  the difference by blocks [{:+.3};{:+.3}]; fine above rest in {} of {} blocks",q(&mut o,0.025),q(&mut o,0.975),bs.iter().filter(|e|e.0/e.1>e.2/e.3).count(),bs.len());
  // what 13 blocks of the open half would have promised
  if h==0{let mut o=vec![];for _ in 0..4000{let(mut s,mut n)=(0.,0.);for _ in 0..13{let x=bs[r.k(bs.len())];s+=x.0+x.2;n+=x.1+x.3;}o.push(s/n);}let mu=mean(&o);let se=(o.iter().map(|x|(x-mu)*(x-mu)).sum::<f64>()/o.len() as f64).sqrt();println!("  13 blocks drawn from the open half: se {:.3}, sees {:.3} (2.8 se)",se,2.8*se);
   // the crowd, known at the stamp: other coins that passed in the last 60 s; open half only
   let mut s:Vec<&L>=v.clone();s.sort_by_key(|l|l.ms);let mut g:[Vec<&L>;4]=Default::default();
   for i in 0..s.len(){let mut c:HashSet<&str>=HashSet::new();let mut j=i;while j>0&&s[j-1].ms>=s[i].ms-60000{j-=1;if s[j].ms<s[i].ms&&s[j].coin!=s[i].coin{c.insert(&s[j].coin);}}
    let k=match c.len(){0=>0,1..=4=>1,5..=9=>2,_=>3};g[k].push(s[i]);}
   for (t,x) in ["0","1-4","5-9","10+"].iter().zip(g.iter()){line(&format!("  other coins with a lot in the last 60 s {t}"),x,&lot,&mut r);}
  }
 }
 let _=(a[0].row,a[0].push);
}
