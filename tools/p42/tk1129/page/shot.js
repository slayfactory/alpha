// The click test of the page «Бот», on Sofia with its Chrome: the staged page as it is, the three sources, then the made
// states (their JSON made by the reader itself, `cases.sh`) in place of the money source. usage: node shot.js <cases dir>
const fs=require('fs'),{chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const U='http://5.231.25.224:8090/',CASES=process.argv[2],OUT=__dirname;
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']});
  const errors=[];let failed=0;
  const check=(what,ok)=>{console.log((ok?'ok   ':'FAIL ')+what);if(!ok)failed++};
  const text=(p,s)=>p.evaluate(s=>{const n=document.querySelector(s);return!n||n.closest('[hidden]')?'':n.innerText.replace(/\s+/g,' ')},s);
  const wide=p=>p.evaluate(()=>document.documentElement.scrollWidth>document.documentElement.clientWidth+1);
  async function open(w,made){
    const ctx=await br.newContext({viewport:{width:w,height:w<500?844:900},colorScheme:'dark'});
    const p=await ctx.newPage();p.on('pageerror',e=>errors.push(w+' '+e.message));
    let mode=made;
    await p.route(u=>u.pathname.endsWith('/data/bot-run/live.json'),r=>{
      if(!mode)return r.continue();
      if(mode==='down')return r.abort();
      const j=JSON.parse(fs.readFileSync(CASES+'/'+(mode==='stale'?'open':mode)+'.json','utf8'));
      // the file is made a moment ago, but for the stale one and the failed pull's own age
      const now=Date.now(),age=mode==='stale'?60000:0,shift=now-age-j.generated_ms;j.generated_ms+=shift;if(j.pulled_ms!=null)j.pulled_ms+=shift;
      r.fulfill({body:JSON.stringify(j),contentType:'application/json',headers:{date:new Date(now).toUTCString()}})});
    await p.goto(U+'stage-bot/bot.html',{waitUntil:'load'});
    await p.waitForTimeout(1500);
    return{p,ctx,set:m=>{mode=m}};
  }
  // the two widths side by side
  await Promise.all([1440,390].map(async w=>{
    const{p,ctx}=await open(w);
    for(const s of['dry','tokyo','live']){
      await p.selectOption('#src',s);await p.waitForTimeout(1500);
      const t=await text(p,'main');
      console.log(w,s,'|',t.slice(0,420));
      check(w+' '+s+': no sideways scroll',!await wide(p));
      check(w+' '+s+': no red line',!await text(p,'#bad'));
      await p.screenshot({path:`${OUT}/${w}-${s}.png`,fullPage:s==='dry'});
    }
    check(w+' money: one line, no zeros',(await text(p,'#none'))==='Ещё не запускался'&&!await text(p,'#data'));
    await p.selectOption('#src','dry');await p.reload();await p.waitForTimeout(1500);
    check(w+' the chosen source is kept',await p.inputValue('#src')==='dry');
    check(w+' the compared day is there, preliminary',(await text(p,'#days')).includes('предв.'));
    const dd=await text(p,'#days');
    check(w+' the day: before commission, the engine\'s own $, no «Иначе»',dd.includes('до комиссии')&&dd.includes('+15,94')&&!dd.includes('Иначе'));
    await p.click('nav a[href="index.html#deals"]');await p.waitForTimeout(6000);
    check(w+' the link back opens the site',p.url().includes('index.html'));
    await p.click('header nav a[href="bot.html"]');await p.waitForTimeout(1000);
    check(w+' the site head link opens the page',p.url().endsWith('/stage-bot/bot.html'));
    await ctx.close();
    const m=await open(w,'made');await m.p.selectOption('#src','live');
    for(const name of['warm','part','allopen','nocensus','dead','made','open','empty','many','deadpull','nolive','stale','down']){
      m.set(name);await m.p.waitForTimeout(4000);
      const bad=await text(m.p,'#bad'),body=await text(m.p,'main');
      console.log(w,name,'|',body.slice(0,300));
      check(w+' '+name+': no sideways scroll',!await wide(m.p));
      const red={warm:false,part:false,allopen:false,nocensus:false,dead:true,made:false,open:false,empty:false,many:true,deadpull:true,nolive:false,stale:true,down:true}[name];
      check(w+' '+name+': red line '+(red?'shown':'absent'),!!bad===red);
      if(name!=='nolive')check(w+' '+name+': no account sum with money',!(await text(m.p,'#state')).includes('$'));
      // the state line and the head of the alarm list say the same; «Работает» only with a coin open
      const said={warm:/^Прогрев, 1[78] мин$/,part:/^Работает · 428 из 486 монет$/,allopen:/^Работает$/,nocensus:/^Прогрев$/,dead:/^(Молчит)$/}[name];
      if(said){
        const st=(await text(m.p,'#state')).trim(),al=await text(m.p,'#alarms');
        check(w+' '+name+': state «'+st+'»',said.test(st));
        check(w+' '+name+': the alarm list',name==='warm'||name==='part'||name==='nocensus'?al.includes(st):!/Прогрев|Работает/.test(al));
      }
      if(name==='open'){
        const o=await text(m.p,'#open');
        check(w+' open: two positions with a stop and what was taken',o.includes('MAGMAUSDT')&&o.includes('SOLUSDT')&&o.includes('2,64')&&o.includes('+2,72'));
        check(w+' open: the half line is not a trade',(await text(m.p,'#trades')).includes('Сделок нет'));
      }
      if(name==='empty')check(w+' empty: says so, no reward',body.includes('Сделок нет')&&!body.includes('Открыто'));
      if(name==='many'){
        check(w+' many: 3 pages',(await text(m.p,'#page'))==='1 из 3');
        await m.p.click('#next');await m.p.click('#next');
        check(w+' many: the last page holds the oldest',(await text(m.p,'#trades')).includes('C1USDT')&&await m.p.isDisabled('#next'));
        await m.p.click('#prev');check(w+' many: back',(await text(m.p,'#page'))==='2 из 3');
        check(w+' many: alarms',(await text(m.p,'#alarms')).includes('заявки не отправляются'));
      }
      if(name==='deadpull')check(w+' deadpull: says since when',bad.includes('Нет связи с ботом'));
      if(name==='stale'||name==='down')check(w+' '+name+': the old numbers are dimmed',await m.p.evaluate(()=>document.body.classList.contains('old')));
      await m.p.screenshot({path:`${OUT}/${w}-made-${name}.png`});
    }
    await m.ctx.close();
  }));
  console.log('page errors',errors.length,errors.slice(0,5),'failed checks',failed);
  await br.close();
  process.exit(failed||errors.length?1:0);
})();
