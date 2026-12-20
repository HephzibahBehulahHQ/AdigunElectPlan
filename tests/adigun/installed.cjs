const assert = require('node:assert/strict');
const { chromium } = require('playwright');

(async () => {
  const base = new URL('/', process.argv[2] || 'http://127.0.0.1:4573/').href;
  const ctx = await chromium.launchPersistentContext('', {
    executablePath: process.env.CHROMIUM_PATH || '/usr/bin/chromium',
    viewport: null,
    headless: false,
    args: ['--ozone-platform=headless', '--enable-unsafe-swiftshader', '--window-size=1440,1000']
  });
  const control = await ctx.browser().newBrowserCDPSession();
  try {
    const page = await ctx.newPage();
    await page.goto(base);
    const cdp = await ctx.newCDPSession(page);
    const info = await cdp.send('Page.getAppManifest');
    assert.deepEqual(info.errors, []);
    assert.equal(info.manifest.startUrl, base + '#studio');
    assert.deepEqual((await cdp.send('Page.getInstallabilityErrors')).installabilityErrors, []);
    await control.send('PWA.install', {manifestId: base, installUrlOrBundleUrl: base});
    await control.send('PWA.changeAppUserSettings', {manifestId: base, displayMode: 'standalone'});
    for (const offline of [false, true]) {
      await ctx.setOffline(offline);
      const opening = ctx.waitForEvent('page');
      await control.send('PWA.launch', {manifestId: base});
      const app = await opening;
      await app.waitForURL(base + '#studio');
      assert.ok(await app.evaluate(() => matchMedia('(display-mode: standalone)').matches));
      if (offline) {
        await app.locator('#temporary-workspace').waitFor();
        assert.equal(await app.locator('#editor').getAttribute('src'), null);
        await app.locator('#temporary-workspace').click();
        assert.equal(await app.locator('#editor').getAttribute('src'), 'studio/#temporary');
      }
      await app.locator('#status[data-copy=ready]').waitFor({timeout: 100000});
      await app.frameLocator('#editor').locator('#openecraft_canvas').click({position:{x:620,y:270}});
      await app.waitForFunction(() => !!navigator.serviceWorker.controller, null, {timeout: 90000});
      const assets = await app.evaluate(async () => {
        const name = (await caches.keys()).find(key => key.startsWith('adigunelectplan-studio-'));
        const cache = await caches.open(name);
        return (await cache.keys()).map(request => new URL(request.url).pathname);
      });
      assert.ok(assets.some(path => path.endsWith('.wasm')));
      assert.ok(assets.every(path => !/^\/(projects|parts|account|auth)\b|\.(oec|zip|webm|mp4)$/i.test(path)));
      console.log('Standalone Studio ready', {offline, publicFiles: assets.length});
      if (offline) {
        await app.locator('.studio-bar a[href="#home"]').first().click();
        await app.locator('#cinema-stage').waitFor({state:'visible'});
        await app.goto(base);
        await app.reload();
        await app.waitForURL(base + '#studio');
      }
      await app.close();
    }
  } finally {
    await control.send('PWA.uninstall', {manifestId:base}).catch(() => {});
    await ctx.close();
  }
})().catch(err => {console.error(err); process.exitCode = 1;});
