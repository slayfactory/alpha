// The click test of a trade's chart on the page «Бот», on Sofia with its Chrome: the staged page, a source with a compared
// day (both marks, the bot's alone, the backtest's alone), the keys and the zoom of the block «Сделки», the time from the
// click to the drawn chart. usage: node chart-shot.js [source]
const {chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const U='http://5.231.25.224:8090/stage-bot/bot.html',SRC=process.argv[2]||'dry',OUT=__dirname;
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']});
  const errors=[];let failed=0;
  const check=(what,ok)=>{console.log((ok?'ok   ':'FAIL ')+what);if(!ok)failed++};
  const text=(p,id)=>p.evaluate(id=>document.getElementById(id).innerText.replace(/\s+/g,' '),id);
  const wide=p=>p.evaluate(()=>document.documentElement.scrollWidth>document.documentElement.clientWidth+1);
  const drawn=(p,c)=>p.waitForFunction(c=>cur===c&&tr&&tr.n>0&&tr.map,c,{timeout:30000});
  for(const w of[1440,390]){
    const ctx=await br.newContext({viewport:{width:w,height:w<500?844:900},colorScheme:'dark'});
    const p=await ctx.newPage();p.on('pageerror',e=>errors.push(w+' '+e.message));
    await p.goto(U,{waitUntil:'load'});await p.selectOption('#src',SRC);await p.waitForTimeout(2000);
    const all=await p.evaluate(()=>items().map(t=>t.c));
    console.log(w,'trades with a chart',all.length);
    // every chart file: there, drawn from prints, what is in it
    const files=await p.evaluate(async s=>Promise.all(items().map(async t=>{
      const r=await fetch('data/bot-run/charts/'+s+'/'+encodeURIComponent(t.c)+'.json');
      if(!r.ok)return{c:t.c,missing:true};
      const j=await r.json(),first=(j.bot||j.bt).buys[0];
      return{c:t.c,n:j.t.length,hist:j.h.v.length,gaps:j.gaps.length,bot:!!j.bot,bt:!!j.bt,compared:j.compared,why:j.why,buy:!!first};
    })),SRC);
    const of=f=>files.filter(f);
    console.log(w,'files',files.length,'missing',of(f=>f.missing).length,'both',of(f=>f.bot&&f.bt).length,'bot alone',of(f=>f.bot&&!f.bt).length,
      'backtest alone',of(f=>!f.bot&&f.bt).length,'no prints',of(f=>!f.missing&&!f.n).length,'no histogram',of(f=>!f.missing&&!f.hist).length,'with holes',of(f=>f.gaps).length);
    check(w+' every trade has its chart file with prints and histogram',!of(f=>f.missing||!f.n||!f.hist).length);
    const row=await p.$('#trades [data-c]');
    check(w+' a trade row is there',!!row);
    const pickOf=(f,name)=>{const t=files.find(x=>!x.missing&&f(x));if(!t)console.log(w,'no trade:',name);return t?.c};
    const cases=[['both',pickOf(f=>f.bot&&f.bt,'both')],['bot',pickOf(f=>f.bot&&!f.bt,'bot alone')],['bt',pickOf(f=>!f.bot&&f.bt,'backtest alone')]];
    // the click from the table, timed to the drawn chart (of the trades whose file is there)
    const times=[],ready=new Set(files.filter(f=>!f.missing).map(f=>f.c));
    for(const c of (await p.$$eval('#trades [data-c]',n=>n.map(x=>x.dataset.c))).filter(c=>ready.has(c)).slice(0,8)){
      const t0=Date.now();await p.click(`#trades [data-c="${c}"]`);await drawn(p,c);
      await p.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));times.push(Date.now()-t0);
      await p.keyboard.press('Escape');await p.waitForTimeout(300);
    }
    times.sort((a,b)=>a-b);console.log(w,'click to chart, ms:',times.join(' '),'median',times[times.length>>1]);
    check(w+' Escape closes the chart',await p.evaluate(()=>!cur&&!document.body.classList.contains('chart')));
    for(const[name,c]of cases){
      if(!c)continue;
      await p.evaluate(c=>pick(c),c);await drawn(p,c);await p.waitForTimeout(400);
      const d=await text(p,'diff');console.log(w,name,c,'|',await text(p,'head'),'|',d);
      check(w+' '+name+': no sideways scroll',!await wide(p));
      check(w+' '+name+': the line of differences',name==='both'?d.includes('бот к бектесту'):name==='bt'?d.startsWith('Бот эту сделку не взял'):d.includes('бектест'));
      await p.screenshot({path:`${OUT}/${w}-chart-${name}.png`,fullPage:w<500});
    }
    const c=cases[0][1]||all[0];await p.evaluate(c=>pick(c),c);await drawn(p,c);await p.waitForTimeout(400);
    if(w>800){
      const span=()=>p.evaluate(()=>box[1]-box[0]);
      const whole=await span(),b=await p.locator('#cv').boundingBox();
      await p.mouse.move(b.x+b.width*.4,b.y+b.height*.3);await p.mouse.wheel(0,-400);await p.waitForTimeout(200);
      check(w+' wheel zooms in',await span()<whole*.6);
      await p.screenshot({path:`${OUT}/${w}-chart-zoom.png`});
      await p.mouse.dblclick(b.x+b.width*.4,b.y+b.height*.3);await p.waitForTimeout(200);
      check(w+' double click shows the whole trade',Math.abs(await span()-whole)<1);
      await p.click('#v-in');await p.waitForTimeout(200);check(w+' the entry button',await span()<whole);
      const y0=await p.evaluate(()=>tr.map.hi-tr.map.lo);
      await p.mouse.move(b.x+b.width-30,b.y+b.height*.3);await p.mouse.wheel(0,-300);await p.waitForTimeout(200);
      check(w+' wheel on the price axis zooms the price',await p.evaluate(()=>tr.map.hi-tr.map.lo)<y0);
      await p.click('#v-all');
      const was=await p.evaluate(()=>cur);await p.keyboard.press('ArrowDown');await p.waitForTimeout(1500);
      const next=await p.evaluate(()=>cur);check(w+' arrow down takes the next trade',next!==was&&all.indexOf(next)===all.indexOf(was)+1);
      await p.keyboard.press('ArrowUp');await p.waitForTimeout(800);check(w+' arrow up takes it back',await p.evaluate(()=>cur)===was);
      await drawn(p,was);await p.waitForTimeout(5000);
      check(w+' the zoom survives a refresh',await p.evaluate(()=>!!box));
    }
    await p.click('#close');check(w+' the cross closes',await p.isVisible('#trades'));
    // a day's row opens the backtest's trades the bot did not take
    if(await p.$('#days [data-day]')){
      await p.click('#days [data-day]');await p.waitForTimeout(300);
      const n=await p.$$eval('#days [data-c]',n=>n.length);check(w+' the day row lists the backtest\'s own trades: '+n,n>0);
      await p.screenshot({path:`${OUT}/${w}-chart-days.png`,fullPage:true});
    }
    // a link to a trade opens it
    await p.goto(U+'#t='+encodeURIComponent(c),{waitUntil:'load'});await p.reload();await drawn(p,c);
    check(w+' a link opens the trade',true);
    await ctx.close();
  }
  console.log('page errors',errors.length,errors.slice(0,5),'failed checks',failed);
  await br.close();
  process.exit(failed||errors.length?1:0);
})();
