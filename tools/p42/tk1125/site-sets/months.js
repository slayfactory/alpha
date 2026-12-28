// Glue: TK-1125, the stick page says one number per month (В-392, В-393): in both positions of «месяцы» a month chosen = that month's
// rows under «все месяцы», and the side panel = the table. Then a random mix of the money settings: the page's counting (wasm) =
// the native binary's (`sitecount-cli`) on the same feed, row by row, and the table's $ and trades = its rows. Sofia has Chrome;
// nothing is written to srv.
// usage (Sofia): node months.js <page, e.g. next.html> <sitecount-cli> [wk-v4 ...]     SHOTS=1 also writes screenshots
const {chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const fs=require('fs'),zlib=require('zlib'),os=require('os'),path=require('path'),{execFileSync}=require('child_process');
const BASE='http://5.231.25.224:8090/',U=BASE+(process.argv[2]||'next.html'),CLI=process.argv[3],BOOKS=process.argv.length>4?process.argv.slice(4):['wk-v4','wk-v1'];
const MF=['','','Февраль','Март','Апрель','Май','Июнь','Июль','Август','Сентябрь','Октябрь','Ноябрь','Декабрь'];
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']}),errors=[];let seen=0,bad=0,mix=0,mixBad=0,slowest=0;
  const p=await(await br.newContext({viewport:{width:1600,height:900},colorScheme:'dark'})).newPage();
  p.on('pageerror',e=>errors.push(e.message));p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url())});
  const wait=ms=>p.waitForTimeout(ms);
  const rows=()=>p.evaluate(()=>{const o={};let k='';for(const r of[...document.querySelector('#mt').rows].slice(1)){const c=[...r.cells].map(x=>x.textContent);if(c[0])k=c[0];(o[k]??=[]).push(c.slice(1).join(' | '))}return o});
  const side=()=>p.evaluate(()=>{const o={};let k='';for(const e of document.querySelector('#stats').children){if(e.tagName==='DT')k=e.textContent;else if(e.tagName==='DD'&&k)(o[k]??=[]).push(e.textContent)}return o});
  await p.goto(U+'#equity',{waitUntil:'load'});await wait(5000);
  for(const book of BOOKS){
    await p.selectOption('#book',book);await wait(3000);
    for(const mode of['m','a'])for(const money of['p','c','f']){
      await p.click(`#money button[data-v="${money}"]`);await p.click(`#mode button[data-v="${mode}"]`);await p.selectOption('#month','0');await wait(300);
      const all=await rows(),keys=Object.keys(all);
      if(keys.at(-1)!=='Весь период'||keys.length!==12){bad++;console.log(book,mode,money,'table order',keys.join(','))}
      for(let m=2;m<13;m++){
        await p.selectOption('#month',''+m);await wait(150);const one=await rows(),s=await side(),a=JSON.stringify(all[MF[m]]),b=JSON.stringify(one[MF[m]]);seen++;
        const t=all[MF[m]][0].split(' | '),same=Object.keys(one).length===1&&a===b&&s['Просадка'][0]===t[1]&&s['Просадка'][1]===t[2]&&s['Риск / ревард'][0]===t[3]&&s['Итог'][0]===t[4]&&(t[4].startsWith('депозит')||s['Итог'][1]===t[5]);
        if(!same){bad++;console.log(book,mode,money,MF[m],'\n  all  ',(a||'').slice(0,260),'\n  month',(b||'').slice(0,260),'\n  side ',JSON.stringify([s['Просадка'],s['Риск / ревард'],s['Итог']]))}
      }
      if(process.env.SHOTS&&money==='p'){await p.selectOption('#month','12');await wait(300);await p.screenshot({path:`${book}-${mode}-december.png`});await p.selectOption('#month','0');await wait(300);await p.screenshot({path:`${book}-${mode}-all.png`});await p.click('#n-deals');await wait(1500);await p.screenshot({path:`${book}-${mode}-deals.png`});await p.click('#n-equity');await wait(500)}
    }
  }
  if(CLI){
    const dir=fs.mkdtempSync(path.join(os.tmpdir(),'mix-'));let seed=7;const pick=a=>a[(seed=(seed*48271)%2147483647)%a.length];
    for(const book of BOOKS){
      await p.selectOption('#book',book);await wait(3000);
      const feed=path.join(dir,book+'.tsv');fs.writeFileSync(feed,zlib.gunzipSync(Buffer.from(await(await fetch(`${BASE}data/runs/${book}/feed.tsv.gz`)).arrayBuffer())));
      for(let i=0;i<40;i++){
        const c={month:pick([0,0,2,3,4,5,6,7,8,9,10,11,12]),money:pick(['f','p','c']),lev:pick([0.1,0.7,1,1.5,2,3,5,12.5,125]),part:book==='wk-v4'?pick(['n','t','h']):'-',mkt:pick([10,25,100]),dep:pick([50,500,3000]),cap:pick([100,1000,7000]),re:pick([10,30,50,100]),mode:pick(['m','a'])};
        const tag=`k${c.month}_${c.money}_${c.lev}_${c.part}_${c.mkt}_${c.dep}_${c.cap}_${c.re}_${c.mode}`;
        const ms=await p.evaluate(h=>new Promise(done=>{const t=performance.now();addEventListener('hashchange',()=>done(performance.now()-t),{once:true});location.hash=h}),'#equity~'+tag);slowest=Math.max(slowest,ms);
        const period=c.month&&c.mode==='m'?c.month:0,half=book==='wk-v4'?{n:0,t:1/3,h:.5}[c.part]:.5;
        fs.writeFileSync(path.join(dir,'spec'),`one ${period} ${c.lev} ${c.money} ${c.cap} ${c.re} ${c.dep} ${c.mkt} ${half}\n`);
        execFileSync(CLI,[feed,path.join(dir,'spec'),dir]);
        const want=JSON.parse(fs.readFileSync(path.join(dir,'one.json'))),got=await p.evaluate(()=>counting()),t=await rows(),name=Object.keys(t).at(-1),cell=t[name][0].split(' | ');
        /* the table: all months = every row of the account; a chosen month of the one account = its rows by the close time */
        const at=Date.UTC(2026,c.month-1,1)-4*36e5,next=Date.UTC(2026,c.month,1)-4*36e5;
        const mine=c.month&&c.mode==='a'?want.rows.filter(r=>r[10]>=at&&r[10]<next):want.rows,usd=mine.reduce((a,r)=>a+r[4],0);
        const num=s=>+s.replace(/[−]/g,'-').replace(/[^0-9,.-]/g,'').replace(',','.');
        mix++;
        const ok=JSON.stringify(got)===JSON.stringify(want)&&(cell[4].startsWith('депозит')?want.dead:Math.abs(num(cell[4])-usd)<=.5&&num(cell[6])===mine.length);
        if(!ok){mixBad++;console.log(book,tag,'rows',got.rows.length,want.rows.length,'table',cell[4],cell[6],'native',usd.toFixed(2),mine.length,want.dead)}
      }
    }
    fs.rmSync(dir,{recursive:true});
  }
  console.log('months compared',seen,'different',bad,'| mix',mix,'different',mixBad,'| slowest recount',slowest.toFixed(0),'ms | errors',JSON.stringify(errors.slice(0,8)));await br.close();
})();
