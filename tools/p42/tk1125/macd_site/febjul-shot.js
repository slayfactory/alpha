// One headless look at the :8090 page with the February - July books (Sofia has Chrome, srv has none; nothing is written to srv).
// usage (Sofia, in a folder of its own): node febjul-shot.js next.html|index.html
const {chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const U='http://5.231.25.224:8090/'+(process.argv[2]||'next.html');
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']}),errors=[];
  const ctx=await br.newContext({viewport:{width:1600,height:900},colorScheme:'dark'}),p=await ctx.newPage();
  p.on('pageerror',e=>errors.push(e.message));
  const wait=ms=>p.waitForTimeout(ms),txt=s=>p.textContent(s).then(t=>t.replace(/\s+/g,' ').trim());
  const stats=()=>p.evaluate(()=>[...document.querySelector('#stats').children].slice(0,7).map(e=>e.textContent.trim()).filter(Boolean).join(' | '));
  const press=async(id,v)=>{await p.click(`#${id} button[data-v="${v}"]`);await wait(2500)};
  const chart=async()=>{await wait(2500);return {msg:await txt('#msg'),head:await txt('#head'),ink:await p.evaluate(()=>{const c=document.querySelector('#cv'),d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=3;i<d.length;i+=4)if(d[i])n++;return n})}};
  await p.goto(U+'#deals~r1',{waitUntil:'load'});await wait(4000);
  console.log('oct-dec',await txt('#period'),'|',await stats());
  await press('months','1');
  console.log('feb-jul',await txt('#period'),'|',await stats());
  console.log('feb-jul disabled',await p.evaluate(()=>[...document.querySelectorAll('#reinv button,#lev button')].map(b=>b.textContent+':'+(b.disabled?'off':'on')+':'+b.getAttribute('aria-pressed')).join(' ')));
  await p.click('.row >> nth=3');console.log('new chart',JSON.stringify(await chart()));await p.screenshot({path:'fj-deal.png'});
  for(const v of['no','only','']){await press('late',v);console.log('late',v||'all','|',await stats())}
  await p.fill('#vol input >> nth=0','100');await wait(1500);console.log('volume 24h from 100','|',await stats());await p.click('#vol button');await wait(800);
  await p.click('#n-equity');await wait(3000);console.log('equity feb-jul',await txt('#pt'));await p.screenshot({path:'fj-equity.png'});
  await press('late','no');console.log('equity feb-jul without late',await txt('#eqsum'),'|',await txt('#pt'));await press('late','');
  await press('months','');console.log('equity oct-dec',await txt('#pt'));await p.screenshot({path:'od-equity.png'});
  await press('late','no');console.log('equity oct-dec without late',await txt('#eqsum'));await press('late','');
  await p.click('#n-deals');await wait(1500);await p.click('.row >> nth=2');console.log('old chart',JSON.stringify(await chart()));
  await p.selectOption('#book','wk-risk');await wait(4000);console.log('risk oct-dec',await txt('#period'),'|',await stats());
  await press('months','1');console.log('risk feb-jul',await stats());
  await p.click('.row >> nth=3');console.log('risk new chart',JSON.stringify(await chart()));
  await press('take','0');console.log('risk feb-jul no take',await stats());await press('take','1');await press('months','');
  // a link to a February trade opens its own period
  await p.selectOption('#book','wk-step');await wait(3000);await press('months','1');await p.click('.row >> nth=5');await wait(1500);
  const h=await p.evaluate(()=>location.hash);await press('months','');await p.goto(U+h,{waitUntil:'load'});await wait(1000);await p.reload();await wait(4000);
  console.log('link',h,'|',await txt('#period'),'|',(await txt('#head')).slice(0,60));
  console.log('errors',JSON.stringify(errors));await br.close();
})();
