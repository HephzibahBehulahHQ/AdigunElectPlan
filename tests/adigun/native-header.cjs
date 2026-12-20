const assert = require('node:assert/strict');

// Exercise the genuine egui controls; no replacement DOM or authentication mocks.
module.exports = async function nativeHeaderChecks(page, report) {
  await page.setViewportSize({width:1440,height:1000});
  const frame = page.frameLocator('#editor');
  const canvas = frame.locator('canvas');
  const bounds = await canvas.boundingBox();
  assert.equal(await page.locator('header .preferences').isVisible(),false,'duplicate shell utilities visible in Studio');
  const catalogs = new Map();
  page.on('response', async response => {
    const code = new URL(response.url()).pathname.match(/\/studio\/i18n\/(yo|pcm)\.tsv$/)?.[1];
    if (code && response.ok()) catalogs.set(code, await response.text());
  });
  async function save() {
    await canvas.click({position:{x:700,y:650}});
    const pending = page.waitForEvent('download');
    await canvas.press('Control+s',{delay:100});
    let raw = '';
    for await (const chunk of await (await pending).createReadStream()) raw += chunk;
    return JSON.parse(raw);
  }
  const original = await save();
  for (const [index,code] of ['en','de','yo','pcm'].entries()) {
    await canvas.click({position:{x:1390,y:26}});
    await page.waitForTimeout(150);
    await page.screenshot({path:`evidence/native-language-${code}-menu.png`});
    console.log('Selecting native language',code);
    await canvas.click({position:{x:1360,y:54+index*24}});
    await page.waitForFunction(code => localStorage.getItem('AdigunElectPlan.language') === code,code);
    assert.equal(await page.locator('#language').inputValue(),code);
    if (code === 'yo' || code === 'pcm') {
      await assertEventually(() => assert(catalogs.has(code),'native language catalogue did not load'));
      for (const key of ['File','Save','Help','User','Language','Theme']) {
        assert(catalogs.get(code).split('\n').some(line=>line.startsWith(key+'\t')),'missing native '+code+' '+key);
      }
    }
    await page.keyboard.press('Escape');
    await page.mouse.move(700,750);
    await page.waitForTimeout(300);
    assert.deepEqual(await canvas.boundingBox(),bounds);
    await page.screenshot({path:`evidence/native-header-${code}.png`});
  }
  assert.deepEqual(await save(),original,'language controls modified project data');
  // Preference survives a genuine module reload, including the three-letter code.
  await page.reload();
    await page.locator('#resume-workspace').click();
    await page.locator('#status[data-copy=ready]').waitFor({state:'attached',timeout:120000});
  await frame.locator('#loading').waitFor({state:'detached',timeout:120000});
  assert.equal(await page.locator('#language').inputValue(),'pcm');
  assert.equal(await page.evaluate(()=>localStorage.getItem('AdigunElectPlan.language')),'pcm');
  // All utilities occupy the same first menu row; each opens its real native UI.
  for (const [name,x] of [['account',1415],['language',1390],['theme',1363],['search',1338]]) {
    await canvas.click({position:{x,y:26}});
    await page.waitForTimeout(200);
    await page.screenshot({path:`evidence/native-header-${name}-open.png`});
    assert.deepEqual(await canvas.boundingBox(),bounds);
    await page.keyboard.press('Escape');
    await page.mouse.move(700,750);
  }
  // Return to English using the native menu, including across a narrow viewport.
  await canvas.click({position:{x:1390,y:26}});
  await canvas.click({position:{x:1360,y:54}});
  await page.waitForFunction(()=>localStorage.getItem('AdigunElectPlan.language')==='en');
  await page.keyboard.press('Escape');
  await page.setViewportSize({width:1024,height:768});
  await page.waitForTimeout(300);
  const narrow = await canvas.boundingBox();
  await canvas.click({position:{x:999,y:26}});
  await page.waitForTimeout(200);
  assert.deepEqual(await canvas.boundingBox(),narrow);
  await page.screenshot({path:'evidence/native-header-1024.png'});
  await page.keyboard.press('Escape');
  await page.setViewportSize({width:1440,height:1000});
  report.checks.push('Actual native menu-row account/language/theme/search controls; en/de/yo/pcm selected in the native dropdown, real Yoruba/Pidgin catalogues loaded, same-origin preference persisted through module reload, unchanged canvas and project data. Hosted email/OTP account service is not configured by this release.');
};

async function assertEventually(check) {
  const deadline = Date.now()+30000;
  for (;;) {
    try { check(); return; } catch (error) {
      if (Date.now()>=deadline) throw error;
      await new Promise(resolve=>setTimeout(resolve,150));
    }
  }
}
