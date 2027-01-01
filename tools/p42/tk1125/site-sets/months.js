// Glue: TK-1125, the stick page says one number per month (В-392, В-393): in both positions of «месяцы» a month chosen = that month's
// rows under «все месяцы», and the side panel = the table. Then a random mix of the money settings: the page's counting (wasm) =
// the native binary's (`sitecount-cli`) on the same feed, row by row, and the table's $ and trades = its rows. Sofia has Chrome;
// nothing is written to srv. Then every control of the counting is CLICKED, one after another (a link cannot see a dead button):
// after each the link, the control and the table have changed, and every row (все, лонг, шорт) = the native binary's.
// usage (Sofia): node months.js <page, e.g. next.html> <sitecount-cli> [wk-v4 ...]     SHOTS=1 also writes screenshots
const {chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const fs=require('fs'),zlib=require('zlib'),os=require('os'),path=require('path'),{execFileSync}=require('child_process');
const BASE='http://5.231.25.224:8090/',U=BASE+(process.argv[2]||'next.html'),CLI=process.argv[3],BOOKS=process.argv.length>4?process.argv.slice(4):['wk-v4','wk-v1'];
const MF=['','','Февраль','Март','Апрель','Май','Июнь','Июль','Август','Сентябрь','Октябрь','Ноябрь','Декабрь','Январь'];
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']}),errors=[];let seen=0,bad=0,mix=0,mixBad=0,slowest=0,clicks=0,clickBad=0;
  const p=await(await br.newContext({viewport:{width:1600,height:900},colorScheme:'dark'})).newPage();
  p.on('pageerror',e=>errors.push(e.message));p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url())});
  const wait=ms=>p.waitForTimeout(ms);
  const rows=()=>p.evaluate(()=>{const o={};let k='';for(const r of[...document.querySelector('#mt').rows].slice(1)){const c=[...r.cells].map(x=>x.textContent);if(c[0])k=c[0];(o[k]??=[]).push(c.slice(1).join(' | '))}return o});
  const side=()=>p.evaluate(()=>{const o={};let k='';for(const e of document.querySelector('#stats').children){if(e.tagName==='DT')k=e.textContent;else if(e.tagName==='DD'&&k)(o[k]??=[]).push(e.textContent)}return o});
  /* the months the picker offers: 2 = February 2026 ... 13 = January 2027 */
  const months=()=>p.evaluate(()=>[...document.querySelector('#month').options].map(o=>+o.value).filter(v=>v));
  await p.goto(U+'#equity',{waitUntil:'load'});await wait(5000);
  for(const book of BOOKS){
    await p.selectOption('#book',book);await wait(3000);
    for(const mode of['m','a'])for(const money of['p','c','f']){
      await p.click(`#money button[data-v="${money}"]`);await p.click(`#mode button[data-v="${mode}"]`);await p.selectOption('#month','0');await wait(300);
      const all=await rows(),keys=Object.keys(all),ms=await months();
      if(keys.at(-1)!=='Весь период'||keys.length!==ms.length+1){bad++;console.log(book,mode,money,'table order',keys.join(','))}
      for(const m of ms){
        await p.selectOption('#month',''+m);await wait(150);const one=await rows(),s=await side(),a=JSON.stringify(all[MF[m]]),b=JSON.stringify(one[MF[m]]);seen++;
        const t=all[MF[m]][0].split(' | '),same=Object.keys(one).length===1&&a===b&&s['Просадка'][0]===t[1]&&s['Просадка'][1]===t[2]&&s['Риск / ревард'][0]===t[3]&&s['Итог'][0]===t[4]&&(t[4].startsWith('депозит')||s['Итог'][1]===t[5]);
        if(!same){bad++;console.log(book,mode,money,MF[m],'\n  all  ',(a||'').slice(0,260),'\n  month',(b||'').slice(0,260),'\n  side ',JSON.stringify([s['Просадка'],s['Риск / ревард'],s['Итог']]))}
      }
      if(process.env.SHOTS&&money==='p'){await p.selectOption('#month','12');await wait(300);await p.screenshot({path:`${book}-${mode}-december.png`});await p.selectOption('#month','0');await wait(300);await p.screenshot({path:`${book}-${mode}-all.png`});await p.click('#n-deals');await wait(1500);await p.screenshot({path:`${book}-${mode}-deals.png`});await p.click('#n-equity');await wait(500)}
    }
  }
  if(CLI){
    const dir=fs.mkdtempSync(path.join(os.tmpdir(),'mix-'));let seed=7;const pick=a=>a[(seed=(seed*48271)%2147483647)%a.length];
    const feeds={};
    const feedOf=async book=>{if(!feeds[book]){feeds[book]=path.join(dir,book+'.tsv');fs.writeFileSync(feeds[book],zlib.gunzipSync(Buffer.from(await(await fetch(new URL(`data/runs/${book}/feed.tsv.gz`,U))).arrayBuffer())))}return feeds[book]};
    const num=s=>+s.replace(/[−]/g,'-').replace(/[^0-9,.-]/g,'').replace(',','.');
    const tagOf=(c,book)=>`k${c.month}_${c.money}_${c.lev}_${book==='wk-v4'?c.part:'-'}_${c.mkt}_${c.dep}_${c.cap}_${c.re}_${c.mode}`;
    /* every row of the table against the native rows of the same setting */
    async function table(book,c){
      const ms=await months(),periods=[0,...ms],half=book==='wk-v4'?{n:0,t:1/3,h:.5}[c.part]:.5;
      fs.writeFileSync(path.join(dir,'spec'),periods.map(m=>`p${m} ${m} ${c.lev} ${c.money} ${c.cap} ${c.re} ${c.dep} ${c.mkt} ${half}\n`).join(''));
      execFileSync(CLI,[await feedOf(book),path.join(dir,'spec'),dir]);
      const native=m=>JSON.parse(fs.readFileSync(path.join(dir,`p${m}.json`))),t=await rows(),wrong=[];
      const names=c.month?[MF[c.month]]:[...ms.map(m=>MF[m]),'Весь период'];
      if(Object.keys(t).join()!==names.join())return['rows '+Object.keys(t).join()];
      for(const name of names){
        const m=name==='Весь период'?0:MF.indexOf(name),T=native(c.mode==='m'?m:0),at=Date.UTC(2026,m-1,1)-4*36e5,next=Date.UTC(2026,m,1)-4*36e5;
        const all=m&&c.mode==='a'?T.rows.filter(r=>r[10]>=at&&r[10]<next):T.rows;
        for(const[k,mine]of[[0,all],[1,all.filter(r=>r[2])],[2,all.filter(r=>!r[2])]]){
          const cell=t[name][k].split(' | '),usd=mine.reduce((a,r)=>a+r[4],0),won=mine.filter(r=>r[4]>0),lost=mine.filter(r=>r[4]<0),rr=won.length&&lost.length?won.reduce((a,r)=>a+r[4],0)/won.length/(-lost.reduce((a,r)=>a+r[4],0)/lost.length):null;
          const ok=(cell[4].startsWith('депозит')?T.dead:Math.abs(num(cell[4])-usd)<=.5)&&num(cell[6])===mine.length&&(rr===null?cell[3]==='—':Math.abs(num(cell[3])-rr)<=.00501);
          if(!ok)wrong.push(`${name} ${cell[0]}: page ${cell[4]}, ${cell[6]}, ${cell[3]}; native ${usd.toFixed(2)}, ${mine.length}, ${rr&&rr.toFixed(3)}`);
        }
      }
      return wrong;
    }
    let book='wk-v4';await p.selectOption('#book',book);await wait(3000);
    const c={month:0,money:'p',lev:1,part:'t',mkt:10,dep:500,cap:1000,re:100,mode:'m'};
    await p.evaluate(h=>{location.hash=h},'#equity~'+tagOf(c,book));await wait(800);
    const button=(id,v)=>({what:`${id} ${v}`,act:()=>p.click(`${id} button[data-v="${v}"]`),state:()=>p.getAttribute(`${id} button[data-v="${v}"]`,'aria-pressed'),want:'true'});
    const typed=(id,v)=>({what:`${id} ${v}`,act:async()=>{await p.fill(id,v);await p.press(id,'Enter')},state:()=>p.inputValue(id),want:v});
    const choose=(id,v)=>({what:`${id} = ${v}`,act:()=>p.selectOption(id,v),state:()=>p.inputValue(id),want:v});
    const step=(id,v,shows)=>({what:`${id} ${v}`,act:()=>p.click(`${id} button[data-v="${v}"]`),state:()=>p.inputValue('#levn'),want:shows});
    const script=[
      [button('#part','n'),{part:'n'}],[button('#part','h'),{part:'h'}],[button('#part','t'),{part:'t'}],
      [button('#mkt','25'),{mkt:25}],[button('#mkt','100'),{mkt:100}],[button('#mkt','10'),{mkt:10}],
      [step('#levx','1','1,1'),{lev:1.1}],[step('#levx','-1','1,0'),{lev:1}],[typed('#levn','2,5'),{lev:2.5}],[typed('#levn','1,0'),{lev:1}],
      [typed('#capn','3000'),{cap:3000}],[typed('#dep0','800'),{dep:800}],
      [button('#money','f'),{money:'f'}],[button('#money','c'),{money:'c'}],[choose('#re','30'),{re:30}],[choose('#re','100'),{re:100}],[button('#money','p'),{money:'p'}],
      [button('#mode','a'),{mode:'a'}],[button('#mode','m'),{mode:'m'}],
      [choose('#month','12'),{month:12}],[button('#mode','a'),{mode:'a'}],[choose('#month','4'),{month:4}],[button('#mode','m'),{mode:'m'}],[choose('#month','0'),{month:0}],
      [choose('#book','wk-v1'),{},'wk-v1'],[button('#money','c'),{money:'c'}],[choose('#book','wk-v4'),{},'wk-v4'],
    ];
    for(const[control,patch,to]of script){
      const before=JSON.stringify(await rows());clicks++;let wrong=[];
      try{await control.act();if(to){book=to;await wait(3000)}else await wait(350);
        Object.assign(c,patch);const hash=await p.evaluate(()=>location.hash),state=await control.state();
        if(hash!=='#equity~'+tagOf(c,book))wrong.push('link '+hash+', expected '+tagOf(c,book));
        if(state!==control.want)wrong.push(`control shows ${state}, expected ${control.want}`);
        if(JSON.stringify(await rows())===before)wrong.push('the table did not change');
        wrong.push(...await table(book,c));
      }catch(e){wrong.push(e.message.split('\n')[0])}
      if(wrong.length){clickBad++;console.log('click',book,control.what,JSON.stringify(wrong.slice(0,3)))}
    }
    for(const book of BOOKS){
      await p.selectOption('#book',book);await wait(3000);
      const feed=await feedOf(book);
      for(let i=0;i<40;i++){
        const c={month:pick([0,0,...await months()]),money:pick(['f','p','c']),lev:pick([0.1,0.7,1,1.5,2,3,5,12.5,125]),part:book==='wk-v4'?pick(['n','t','h']):'-',mkt:pick([10,25,100]),dep:pick([50,500,3000]),cap:pick([100,1000,7000]),re:pick([10,30,50,100]),mode:pick(['m','a'])};
        const tag=`k${c.month}_${c.money}_${c.lev}_${c.part}_${c.mkt}_${c.dep}_${c.cap}_${c.re}_${c.mode}`;
        const ms=await p.evaluate(h=>new Promise(done=>{const t=performance.now();addEventListener('hashchange',()=>done(performance.now()-t),{once:true});location.hash=h}),'#equity~'+tag);slowest=Math.max(slowest,ms);
        const period=c.month&&c.mode==='m'?c.month:0,half=book==='wk-v4'?{n:0,t:1/3,h:.5}[c.part]:.5;
        fs.writeFileSync(path.join(dir,'spec'),`one ${period} ${c.lev} ${c.money} ${c.cap} ${c.re} ${c.dep} ${c.mkt} ${half}\n`);
        execFileSync(CLI,[feed,path.join(dir,'spec'),dir]);
        const want=JSON.parse(fs.readFileSync(path.join(dir,'one.json'))),got=await p.evaluate(()=>counting()),t=await rows(),name=Object.keys(t).at(-1),cell=t[name][0].split(' | ');
        /* the table: all months = every row of the account; a chosen month of the one account = its rows by the close time */
        const at=Date.UTC(2026,c.month-1,1)-4*36e5,next=Date.UTC(2026,c.month,1)-4*36e5;
        const mine=c.month&&c.mode==='a'?want.rows.filter(r=>r[10]>=at&&r[10]<next):want.rows,usd=mine.reduce((a,r)=>a+r[4],0);
        mix++;
        const ok=JSON.stringify(got)===JSON.stringify(want)&&(cell[4].startsWith('депозит')?want.dead:Math.abs(num(cell[4])-usd)<=.5&&num(cell[6])===mine.length);
        if(!ok){mixBad++;console.log(book,tag,'rows',got.rows.length,want.rows.length,'table',cell[4],cell[6],'native',usd.toFixed(2),mine.length,want.dead)}
      }
    }
    fs.rmSync(dir,{recursive:true});
  }
  console.log('months compared',seen,'different',bad,'| clicks',clicks,'wrong',clickBad,'| mix',mix,'different',mixBad,'| slowest recount',slowest.toFixed(0),'ms | errors',JSON.stringify(errors.slice(0,8)));await br.close();
})();
