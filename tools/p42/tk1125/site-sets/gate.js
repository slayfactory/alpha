// Glue: TK-1125 (В-393), gate (a): the page's counter (the wasm, in node) gives the stored sets of month 0 byte for byte: fixed
// 500 $, full compounding at 100 %, partial at 1x with the 1 000 $ ceiling, and partial above 1x with the ceiling 1000 / leverage
// (the old rule: the 1 000 $ was on the whole position). usage: node gate.js <sitecount.wasm> <dir of <book>.tsv.gz> <dir of the
// stored sets: <book>/0-*.json.gz>
const fs=require('fs'),zlib=require('zlib'),path=require('path');
const[wasm,feeds,stored]=process.argv.slice(2);
(async()=>{
  const x=(await WebAssembly.instantiate(fs.readFileSync(wasm))).instance.exports;
  let seen=0,equal=0,near=0;const bad=[];
  const same=(a,b)=>typeof a==='number'&&typeof b==='number'?Math.abs(a-b)<=1e-12*Math.max(1,Math.abs(a)):Array.isArray(a)?Array.isArray(b)&&a.length===b.length&&a.every((v,i)=>same(v,b[i])):a===b;
  for(const book of['wk-v1','wk-v2','wk-v3','wk-v4']){
    const bytes=zlib.gunzipSync(fs.readFileSync(path.join(feeds,book+'.tsv.gz'))),at=x.sc_alloc(bytes.length);
    new Uint8Array(x.memory.buffer,at,bytes.length).set(bytes);const h=x.sc_load(at,bytes.length);if(h<0)throw Error(book+': no feed');
    const dir=path.join(stored,book);
    for(const file of fs.readdirSync(dir).filter(f=>f.startsWith('0-')).sort()){
      const[,kind,tenths,letter,edge,full]=file.match(/^0-([fr])(\d\d)([nth]?)(-25|-100)?(-pn)?\.json\.gz$/);
      const lev=tenths/10,money=kind==='f'?0:full?2:1,market=edge==='-100'?0:edge==='-25'?.25:.1,half=book==='wk-v4'?{n:0,t:1/3,h:.5}[letter]:.5;
      const p=x.sc_count(h,0,lev,money,1000/lev,1,500,market,half),got=Buffer.from(x.memory.buffer,p,x.sc_len()).toString();
      const want=zlib.gunzipSync(fs.readFileSync(path.join(dir,file))).toString();
      seen++;
      if(got.replace(/"dead_at":\d+,/,'')===want){equal++;continue}
      /* 1000 / lev x lev is not 1000 in the last bit: such a row may differ by it alone */
      const g=JSON.parse(got),w=JSON.parse(want),n=g.rows.findIndex((r,i)=>!same(r,w.rows[i]));
      if(n<0&&g.rows.length===w.rows.length&&g.dead===w.dead&&money===1&&lev>1){near++;continue}
      bad.push(`${book}/${file}: rows ${g.rows.length} / ${w.rows.length}, dead ${g.dead} / ${w.dead}, max ${g.max_order} / ${w.max_order}, first differing row ${n}: ${JSON.stringify(g.rows[n])} / ${JSON.stringify(w.rows[n])}`);
    }
  }
  console.log(`stored countings ${seen}, byte equal ${equal}, equal but the last bit of the ceiling ${near}, different ${bad.length}`);
  for(const b of bad.slice(0,12))console.log(b.slice(0,600));
})();
