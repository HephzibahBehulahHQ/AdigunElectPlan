// Exercise the actual English native editor, including the pixels painted by egui.
// node tests/adigun/edge-panels.cjs http://127.0.0.1:4573/
const assert = require('node:assert/strict');
const {chromium} = require('playwright');

(async () => {
  const b = await chromium.launch({executablePath:process.env.CHROMIUM_PATH, args:['--enable-unsafe-swiftshader']});
  try {
    const p = await b.newPage({viewport:{width:1440,height:1000}});
    const errors = [];
    p.on('pageerror', e => errors.push(e.message));
    const f = p.frameLocator('#editor'), c = f.locator('canvas');
    await p.goto(process.argv[2] + '#studio',{waitUntil:'domcontentloaded'});
    await c.waitFor({timeout:90000});
    await f.locator('#loading').waitFor({state:'detached',timeout:120000});
    await c.click({position:{x:700,y:230}});
    await p.waitForFunction(()=>document.querySelector('#editor').contentDocument.title.includes('Demo conveyor'));
    await p.waitForTimeout(1400);

    const tabs = ['Pages','Devices','Connections','Cables','Strips','PLC','Unplaced','Layers','Review'];
    const targets = [['Insert',110], ...tabs.map((name,i)=>[name,146+24*i])];
    for (const [width,height] of [[1440,1000],[540,810]]) {
      await p.setViewportSize({width,height});
      await p.waitForTimeout(1100);
      const bounds = await c.boundingBox();
      const click = async (x,y) => {
        await p.mouse.click(bounds.x+x,bounds.y+y);
        await p.waitForTimeout(500);
      };
      // The drawing uses WebGL. Inspect the composited screenshot without
      // injecting hooks or changing the renderer's preserveDrawingBuffer.
      const capture = async name => {
        await p.mouse.move(bounds.x+88,bounds.y+93);
        await p.waitForTimeout(350);
        const image = await p.screenshot({path:`evidence/edge-${width}-${name}.png`});
        assert.deepEqual(await c.boundingBox(),bounds);
        return p.evaluate(async ({png,bounds,ys})=>{
          const bitmap = await createImageBitmap(new Blob([Uint8Array.from(atob(png),c=>c.charCodeAt(0))],{type:'image/png'}));
          const surface = new OffscreenCanvas(bounds.width,bounds.height);
          const ctx = surface.getContext('2d',{willReadFrequently:true});
          ctx.drawImage(bitmap,-bounds.x,-bounds.y);
          bitmap.close();
          const pixels = (x,y,w,h)=>ctx.getImageData(x,y,w,h).data;
          const signature = (x,y,w,h)=>pixels(x,y,w,h).reduce((a,v)=>Math.imul(a^v,16777619),2166136261);
          // Check ink rather than an exact icon colour, since active tabs highlight.
          const iconInk = ys.map(y=>{
            const d = pixels(3,y-8,15,16);
            let ink = 0;
            for(let i=0;i<d.length;i+=4) if(d[i]<150) ink++;
            return ink;
          });
          return {iconInk, title:signature(26,79,161,22), drawing:signature(bounds.width-174,172,140,237)};
        },{png:image.toString('base64'),bounds,ys:[86,...targets.map(t=>t[1])]});
      };
      const before = await capture('initial');
      const titles = new Set();
      for(const [name,y] of targets) {
        await click(10,y);
        const view = await capture(name);
        assert.equal(view.drawing,before.drawing,name+' shifted the drawing');
        assert.notEqual(view.title,before.title,name+' failed to open');
        assert(!titles.has(view.title),name+' did not switch');
        titles.add(view.title);
        assert(view.iconInk.every(n=>n>2),name+' obscured the strip '+view.iconInk);
      }
      await click(10,338);
      assert.equal((await capture('toggle')).title,before.title);
      await click(10,194);
      const connections = await capture('open');
      const right = 22+(width===1440?300:260);
      await click(right-41,93);
      await click(width-100,390);
      assert.equal((await capture('pinned')).title,connections.title);
      await click(right-41,93);
      await p.mouse.move(bounds.x+width-100,bounds.y+390);
      await p.waitForTimeout(850);
      assert.equal((await capture('unpinned')).title,before.title);
      await click(10,194);
      await click(right-41,93);
      await click(10,146);
      const pages = await capture('switch');
      assert.notEqual(pages.title,connections.title);
      assert.notEqual(pages.title,before.title);
      await click(right-17,93);
      const closed = await capture('closed');
      assert.equal(closed.title,before.title);
      assert.equal(closed.drawing,before.drawing);
      await click(10,194);
      await click(right-41,93);
      await p.mouse.move(bounds.x+width-100,bounds.y+390);
      await p.keyboard.press('Escape',{delay:80});
      await p.waitForTimeout(650);
      assert.equal((await capture('escape')).title,before.title);
      await click(width-65,bounds.height-25);
      await click(width-116,bounds.height-135);
      const hidden = await capture('hidden');
      assert.equal(hidden.drawing,before.drawing,'Hide all shifted the drawing');
      assert(hidden.iconInk.every(n=>n===0),'Hide all left an icon visible');
      await click(width-65,bounds.height-25);
      await click(width-116,bounds.height-110);
      const restored = await capture('restored');
      assert.equal(restored.drawing,before.drawing,'Restore all shifted the drawing');
      assert.deepEqual(restored.iconInk,before.iconInk);
      console.log('PASS',width,'all ten panels, toggle, pin, unpin, switch, close, Escape, Hide all and Restore all, fixed drawing');
    }
    const last = await c.boundingBox();
    await p.mouse.click(last.x+10,last.y+194);
    await p.waitForTimeout(800);
    await p.mouse.click(last.x+10,last.y+86);
    await p.waitForTimeout(900);
    await p.waitForFunction(()=>!document.querySelector('#editor').contentDocument.title.includes('Demo conveyor'));
    await p.screenshot({path:'evidence/edge-new.png'});
    assert.deepEqual(errors,[]);
  } finally { await b.close(); }
})().catch(err=>{console.error(err);process.exitCode=1;});
