const assert = require('node:assert/strict');
const fs = require('node:fs');

// Real egui canvas inputs and genuine native .oec downloads; no model mocks.
module.exports = async function nativeStudioChecks(page, report) {
  await page.setViewportSize({width:1440,height:1000});
  const frame = page.frameLocator('#editor');
  const canvas = frame.locator('canvas');
  await canvas.waitFor({timeout:120000});
  await frame.locator('#loading').waitFor({state:'detached',timeout:120000});
  await canvas.click({position:{x:700,y:230}});
  await page.waitForFunction(()=>document.querySelector('#editor').contentDocument.title.includes('Demo conveyor'),null,{timeout:60000});
  async function save() {
    await canvas.click({position:{x:700,y:650}});
    const pending = page.waitForEvent('download',{timeout:30000});
    await canvas.press('Control+s',{delay:100});
    const download = await pending;
    assert(download.suggestedFilename().endsWith('.oec'));
    let raw = '';
    for await (const chunk of await download.createReadStream()) raw += chunk;
    return {raw,project:JSON.parse(raw)};
  }
  const original = await save();
  assert.equal(original.project.format,8);
  assert.equal(original.project.info.name,'Demo conveyor');
  assert.equal(original.project.pages.length,8);
  assert.equal(original.project.parts.length,33);
  assert.equal(original.project.layout.enclosures[0].depth,250);
  const bounds = await canvas.boundingBox();
  await canvas.click({position:{x:30,y:26}});
  await page.screenshot({path:'evidence/native-floating-file-menu.png'});
  await page.mouse.move(900,800);
  await page.waitForTimeout(350);
  assert.deepEqual(await canvas.boundingBox(),bounds);
  await canvas.click({position:{x:1375,y:bounds.height-26}});
  await canvas.click({position:{x:1325,y:bounds.height-134}});
  await page.screenshot({path:'evidence/native-hide-all.png'});
  assert.deepEqual(await canvas.boundingBox(),bounds);
  await canvas.click({position:{x:1375,y:bounds.height-26}});
  await canvas.click({position:{x:1330,y:bounds.height-109}});
  await page.screenshot({path:'evidence/native-restored.png'});
  assert.deepEqual(await canvas.boundingBox(),bounds);
  const restored = await save();
  assert.deepEqual(restored.project.pages,original.project.pages);
  assert.deepEqual(restored.project.parts,original.project.parts);
  assert.deepEqual(restored.project.layout.enclosures,original.project.layout.enclosures);

  // Native command search selects the existing panel editor, 3D view and properties.
  async function command(query, down = 0) {
    await canvas.click({position:{x:700,y:650}});
    await canvas.press('Control+Shift+p',{delay:100});
    await page.waitForTimeout(500);
    await page.keyboard.type(query,{delay:100});
    await page.waitForTimeout(500);
    for (let i=0; i<down; i++) await page.keyboard.press('ArrowDown',{delay:100});
    await page.keyboard.press('Enter',{delay:100});
    await page.waitForTimeout(350);
  }
  await command('Panel layout');
  await command('3D view',1);
  await command('Layout properties');
  await page.screenshot({path:'evidence/native-actual-3d-before.png'});
  // The actual field position is checked against the reviewed 1440px native UI.
  await canvas.dblclick({position:{x:1290,y:277}});
  await page.keyboard.press('Control+a',{delay:100});
  await page.keyboard.insertText('300');
  await page.keyboard.press('Enter',{delay:100});
  const updated = await save();
  assert.equal(updated.project.layout.enclosures[0].depth,300);
  assert.equal(updated.project.layout.enclosures[0].width,600);
  assert.equal(updated.project.layout.enclosures[0].height,800);
  assert.deepEqual(updated.project.pages,original.project.pages);
  assert.deepEqual(updated.project.parts,original.project.parts);
  await page.screenshot({path:'evidence/native-actual-3d-depth300.png'});
  fs.writeFileSync('evidence/native-demo-depth300.oec',updated.raw);
  const prior = await page.locator('#editor').getAttribute('src');
  await page.locator('.studio-bar a[href="#home"]').click();
  await page.locator('#cinema-stage').waitFor();
  await page.locator('.cinema-enter').click();
  assert.equal(await page.locator('#editor').getAttribute('src'),prior);
  assert.equal((await save()).project.layout.enclosures[0].depth,300);
  await page.reload();
    await page.locator('#resume-workspace').click();
    await page.locator('#status[data-copy=ready]').waitFor({state:'attached',timeout:120000});
  await frame.locator('#loading').waitFor({state:'detached',timeout:120000});
  await canvas.waitFor();
  await canvas.evaluate((target,raw)=>{
    const transfer = new DataTransfer();
    transfer.items.add(new File([raw],'Demo conveyor.oec',{type:'application/octet-stream'}));
    for (const type of ['dragenter','dragover','drop']) target.dispatchEvent(new DragEvent(type,{bubbles:true,cancelable:true,dataTransfer:transfer}));
  },updated.raw);
  await page.waitForFunction(()=>document.querySelector('#editor').contentDocument.title.includes('Demo conveyor'));
  const reopened = await save();
  assert.equal(reopened.project.layout.enclosures[0].depth,300);
  assert.deepEqual(reopened.project.pages,original.project.pages);
  assert.deepEqual(reopened.project.parts,original.project.parts);
  report.checks.push('Actual rebuilt native Studio: fixed canvas through floating menus and Hide/Restore; genuine 3D cabinet Depth250→300mm, format8 export/reopen, unchanged8pages/33parts and cabinet600×800mm; mounted editor retained through home navigation.');
};
