// verifier's own reader, TK-1125 H-561. No code of alpha / alpha-look is linked.
use std::collections::*; use std::fs; use std::io::Write; use std::sync::atomic::*;
extern "C" { fn ZSTD_decompress(d:*mut u8,dl:usize,s:*const u8,sl:usize)->usize; }
const DAY:i64=86_400_000; const D0:i64=20_727; const D1:i64=20_805;
const TAPE:&str="/data/p42-tk599/tick-store";
fn unz(s:&[u8],n:usize)->Vec<u8>{let mut v=vec![0u8;n];let r=unsafe{ZSTD_decompress(v.as_mut_ptr(),n,s.as_ptr(),s.len())};assert!(r==n,"zstd");v}
fn vi(b:&[u8],i:&mut usize)->u64{let(mut v,mut s)=(0u64,0);loop{let x=b[*i];*i+=1;v|=((x&127)as u64)<<s;if x<128{return v}s+=7}}
fn date(d:i64)->String{let z=d+719468;let era=z.div_euclid(146097);let doe=z.rem_euclid(146097);let yoe=(doe-doe/1460+doe/36524-doe/146096)/365;let doy=doe-(365*yoe+yoe/4-yoe/100);let mp=(5*doy+2)/153;let dd=doy-(153*mp+2)/5+1;let m=if mp<10{mp+3}else{mp-9};let y=yoe+era*400+if m<=2{1}else{0};format!("{y:04}-{m:02}-{dd:02}")}
#[derive(Default)] pub struct T{t:Vec<i64>,p:Vec<i64>,sell:Vec<bool>,u:Vec<f64>}
fn tape(c:&str,d:i64)->Option<T>{let b=fs::read(format!("{TAPE}/{c}/{c}-{}.tk",date(d))).ok()?;
 let g=|o:usize|u32::from_le_bytes(b[o..o+4].try_into().unwrap()) as usize;
 let(n,ra,ca,qd,rq,cq)=(g(28),g(64),g(68),g(76),g(88),g(92));let st=u64::from_le_bytes(b[80..88].try_into().unwrap());
 if &b[..4]!=b"TK42"||b.len()!=96+ca+cq{eprintln!("refused {c} {d}");return None}
 let a=unz(&b[96..96+ca],ra);let q=unz(&b[96+ca..],rq);
 let mut px=i64::from_le_bytes(a[..8].try_into().unwrap());let gr=i64::from_le_bytes(a[8..16].try_into().unwrap());
 let(mut i,mut j,mut off)=(16,0,0i64);let mut o=T::default();let sc=10f64.powi(qd as i32);
 for _ in 0..n{let z=vi(&a,&mut i);px+=((z>>1)as i64^-((z&1)as i64))*gr;let w=vi(&a,&mut i);off+=(w>>1)as i64;let k=vi(&q,&mut j);
  o.t.push(d*DAY+off);o.p.push(px);o.sell.push(w&1==1);o.u.push(px as f64/1e8*((k*st)as f64/sc));}
 Some(o)}
const OPEN:[i64;14]=[1,2,3,5,6,8,10,11,12,17,21,23,26,27];
fn open(d:i64)->bool{(D0..=D1).contains(&d)&&OPEN.contains(&((d-D0)/3+1))}
fn marks(c:&str)->Vec<(i64,f64,f64)>{let mut b:BTreeMap<i64,(i64,i64)>=BTreeMap::new();for d in["/dev/shm/tk1125-mark","/dev/shm/tk1125-mev-mark"]{if let Ok(v)=fs::read(format!("{d}/{c}.mk")){for r in v.chunks_exact(24){let g=|a:usize|i64::from_le_bytes(r[a..a+8].try_into().unwrap());b.entry(g(0)).or_insert((g(8),g(16)));}}}b.into_iter().map(|(t,(m,x))|(t,m as f64,x as f64)).collect()}
struct Day{t:Vec<i64>,p:Vec<i64>}
impl Day{fn at(&self,x:i64)->usize{self.t.partition_point(|&y|y<x)}}
// step of a day's prints: the coarsest of 1/2/5 x 10^k that 80 % of them are multiples of
fn step(p:&[i64])->i64{if p.is_empty(){return 0}let mut best=0;let mut k=1i64;while k<=p[0]/10{for m in[1,2,5]{let q=k*m;if q<=p[0]/10&&p.iter().filter(|&&x|x%q==0).count()*5>=p.len()*4{best=q}}k*=10}best}
fn coin(c:&str)->String{let mk=marks(c);let mut o=String::new();let mut days:BTreeMap<i64,Option<Day>>=BTreeMap::new();let mut st:BTreeMap<i64,i64>=BTreeMap::new();
 for w in mk.windows(2){let(p,x)=(w[0],w[1]);let mv=(x.1/p.1-1.)*100.;if mv.abs()<1.||x.0-p.0>1500{continue}let s=x.0;let d=s.div_euclid(DAY);if !open(d){continue}
  let cap=(mv.abs()-3.).abs()<0.005;if (x.1/x.2-1.).abs()>0.15&&!cap{continue}
  let wy=if mv>0.{1.}else{-1.};
  days.retain(|&k,_|k>=d-1);
  for e in[d-1,d,d+1]{if open(e)&&!days.contains_key(&e)&&(e==d||(e==d+1&&s+61_000>=(d+1)*DAY)||(e==d-1)){days.insert(e,tape(c,e).map(|t|Day{t:t.t,p:t.p}));}}
  let mut t:Vec<i64>=vec![];let mut pr:Vec<f64>=vec![];for e in[d-1,d,d+1]{if let Some(Some(y))=days.get(&e){let(a,b)=(y.at(s-75_000),y.at(s+60_001));for i in a..b{t.push(y.t[i]);pr.push(y.p[i]as f64/1e8)}}}
  let sp=*st.entry(d).or_insert_with(||{let f=|e:i64|days.get(&e).and_then(|x|x.as_ref()).map_or(0,|y|step(&y.p));let b=f(d-1);if b>0{b}else{f(d)}})as f64/1e8;
  let ix=|x:i64|t.partition_point(|&y|y<=x);let last=|x:i64|{let i=ix(x);if i>0{pr[i-1]}else{f64::NAN}};
  let best=|a:i64,b:i64,w:f64|->Option<(i64,f64)>{let(i,j)=(ix(a-1),ix(b));let mut o:Option<(i64,f64)>=None;for k in i..j{if o.map_or(true,|q|w*pr[k]>w*q.1){o=Some((t[k],pr[k]))}}o};
  let Some(far)=best(s-60_000,s+200,wy)else{continue};let snd=last(s+200);let sv=|l:i64|if ix(s-l)==ix(s+200){f64::NAN}else{wy*(snd/last(s-l)-1.)*100.};
  let push={let r=last(s-1);best(s,s+200,wy).map_or(0.,|q|(wy*(q.1-r)).max(0.))};
  let aft=|ms:i64|best(s+347,s+ms,wy).map_or(-1.,|q|wy*(q.1-far.1)/far.1*100.);
  // the furthest print passed within a window by what; and how far the price came back before the pass (or in the window)
  let(b10,b60)=(aft(10_000),aft(60_000));
  let fin=wy*(last(s+60_000)/snd-1.)*100.; // the way of the next 60 s from + 200 ms
  let vol={let(i,j)=(ix(s-60_000),ix(s+200));let mut v=0.;let mut q=s-60_000;let mut a=last(q);let _=(i,j);while q<s-3000{q+=1000;let b=last(q);if a.is_finite()&&b.is_finite(){v+=(b/a-1.).abs()}a=b}v*100.};
  o+=&format!("{c}\t{s}\t{wy}\t{mv:.4}\t{:.6}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{}\t{fin:.5}\t{vol:.4}\n",sp/snd*100.,sv(1250),sv(750),sv(1750),wy*(far.1-snd)/snd*100.,wy*(snd/last(s-60_000)-1.)*100.,b10,b60,push/far.1*100.,aft(30_000),(s+200-far.0)as f64/1000.);
 }o}
fn main(){let mut cs:BTreeSet<String>=BTreeSet::new();for d in["/dev/shm/tk1125-mark","/dev/shm/tk1125-mev-mark"]{for e in fs::read_dir(d).unwrap(){let n=e.unwrap().file_name().into_string().unwrap();if let Some(c)=n.strip_suffix(".mk"){if c!="LYNUSDT"{cs.insert(c.into());}}}}
 let cs:Vec<String>=cs.into_iter().collect();let nx=AtomicUsize::new(0);let out=std::sync::Mutex::new(vec![]);
 std::thread::scope(|z|{for _ in 0..3{z.spawn(||loop{let i=nx.fetch_add(1,Ordering::Relaxed);if i>=cs.len(){return}let r=coin(&cs[i]);out.lock().unwrap().push((i,r));});}});
 let mut o=out.into_inner().unwrap();o.sort();let mut f=fs::File::create("rows561b.tsv").unwrap();f.write_all(b"coin\ts\tw\tstep\ttick\tS\tS750\tS1750\tgap\tf60\tb10\tb60\tpush\tb30\tage\tfin\tvol\n").unwrap();for(_,r)in o{f.write_all(r.as_bytes()).unwrap()}}
