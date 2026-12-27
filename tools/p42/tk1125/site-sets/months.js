// Glue: TK-1125, the stick page says one number per month: a month on screen = that month's rows of all months, and the side
// panel = the table. Sofia has Chrome; nothing is written to srv. usage (Sofia): node months.js next.html|index.html [wk-v4 ...]
const {chromium}=require('/root/arb-settings-test/node_modules/playwright-core');
const U='http://5.231.25.224:8090/'+(process.argv[2]||'next.html'),MF=['','','Февраль','Март','Апрель','Май','Июнь','Июль','Август','Сентябрь','Октябрь','Ноябрь','Декабрь'];
(async()=>{
  const br=await chromium.launch({executablePath:'/usr/bin/google-chrome',args:['--no-sandbox']}),errors=[];let seen=0,bad=0;
  const p=await(await br.newContext({viewport:{width:1600,height:900},colorScheme:'dark'})).newPage();
  p.on('pageerror',e=>errors.push(e.message));p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url())});
  const wait=ms=>p.waitForTimeout(ms);
  const rows=()=>p.evaluate(()=>{const o={};let k='';for(const r of[...document.querySelector('#mt').rows].slice(1)){const c=[...r.cells].map(x=>x.textContent);if(c[0])k=c[0];(o[k]??=[]).push(c.slice(1).join(' | '))}return o});
  const side=()=>p.evaluate(()=>{const o={};let k='';for(const e of document.querySelector('#stats').children){if(e.tagName==='DT')k=e.textContent;else if(e.tagName==='DD'&&k)(o[k]??=[]).push(e.textContent)}return o});
  await p.goto(U+'#equity',{waitUntil:'load'});await wait(5000);
  for(const book of process.argv.length>3?process.argv.slice(3):['wk-v4','wk-v1']){
    await p.selectOption('#book',book);await wait(5000);
    for(const money of['r','r-pn','f']){
      await p.click(`#money button[data-v="${money}"]`);await wait(1200);await p.selectOption('#month','0');await wait(900);
      const all=await rows(),keys=Object.keys(all);
      if(keys.at(-1)!=='Весь период'||keys.length!==12){bad++;console.log(book,money,'table order',keys.join(','))}
      for(let m=2;m<13;m++){
        await p.selectOption('#month',''+m);await wait(350);const one=await rows(),s=await side(),a=JSON.stringify(all[MF[m]]),b=JSON.stringify(one[MF[m]]);seen++;
        const t=all[MF[m]][0].split(' | '),same=Object.keys(one).length===1&&a===b&&s['Просадка'][0]===t[1]&&s['Просадка'][1]===t[2]&&s['Риск / ревард'][0]===t[3]&&s['Итог'][0]===t[4]&&s['Итог'][1]===t[5];
        if(!same){bad++;console.log(book,money,MF[m],'\n  all  ',a.slice(0,260),'\n  month',(b||'').slice(0,260),'\n  side ',JSON.stringify([s['Просадка'],s['Риск / ревард'],s['Итог']]))}
      }
      await p.selectOption('#month','12');await wait(500);if(money==='r')await p.screenshot({path:book+'-december.png'});
      await p.selectOption('#month','0');await wait(600);if(money==='r'){await p.screenshot({path:book+'-all.png'});await p.click('#n-deals');await wait(1500);await p.screenshot({path:book+'-deals.png'});await p.click('#n-equity');await wait(900)}
    }
  }
  console.log('months compared',seen,'different',bad,'errors',JSON.stringify(errors.slice(0,8)));await br.close();
})();
