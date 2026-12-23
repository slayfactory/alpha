// Screenshots of the :8090 page on Sofia with a local index.html served in place of the live one (nothing is written to srv).
// usage (Sofia, in a folder holding new.html and old.html): node shot.js
const fs=require('fs'),{chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const DIR=__dirname,U='http://5.231.25.224:8090/';
const NEW=fs.readFileSync(DIR+'/new.html'),OLD=fs.readFileSync(DIR+'/old.html');
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']});
  const errors=[];
  async function open(w,html,book,hash){
    const ctx=await br.newContext({viewport:{width:w,height:w>1500?1080:768},colorScheme:'dark'});
    await ctx.addInitScript(b=>{localStorage.setItem('macd-book3',JSON.stringify(b))},book);
    const p=await ctx.newPage();p.on('pageerror',e=>errors.push(w+' '+book+' '+e.message));
    await p.route(u=>u.pathname==='/'||u.pathname==='/index.html',r=>r.fulfill({body:html,contentType:'text/html; charset=utf-8'}));
    await p.goto(U+'index.html'+hash,{waitUntil:'load'});
    await p.waitForFunction(()=>location.hash.startsWith('#equity')?document.querySelector('#mt tr'):document.querySelector('#msg').textContent==='',null,{timeout:60000}).catch(()=>errors.push(w+' '+book+' '+hash+' not loaded'));
    await p.waitForTimeout(1500);return p}
  const h=p=>p.evaluate(()=>['header','#head','#tools','#vol'].map(s=>{const n=document.querySelector(s);return n?s+' '+Math.round(n.getBoundingClientRect().height)+(n.scrollWidth>n.clientWidth+1?' OVERFLOW '+n.scrollWidth+'>'+n.clientWidth:''):s+' -'}).join(', '));
  const T={power:['wk-step','#deals/POWERUSDT/1796984724778~r1'],long:['wk-step','#deals/MAGMAUSDT/1793861446855~r1'],multi:['wk-macd-p','#deals/QUSDT/1793061081267'],name:['wk-macd-p','#deals/1000000BOBUSDT/1790864783918'],digits:['wk-macd-p','#deals/HMSTRUSDT/1795212209257']};
  for(const w of[1366,1920]){
    for(const[k,[book,hash]]of Object.entries(T)){
      const p=await open(w,NEW,book,hash);
      // the long one: the first long row of the list (a given trade may not be in the counting on screen)
      if(k==='long'){await p.click('.row:has-text("лонг")');await p.waitForTimeout(2500)}
      console.log(w,k,await h(p),'|',await p.textContent('#head'));
      await p.screenshot({path:`${DIR}/${w}-${k}.png`});
      if(k==='power'){
        const b=await(await p.$('#cv')).boundingBox();await p.mouse.move(b.x+b.width*.3,b.y+b.height*.35);await p.waitForTimeout(400);await p.screenshot({path:`${DIR}/${w}-power-hover.png`});await p.mouse.move(621,351);await p.waitForTimeout(400);if(w===1366)await p.screenshot({path:`${DIR}/${w}-power-mark.png`});await p.mouse.move(1,1);
        await p.click('#t-more');await p.waitForTimeout(600);console.log(w,'more',await h(p),'|',await p.textContent('#more'));await p.screenshot({path:`${DIR}/${w}-power-more.png`});await p.click('#t-more');
        // a native drop-down is not drawn into a headless screenshot: it is opened as a list box for this one picture
        await p.$eval('#book',s=>{s.size=5;s.style.cssText='position:absolute;left:150px;top:4px;z-index:9;background:var(--bg);border:1px solid var(--line)'});await p.waitForTimeout(300);await p.screenshot({path:`${DIR}/${w}-dropdown.png`});
        await p.$eval('#book',s=>{s.removeAttribute('size');s.removeAttribute('style')});
        await(await p.$$('#vol input'))[0].fill('100');await p.waitForTimeout(800);console.log(w,'volume 24h from 100:',await p.textContent('#stats .all'),await h(p));await p.screenshot({path:`${DIR}/${w}-volume.png`});await p.click('#vol button');
        await p.selectOption('#book','wk-line4');await p.waitForTimeout(3000);console.log(w,'line4',await h(p),'|',await p.textContent('header'),'|',await p.getAttribute('#period','title'));await p.screenshot({path:`${DIR}/${w}-line4.png`});
      }
      await p.context().close();
    }
    const e=await open(w,NEW,'wk-step','#equity~r1');console.log(w,'equity',await h(e));await e.screenshot({path:`${DIR}/${w}-equity.png`});await e.context().close();
    const o=await open(w,OLD,'wk-macd-p','#deals/QUSDT/1793061081267');await o.screenshot({path:`${DIR}/${w}-before-the-text.png`});await o.context().close();
  }
  console.log('errors',errors.length,errors.slice(0,6));await br.close();
})();
