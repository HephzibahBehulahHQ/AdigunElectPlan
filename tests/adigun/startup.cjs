const assert = require('node:assert/strict');
const {chromium} = require('playwright');
(async () => {
  const b = await chromium.launch({executablePath:process.env.CHROMIUM_PATH || '/usr/bin/chromium',
    args:['--enable-unsafe-swiftshader']});
  try {
    const p = await b.newPage({serviceWorkers:'block'});
    const base = process.argv[2] || 'http://127.0.0.1:4573/';
    await p.route(base+'studio/', route => route.fulfill({status:503,body:'Unavailable'}), {times:1});
    await p.goto(base+'#studio',{waitUntil:'domcontentloaded'});
    await p.getByRole('button',{name:'Studio unavailable. Retry loading'}).click();
    await p.locator('#status[data-copy=ready]').waitFor({state:'attached',timeout:120000});
    await p.frameLocator('#editor').locator('#openecraft_canvas').click({position:{x:700,y:230}});
    await p.goto(base+'studio/',{waitUntil:'commit'});
    await p.waitForURL(base+'#studio');
    await p.locator('#resume-workspace').waitFor();
    assert.equal(await p.locator('#editor').getAttribute('src'), null);
    console.log('PASS old Studio shortcut, editor unavailable, explicit retry, successful native start without service workers');
  } finally { await b.close(); }
})().catch(err=>{console.error(err); process.exitCode = 1;});
