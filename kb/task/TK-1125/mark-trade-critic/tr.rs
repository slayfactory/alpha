// open half, rule 1, no cell of the page is run: geometry known at the way in, arrival stamps, daily $, power
use std::collections::{BTreeMap,HashMap,HashSet};
#[derive(Clone)] struct L{coin:String,ms:i64,way:f64,inn:f64,out:f64,lot:f64,fine:bool,push:f64,src:String,book:f64,row:f64,pr:f64,dist:f64,w:f64}
struct R(u64);impl R{fn n(&mut self)->u64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0}}
fn mean(v:&[f64])->f64{v.iter().sum::<f64>()/v.len() as f64}
fn sd(v:&[f64])->f64{let m=mean(v);(v.iter().map(|x|(x-m)*(x-m)).sum::<f64>()/v.len() as f64).sqrt()}
fn q(v:&[f64],p:f64)->f64{let mut a:Vec<f64>=v.iter().cloned().filter(|x|!x.is_nan()).collect();if a.is_empty(){return f64::NAN}a.sort_by(|x,y|x.partial_cmp(y).unwrap());a[((a.len()-1) as f64*p).round() as usize]}
fn day(ms:i64)->i64{ms/86_400_000-20727}
fn boot(v:&[(String,f64,f64)],r:&mut R)->(f64,f64,f64){let mut m:BTreeMap<&str,(f64,f64)>=BTreeMap::new();for (k,x,w) in v{let e=m.entry(k).or_insert((0.,0.));e.0+=x*w;e.1+=w}let c:Vec<_>=m.values().cloned().collect();let mut b=vec![];for _ in 0..4000{let(mut s,mut n)=(0.,0.);for _ in 0..c.len(){let e=c[(r.n()%c.len() as u64) as usize];s+=e.0;n+=e.1}b.push(s/n)}(sd(&b),q(&b,0.025),q(&b,0.975))}
fn say(t:&str,v:&[&L],f:&dyn Fn(&L)->f64,r:&mut R){let x:Vec<f64>=v.iter().map(|l|f(l)).collect();let a:Vec<_>=v.iter().map(|l|(format!("{:03}",day(l.ms)/3),f(l),l.w)).collect();let b:Vec<_>=v.iter().map(|l|(format!("{}{}",l.coin,day(l.ms)),f(l),l.w)).collect();let(s1,l1,h1)=boot(&a,r);let(s2,l2,h2)=boot(&b,r);let w:f64=v.iter().map(|l|l.w).sum();let m=v.iter().map(|l|f(l)*l.w).sum::<f64>()/w;println!("{t}: n {} mean {m:+.3} med {:+.3} sd {:.2} blocks se {s1:.3} [{l1:+.3};{h1:+.3}] coin-days se {s2:.3} [{l2:+.3};{h2:+.3}] sum {:+.0}",v.len(),q(&x,0.5),sd(&x),v.iter().map(|l|f(l)*l.w).sum::<f64>())}
fn main(){let a:Vec<String>=std::env::args().collect();let mut bk:HashMap<(String,i64),Vec<String>>=HashMap::new();
 for l in std::fs::read_to_string(&a[2]).unwrap().lines().skip(1){let f:Vec<String>=l.split('\t').map(|x|x.to_string()).collect();bk.insert((f[0].clone(),f[1].parse().unwrap()),f);}
 let mut v:Vec<L>=vec![];let mut nop=0;let mut miss=0;
 for l in std::fs::read_to_string(&a[1]).unwrap().lines().skip(1){let f:Vec<&str>=l.split('\t').collect();if f[0]!="1"||f[1]!="0"{continue}
  let ms:i64=f[3].parse().unwrap();let p=|i:usize|f[i].parse::<f64>().unwrap_or(f64::NAN);let b=match bk.get(&(f[2].to_string(),ms)){Some(b)=>b,None=>{miss+=1;continue}};let g=|i:usize|b[i].parse::<f64>().unwrap_or(f64::NAN);
  let src=b[4].clone();let w=if src=="Drawn"{4.56}else{1.};
  let x=L{coin:f[2].into(),ms,way:p(5),inn:p(6),out:p(7),lot:p(8),fine:f[10]=="1",push:p(11),src,book:g(6),row:g(11),pr:g(12),dist:g(13),w};if x.lot.is_nan(){nop+=1;continue}v.push(x);}
 println!("lots {} no price {nop} not in book.tsv {miss}",v.len());let mut r=R(88172645463325252);
 for (t,fi) in [("FINE",true),("REST",false)]{let z:Vec<L>=v.iter().filter(|l|l.fine==fi).cloned().map(|mut l|{l.w=1.;l}).collect();let z:Vec<&L>=z.iter().collect();let n=z.len() as f64;
  println!("\n#### {t} by the prints, all lots of the open half");
  let room=|l:&L|-l.inn*l.way;
  let rm:Vec<f64>=z.iter().map(|l|room(l)).collect();let ps:Vec<f64>=z.iter().map(|l|l.push).collect();
  println!("push 10/50/90 {:.2}/{:.2}/{:.2}; room to P0 at the way in 10/50/90 {:.2}/{:.2}/{:.2}; room<=0 {:.1} of 100, <=0.049 {:.1}, <=0.10 {:.1}, <=0.20 {:.1}; room>push {:.1}",q(&ps,0.1),q(&ps,0.5),q(&ps,0.9),q(&rm,0.1),q(&rm,0.5),q(&rm,0.9),100.*rm.iter().filter(|x|**x<=0.).count() as f64/n,100.*rm.iter().filter(|x|**x<=0.049).count() as f64/n,100.*rm.iter().filter(|x|**x<=0.1).count() as f64/n,100.*rm.iter().filter(|x|**x<=0.2).count() as f64/n,100.*z.iter().filter(|l|room(l)>l.push+1e-9).count() as f64/n);
  for k in [0.5,1.,2.]{let mut rr=vec![];let mut net=vec![];let mut risk=vec![];let mut be=vec![];let mut size=vec![];for l in &z{let e=l.push.max(room(l));let rk=e-room(l)+k*e;let rw=room(l);risk.push(rk);rr.push(rw/rk);net.push((rw-0.049)/(rk+0.07));be.push((rk+0.07)/((rk+0.07)+(rw-0.049).max(0.)));size.push((5./((rk+0.07)/100.)).min(500.));}
   let dead=z.iter().zip(risk.iter()).filter(|(l,k)|l.lot< -**k).count() as f64/n*100.;
   println!("  stop {k} push: risk 10/50/90 {:.2}/{:.2}/{:.2} | O1 reward/risk 50 {:.2}, 90 {:.2}, >=1: {:.1} of 100; after fees 50 {:.2}, >=1: {:.1} | wins needed at the middle {:.0} of 100 | size mean {:.0} $, at 500: {:.0} of 100 | at + 10 s past the stop's line {:.1} of 100",q(&risk,0.1),q(&risk,0.5),q(&risk,0.9),q(&rr,0.5),q(&rr,0.9),100.*rr.iter().filter(|x|**x>=1.).count() as f64/n,q(&net,0.5),100.*net.iter().filter(|x|**x>=1.).count() as f64/n,100.*q(&be,0.5),mean(&size),100.*size.iter().filter(|x|**x>=499.99).count() as f64/n,dead);}
  let h=|l:&L|l.lot-0.07; say("  measured form, + 10 s",&z,&h,&mut r);
  let past=|l:&L|l.out*l.way>=0.; let cap=|l:&L|if l.out*l.way>=0.{room(l)-0.049}else{l.lot-0.07};
  println!("  past P0 at + 10 s: {:.0} of 100; their mean beyond P0 {:+.3}; what lies beyond P0, a lot of all: {:.3}",100.*z.iter().filter(|l|past(l)).count() as f64/n,mean(&z.iter().filter(|l|past(l)).map(|l|l.out*l.way).collect::<Vec<_>>()),z.iter().filter(|l|past(l)).map(|l|l.out*l.way).sum::<f64>()/n);
  say("  the same with the gain cut at P0 (seen at + 10 s only)",&z,&cap,&mut r);
  // by room
  for (a,b) in [(-9.,0.1),(0.1,0.3),(0.3,0.6),(0.6,99.)]{let y:Vec<&L>=z.iter().filter(|l|room(l)>a&&room(l)<=b).cloned().collect();say(&format!("    room {a}..{b}"),&y,&h,&mut r);}
  // daily $ of the measured form: every lot 500 $; one lot at a time over all coins
  let mut s=z.clone();s.sort_by_key(|l|l.ms);let mut one=vec![];let mut free=0;let mut same=0;for (i,l) in s.iter().enumerate(){if i>0&&s[i-1].ms/1000==l.ms/1000{same+=1}if l.ms>=free{one.push(*l);free=l.ms+10_000}}
  println!("  one at a time over all coins: {} of {}; second lot in the very same second {}",one.len(),s.len(),same);
  let days:HashSet<i64>=(1..=81i64).map(|d|d-1).filter(|d|[1,2,3,5,6,8,10,11,12,17,21,23,26,27].contains(&(d/3+1))&&*d<79).collect();let mut dl:Vec<i64>=days.into_iter().collect();dl.sort();
  let ser=|y:&Vec<&L>,f:&dyn Fn(&L)->f64|->Vec<f64>{let mut m:HashMap<i64,f64>=HashMap::new();for l in y{*m.entry(day(l.ms)).or_default()+=5.*f(l)}dl.iter().map(|d|*m.get(d).unwrap_or(&0.)).collect()};
  for (nm,y) in [("every lot",&s),("one at a time",&one)]{let d1=ser(y,&h);let d2=ser(y,&cap);println!("  {nm}: days {} lots a day {:.1} $ a day {:.1} sd {:.1} mean/SD {:.2}; cut at P0: {:.1} sd {:.1} mean/SD {:.2}",d1.len(),y.len() as f64/d1.len() as f64,mean(&d1),sd(&d1),mean(&d1)/sd(&d1),mean(&d2),sd(&d2),mean(&d2)/sd(&d2));
   // paired difference of mean/SD by 3-day blocks
   let mut b=vec![];let mut b1=vec![];let nb=dl.len()/3;for _ in 0..4000{let(mut x,mut y2)=(vec![],vec![]);for _ in 0..nb{let k=(r.n()%nb as u64) as usize*3;for j in 0..3{x.push(d1[k+j]);y2.push(d2[k+j]);}}b.push(mean(&x)/sd(&x)-mean(&y2)/sd(&y2));b1.push(mean(&x)/sd(&x));}println!("    mean/SD band {:.2} .. {:.2}; the difference of two ways out {:+.2} [{:+.2};{:+.2}] se {:.2}",q(&b1,0.025),q(&b1,0.975),mean(&d1)/sd(&d1)-mean(&d2)/sd(&d2),q(&b,0.025),q(&b,0.975),sd(&b));
   say(&format!("  {nm}, $ a lot"),y,&|l:&L|5.*(l.lot-0.07),&mut r);}
  // arrival, raw stamps of the recorder
  let y:Vec<&L>=v.iter().filter(|l|l.fine==fi&&!l.pr.is_nan()&&!l.row.is_nan()).collect();let w:f64=y.len() as f64;
  println!("  arrival stamps on {} lots: raw, nothing taken off, both news in by the send of (4 ms before):",y.len());for t in [250.,300.,325.,336.,350.,400.,500.,750.]{let k=|d:f64|100.*y.iter().filter(|l|l.row.max(l.pr)-d*l.dist<=t-4.).count() as f64/w;print!(" +{t:.0}: raw {:.1} half {:.1} whole {:.1} |",k(0.),k(0.5),k(1.));}println!();
  let mx:Vec<f64>=y.iter().map(|l|l.row.max(l.pr)).collect();println!("  raw both in 50/90/95/99: {:.0}/{:.0}/{:.0}/{:.0}",q(&mx,0.5),q(&mx,0.9),q(&mx,0.95),q(&mx,0.99));
  // late lots: are they the good ones
  let e:Vec<&L>=y.iter().filter(|l|l.row.max(l.pr)<=346.).cloned().collect();let g:Vec<&L>=y.iter().filter(|l|l.row.max(l.pr)>346.).cloned().collect();let e2:Vec<L>=e.iter().map(|l|{let mut x=(*l).clone();x.w=1.;x}).collect();let g2:Vec<L>=g.iter().map(|l|{let mut x=(*l).clone();x.w=1.;x}).collect();say("  in by +346 raw",&e2.iter().collect::<Vec<_>>(),&h,&mut r);say("  later",&g2.iter().collect::<Vec<_>>(),&h,&mut r);
  // books missing
  let mut c:HashMap<&str,HashSet<(String,i64)>>=HashMap::new();for l in &z{c.entry(&l.src).or_default().insert((l.coin.clone(),l.ms/3_600_000));}for (k,x) in &c{println!("  books {k}: coin-hours {} lots {}",x.len(),z.iter().filter(|l|l.src==*k).count());}
  let bkd:Vec<&L>=v.iter().filter(|l|l.fine==fi&&!l.book.is_nan()).collect();say("  by the book, weighted",&bkd,&|l:&L|l.book-0.07,&mut r);let u:Vec<f64>=bkd.iter().map(|l|l.w).collect();println!("  effective lots {:.0} of {}",u.iter().sum::<f64>().powi(2)/u.iter().map(|x|x*x).sum::<f64>(),bkd.len());
 }}
