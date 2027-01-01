// The site's numbers beside the head link: the live page and the staged one, every book, all the text but the head's links.
// usage (Sofia): node same.js
const{chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const U='http://5.231.25.224:8090/';
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']});
  let differ=0,errors=0,seen=0;
  async function read(base,book,hash){
    const ctx=await br.newContext({viewport:{width:1440,height:900}});
    await ctx.addInitScript(b=>{localStorage.setItem('macd-book5',JSON.stringify(b))},book);
    const p=await ctx.newPage();p.on('pageerror',()=>errors++);
    await p.goto(U+base+'index.html'+hash,{waitUntil:'load'});
    await p.waitForFunction(h=>h==='#equity'?document.querySelector('#mt tr'):document.querySelector('#msg').textContent==='',hash,{timeout:60000});
    await p.waitForTimeout(1500);
    const t=await p.evaluate(()=>[...document.body.children].filter(n=>!['HEADER','SCRIPT'].includes(n.tagName)).map(n=>n.innerText).join('\n'));
    await ctx.close();return t}
  for(const book of['wk-v1','wk-v2','wk-v3','wk-v4'])for(const hash of['#deals','#equity']){
    const[a,b]=[await read('',book,hash),await read('stage-bot/',book,hash)];
    const same=a===b;seen++;if(!same)differ++;
    console.log(book,hash,same?'same':'DIFFERS',a.replace(/\s+/g,' ').slice(-90),'|',a.length,'characters,',(a.match(/[0-9]+/g)||[]).length,'numbers');
  }
  console.log('compared',seen,'differ',differ,'page errors',errors);
  await br.close();process.exit(differ||errors?1:0);
})();
