// open half only: lots against the wave by today's weight of our futures in the index
use std::collections::{BTreeMap,HashMap};
struct Rng(u64);impl Rng{fn n(&mut self)->u64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0}}
fn band(v:&[(String,f64,f64)],r:&mut Rng,o:f64)->(f64,f64){let mut m:BTreeMap<&str,(f64,f64)>=BTreeMap::new();for (k,x,_) in v{let e=m.entry(k).or_insert((0.,0.));e.0+=x-o;e.1+=1.}let c:Vec<_>=m.values().cloned().collect();let mut b=vec![];for _ in 0..4000{let(mut s,mut n)=(0.,0.);for _ in 0..c.len(){let e=c[(r.n()%c.len() as u64) as usize];s+=e.0;n+=e.1}b.push(s/n)}b.sort_by(|a,b|a.partial_cmp(b).unwrap());(b[100],b[3899])}
fn main(){let a:Vec<String>=std::env::args().collect();let mut w:HashMap<String,f64>=HashMap::new();
 for l in std::fs::read_to_string(&a[2]).unwrap().lines().skip(1){let f:Vec<&str>=l.split('\t').collect();if let Ok(x)=f[1].parse::<f64>(){w.insert(f[0].into(),x);}}
 let mut g:BTreeMap<(u8,&str,&str),Vec<(String,String,f64,f64,i64)>>=BTreeMap::new();let t=std::fs::read_to_string(&a[1]).unwrap();
 for l in t.lines().skip(1){let f:Vec<&str>=l.split('\t').collect();if f[1]!="0"{continue}let(Ok(p),Ok(z))=(f[8].parse::<f64>(),f[9].parse::<f64>()) else{continue};if p.is_nan()||z.is_nan(){continue}
  let k=match w.get(f[2]){None=>"unknown",Some(x) if *x==0.=>"0",Some(x) if *x<0.25=>"0-0.25",_=>"0.25+"};let d=f[3].parse::<i64>().unwrap()/86_400_000-20727;let ru:u8=f[0].parse().unwrap();let st=if f[10]=="1"{"fine"}else{"rest"};
  for s in ["all",st]{g.entry((ru,k,s)).or_default().push((format!("{:03}",d/3),format!("{}{}",f[2],d),p,z,d));}}
 let mut r=Rng(88172645463325252);
 for ((ru,k,s),v) in &g{if *ru==2&&*s!="all"{continue}let fee=if *ru==1{0.07}else{0.};let n=v.len() as f64;let m=v.iter().map(|x|x.2).sum::<f64>()/n-fee;let q=v.iter().map(|x|x.2-x.3).sum::<f64>()/n;
  let b1:Vec<_>=v.iter().map(|x|(x.0.clone(),x.2,0.)).collect();let b2:Vec<_>=v.iter().map(|x|(x.1.clone(),x.2,0.)).collect();let(l1,h1)=band(&b1,&mut r,fee);let(l2,h2)=band(&b2,&mut r,fee);
  let z1:Vec<_>=v.iter().map(|x|(x.0.clone(),x.2-x.3,0.)).collect();let(l3,h3)=band(&z1,&mut r,0.);
  let mut c:Vec<&str>=v.iter().map(|x|x.1.trim_end_matches(char::is_numeric)).collect();c.sort();c.dedup();
  println!("rule {ru} weight {k:8} {s:4} n {:5} coins {:3} mean {m:+.3} blocks [{l1:+.3};{h1:+.3}] coin-days [{l2:+.3};{h2:+.3}] less zero {q:+.3} [{l3:+.3};{h3:+.3}]",v.len(),c.len());}
}
