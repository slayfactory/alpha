// The owner's click on a page of the bot, on Sofia with its Chrome: «деньги», the MAGMAUSDT trade of 18:08:00, the chart
// with its entry, stop and exit and the milliseconds apart. usage: node live-shot.js <page url> <shot name>
const {chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const [U,NAME]=process.argv.slice(2),C='1798812480790-L-MAGMAUSDT';
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']});
  const errors=[];let failed=0;
  const check=(what,ok)=>{console.log((ok?'ok   ':'FAIL ')+what);if(!ok)failed++};
  for(const w of[1440,390]){
    const ctx=await br.newContext({viewport:{width:w,height:w<500?844:900},colorScheme:'dark'});
    const p=await ctx.newPage();p.on('pageerror',e=>errors.push(w+' '+e.message));
    await p.goto(U,{waitUntil:'load'});await p.selectOption('#src','live');await p.waitForSelector(`#trades [data-c="${C}"]`,{timeout:20000});
    const t0=Date.now();await p.click(`#trades [data-c="${C}"]`);
    await p.waitForFunction(c=>cur===c&&tr&&tr.n>0&&tr.map&&tr.close!==undefined,C,{timeout:20000});
    console.log(w,'click to chart, ms:',Date.now()-t0);
    const got=await p.evaluate(()=>({head:$('head').innerText.replace(/\s+/g,' '),diff:$('diff').innerText,close:tr.close,hist:tr.H.length,n:tr.n,wide:document.documentElement.scrollWidth>document.documentElement.clientWidth+1}));
    console.log(w,JSON.stringify(got));
    check(w+' the stop is said',got.head.includes('стоп'));
    check(w+' no twin until the count, in words',got.diff.includes('бектест будет после архива дня'));
    check(w+' the milliseconds are shown apart',got.close);
    check(w+' no sideways scroll',!got.wide);
    await p.waitForTimeout(500);await p.screenshot({path:`${__dirname}/${NAME}-${w}.png`});
    await ctx.close();
  }
  console.log('page errors',errors.length,errors.slice(0,5),'failed checks',failed);
  await br.close();process.exit(failed||errors.length?1:0);
})();
