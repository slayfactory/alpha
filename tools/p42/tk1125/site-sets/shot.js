// Glue: TK-1125, one headless look at the :8090 page's numbered books (Sofia has Chrome; nothing is written to srv).
// usage (Sofia): node shot.js next.html|index.html wk-v3 [wk-v4 ...]
const {chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const U='http://5.231.25.224:8090/'+(process.argv[2]||'next.html');
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']}),errors=[];
  const ctx=await br.newContext({viewport:{width:1600,height:900},colorScheme:'dark'}),p=await ctx.newPage();
  p.on('pageerror',e=>errors.push(e.message));
  p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url())});
  const wait=ms=>p.waitForTimeout(ms),txt=s=>p.textContent(s).then(t=>t.replace(/\s+/g,' ').trim());
  const stats=()=>p.evaluate(()=>{const c=[...document.querySelector('#stats').children];return c.slice(0,19).map(e=>e.textContent.trim()).filter(Boolean).join(' | ')});
  const press=async(id,v)=>{await p.click(`#${id} button[data-v="${v}"]`);await wait(1500)};
  const say=async k=>console.log(k,'|',await txt('#period'),'|',await stats(),'|',await p.evaluate(()=>location.hash.replace(/\/[^~]*/g,'')));
  await p.goto(U+'#deals',{waitUntil:'load'});await wait(5000);
  console.log('default',await p.inputValue('#book'),'|',await txt('#what'));
  for(const book of process.argv.slice(3)){
    await p.selectOption('#book',book);await wait(6000);await say(book);
    await p.click('.row >> nth=3');await wait(3000);
    console.log('chart',await txt('#msg'),'|',(await txt('#head')).slice(0,200));await p.screenshot({path:book+'-deal.png'});
    await press('reinv','r');await say(book+' reinvest');
    for(let i=0;i<10;i++)await p.click('#levx button[data-v="1"]');await wait(2500);await say(book+' reinvest 2.0');
    await press('reinv','f');for(let i=0;i<10;i++)await p.click('#levx button[data-v="-1"]');await wait(2500);
    await p.selectOption('#month','12');await wait(2500);await say(book+' December');
    await p.selectOption('#month','0');await wait(2500);
    if(await p.isVisible('#part'))for(const v of['n','h','t']){await press('part',v);await say(book+' take '+v)}
    await p.click('#n-equity');await wait(3000);console.log('equity',await txt('#pt'));await p.screenshot({path:book+'-equity.png'});
    await p.click('#n-deals');await wait(1500);
  }
  await p.selectOption('#book','wk-step');await wait(5000);await say('wk-step');
  console.log('errors',JSON.stringify(errors.slice(0,10)));await br.close();
})();
