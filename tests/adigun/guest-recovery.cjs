// Use only the bundled example in an isolated browser context.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');

(async () => {
  const b = await chromium.launch({executablePath: process.env.CHROMIUM_PATH || '/usr/bin/chromium',
    args:['--enable-unsafe-swiftshader']});
  try {
    const p = await b.newPage({viewport:{width:1440,height:1000}});
    const frame = p.frameLocator('#editor');
    const canvas = frame.locator('#openecraft_canvas');
    const ready = async (mode = 'normal') => {
      await p.locator('#status[data-copy=ready]').waitFor({state:'attached',timeout:120000});
      if (mode === 'resume') {
        await canvas.press('Escape');
      } else {
        await canvas.click({position:{x:700,y:230}});
      }
    };
    const exportFile = async () => {
      const file = p.waitForEvent('download',{timeout:45000});
      await canvas.press('Control+s',{delay:120});
      const download = await file;
      assert.match(download.suggestedFilename(),/\.oec$/);
      return JSON.parse(require('node:fs').readFileSync(await download.path()));
    };
    const choose = async mode => {
      await p.reload();
      const button = p.locator('#'+mode+'-workspace');
      await button.waitFor();
      assert.equal(await p.locator('#editor').getAttribute('src'),null);
      assert.ok(!(await p.locator('#workspace').innerText()).includes('Recovery example'));
      await button.click();
      await ready(mode);
    };
    await p.goto((process.argv[2] || 'http://127.0.0.1:4573/')+'#studio');
    await ready();
    const example = await exportFile();
    assert.equal(example.info.name, 'Demo conveyor');
    example.info.name = 'Recovery example';
    await canvas.evaluate((target,raw) => {
      const dataTransfer = new DataTransfer();
      dataTransfer.items.add(new File([raw],'Recovery example.oec',{type:'application/octet-stream'}));
      for(const type of ['dragenter','dragover','drop']) {
        target.dispatchEvent(new DragEvent(type,{bubbles:true,cancelable:true,dataTransfer}));
      }
    },JSON.stringify(example));
    const recovered = () => p.waitForFunction(()=>document.querySelector('#editor').contentDocument.title.includes('Recovery example'),null,{timeout:45000});
    await recovered();
    // Leave an actual unsaved edit for recovery behind the native start menu.
    const click = async (x,y) => {
      await p.mouse.move(x,y);
      await p.mouse.click(x,y);
      await p.waitForTimeout(500);
      await p.screenshot();
    };
    await click(128,126);
    await click(872,160);
    await click(942,179);
    await click(915,561);
    await click(1005,660);
    await p.keyboard.press('Escape');
    // Give native eframe a complete autosave interval in both modes.
    await p.waitForTimeout(33000);
    await choose('temporary');
    await p.waitForTimeout(33000);
    assert.equal((await exportFile()).info.name,'Demo conveyor');
    await choose('resume');
    await recovered();
    const restored = await exportFile();
    assert.equal(restored.info.name,'Recovery example');
    assert.equal(restored.pages[1].shapes.at(-1).kind,'Rect');
    assert.equal(restored.pages[1].shapes.length,(example.pages[1].shapes?.length ?? 0)+1);
    restored.pages[1].shapes = example.pages[1].shapes;
    if (!example.pages[1].shapes) delete restored.pages[1].shapes;
    assert.deepEqual(restored.pages,example.pages);
    console.log('PASS explicit recovery, clean temporary workspace, temporary downloads and intact browser drawing');
  } finally { await b.close(); }
})().catch(err=>{console.error(err); process.exitCode = 1;});
