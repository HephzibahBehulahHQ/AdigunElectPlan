// Run with node tests/adigun/component-roundtrip.cjs http://127.0.0.1:4573/
// The positions below target the English 1440 × 1000 Demo conveyor fixture.
const assert = require('node:assert/strict');
const {chromium} = require('playwright');
const fs = require('node:fs');
(async () => {
  const b = await chromium.launch({executablePath:process.env.CHROMIUM_PATH, args:['--enable-unsafe-swiftshader']});
  try {
    const p = await b.newPage({viewport:{width:1440,height:1000}});
    const errors = [];
    p.on('pageerror', e => errors.push(e.message));
    const f = p.frameLocator('#editor'), c = f.locator('canvas');
    const ready = async () => {
      await c.waitFor({timeout:90000});
      await f.locator('#loading').waitFor({state:'detached', timeout:120000});
    };
    const save = async () => {
      const file = p.waitForEvent('download',{timeout:50000});
      await c.press('Control+s',{delay:120});
      const download = await file;
      assert(download.suggestedFilename().endsWith('.oec'));
      const data = JSON.parse(fs.readFileSync(await download.path()));
      // Native downloads can start a frame before the save state changes.
      await p.waitForFunction(()=>!document.querySelector('#editor').contentDocument.title.endsWith(' *'));
      await p.mouse.move(840,570);
      await p.screenshot();
      return data;
    };
    await p.goto(process.argv[2] + '#studio',{waitUntil:'domcontentloaded'});
    await ready();
    await c.click({position:{x:700,y:230}});
    await p.waitForFunction(()=>document.querySelector('#editor').contentDocument.title.includes('Demo conveyor'));
    await p.waitForTimeout(1000);
    const original = await save();
    const bounds = await c.boundingBox();
    assert.equal(original.info.name,'Demo conveyor');
    const click = async (x,y) => {
      // Let the native overlay process the pointer before the press.
      await p.mouse.move(x,y);
      await p.waitForTimeout(320);
      await p.mouse.click(x,y,{delay:160});
      // Read back the WebGL canvas so software rendering has completed
      // before the next native command reaches the input queue.
      await p.waitForTimeout(900);
      await p.screenshot({path:`evidence/component-${x}-${y}.png`});
    };
    await click(125,126);
    await click(142,159);

    await click(182,514); // Readable Motor 3-phase drag label
    await click(914,564);
    await p.keyboard.press('Escape');
    const inserted = await save();
    const before = inserted.pages[1].symbols.at(-1);
    assert.equal(before.sym, 'motor3');
    assert.equal(inserted.pages[1].symbols.length, original.pages[1].symbols.length+1);
    assert.deepEqual(await c.boundingBox(),bounds);
    assert.deepEqual(before.pins,['U1','V1','W1','PE']);
    await p.mouse.move(917,560);
    await p.mouse.down();
    await p.mouse.move(973,603,{steps:10});
    await p.mouse.up();
    await p.waitForTimeout(600);
    const moved = await save();
    const after = moved.pages[1].symbols.at(-1);
    assert.notDeepEqual(after.pos,before.pos);
    assert.deepEqual({...after,pos:before.pos},before);
    assert.equal(after.id,before.id);
    // A second root popup used to close Insert before Graphics could
    // receive the Rectangle action. Verify a real, saved drawing instead.
    await click(128,126);
    await click(872,160);
    await click(942,179);
    await click(915,561);
    await click(1005,660);
    // Do not cancel a pending WebGL preview. The editor marks the document
    // dirty only after it has committed the second corner to the history.
    await p.waitForFunction(()=>document.querySelector('#editor').contentDocument.title.endsWith(' *'));
    await p.keyboard.press('Escape');
    const drawn = await save();
    const page = drawn.pages[1];
    assert.equal(page.shapes.length,(moved.pages[1].shapes?.length ?? 0)+1);
    const rect = page.shapes.at(-1);
    assert.equal(rect.kind,'Rect');
    assert.notDeepEqual(rect.a,rect.b);
    assert.deepEqual(page.symbols,moved.pages[1].symbols);
    assert.deepEqual(page.wires,moved.pages[1].wires);
    assert.deepEqual(await c.boundingBox(),bounds);
    await p.reload();
    await p.locator('#resume-workspace').click();
    await p.locator('#status[data-copy=ready]').waitFor({state:'attached',timeout:120000});
    await ready();
    await c.evaluate((target,raw)=>{
      const transfer = new DataTransfer();
      transfer.items.add(new File([raw],'Demo conveyor.oec',{type:'application/octet-stream'}));
      for(const type of ['dragenter','dragover','drop']) target.dispatchEvent(new DragEvent(type,{bubbles:true,cancelable:true,dataTransfer:transfer}));
    },JSON.stringify(drawn));
    await p.waitForFunction(()=>document.querySelector('#editor').contentDocument.title.includes('Demo conveyor'));
    await click(700,751);
    const reopened = await save();
    assert.deepEqual(reopened.pages,drawn.pages);
    assert.deepEqual(reopened.parts,moved.parts);
    assert.deepEqual(errors,[]);
    console.log('PASS motor insertion, drag, Insert → Graphics → Rectangle and fresh .oec reopen');
  } finally { await b.close(); }
})().catch(err=>{console.error(err);process.exitCode=1;});
