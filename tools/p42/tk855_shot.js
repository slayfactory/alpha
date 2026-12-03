// TK-855 mockup screenshots on Sofia: node tk855_shot.js <file-url> <out-prefix>; PW = playwright-core path, CHROME = browser
const pw = require(process.env.PW);
(async () => {
  const b = await pw.chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  for (const w of [1920, 375]) {
    const p = await b.newPage({viewport: {width: w, height: w > 1000 ? 1080 : 812}, deviceScaleFactor: w > 1000 ? 1 : 2});
    await p.goto(process.argv[2]);
    const m = await p.evaluate(() => ({doc: document.documentElement.scrollWidth, vw: innerWidth, h: document.documentElement.scrollHeight,
      overflow: [...document.querySelectorAll('.card')].filter(c => c.getBoundingClientRect().right > innerWidth + 1).length,
      titles: document.querySelectorAll('[title]').length, rows: document.querySelectorAll('tbody tr').length}));
    console.log(w, JSON.stringify(m));
    await p.screenshot({path: `${process.argv[3]}-${w}.png`, fullPage: true});
    await p.close();
  }
  await b.close();
})().catch(e => { console.error(e); process.exit(1); });
