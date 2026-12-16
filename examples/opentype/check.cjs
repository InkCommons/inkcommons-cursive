// Run with Playwright available to Node after packaging the offline study.
const assert = require('node:assert/strict');
const path = require('node:path');
const {pathToFileURL} = require('node:url');
const {chromium} = require('playwright');

async function check(browser) {
  const page = await browser.newPage({viewport: {width: 1100, height: 980}, reducedMotion: 'reduce'});
  const errors = [];
  page.on('pageerror', error => errors.push(error.message.slice(0, 200)));
  page.on('request', request => {
    if (!request.url().startsWith('file:')) errors.push(request.url().slice(0, 100));
  });
  const dir = path.join(__dirname, '../../target/gesture');
  await page.goto(pathToFileURL(path.join(dir, 'inkcommons-harfrust.html')).href);
  await page.waitForSelector('#play:enabled');
  const input = page.locator('#sample');
  const labels = id => page.locator('#' + id + ' span').allTextContents();
  assert.equal(await page.textContent('#count'), '10 glyphs');
  assert.equal(await page.textContent('#strokes'), '2 strokes');
  await page.screenshot({path: path.join(dir, 'preview.png'), fullPage: true});

  const first = await labels('glyphs');
  const ink = () => page.locator('#ink').evaluate(canvas => canvas.toDataURL());
  const initial = await ink();
  await input.fill('InkCommons écrit.');
  assert.deepEqual((await labels('glyphs')).slice(0, first.length), first);
  await input.fill('InkCommons');
  await page.click('#next');
  assert.notDeepEqual(await labels('glyphs'), first);
  assert(initial !== await ink());
  await page.fill('#seed', '1');
  await page.locator('#seed').press('Enter');
  assert.deepEqual(await labels('glyphs'), first);
  assert(initial === await ink());
  await page.selectOption('#examples', 'mille millimètres');
  const samples = new Set();
  for (const style of ['Regular', 'Compact', 'Open', 'Mixed']) {
    await page.getByText(style, {exact: true}).click();
    assert.equal(await page.isDisabled('#next'), style !== 'Mixed');
    samples.add(await ink());
    const glyphs = await labels('glyphs');
    assert.equal(glyphs[2] !== glyphs[3], style === 'Mixed');
    await page.locator('#ink').screenshot({path: path.join(dir, style.toLowerCase() + '.png')});
  }
  assert.equal(samples.size, 4);

  await page.selectOption('#examples', 'ChatGPT répond.');
  const sentence = await labels('glyphs');
  await page.screenshot({path: path.join(dir, 'chat.png'), fullPage: true});
  await page.selectOption('#capitals', '3');
  const plain = await labels('glyphs');
  assert.notEqual(sentence[0], plain[0]);
  assert.deepEqual(sentence.slice(4, 7), plain.slice(4, 7));
  await page.selectOption('#capitals', '0');
  await input.fill('lit');
  assert.equal(await page.textContent('#count'), '2 glyphs');
  assert.deepEqual(await labels('steps'), ['body', 'dot', 'bar']);
  await page.uncheck('#liga');
  assert.equal(await page.textContent('#count'), '3 glyphs');
  await page.selectOption('#timing', 'letter');
  assert.deepEqual(await labels('steps'), ['body', 'dot', 'body', 'bar']);
  await page.check('#liga');
  await page.selectOption('#timing', 'word');
  await input.fill('e\u0301te\u0301 lit');
  assert.deepEqual(await labels('steps'), ['body', 'accent', 'bar', 'accent', 'body', 'dot', 'bar']);
  for (const text of ['', '☃', 'aΩ']) {
    await input.fill(text);
    assert(await page.isDisabled('#play'));
    assert.equal(await page.textContent('#glyphs'), '');
    assert.equal(await page.locator('#ink').evaluate(c => c.width), 0);
  }

  await page.emulateMedia({reducedMotion: 'no-preference'});
  await input.fill('');
  await input.pressSequentially('li');
  await page.waitForFunction(() => document.getElementById('play').textContent === 'Pause');
  await page.click('#play');
  const fraction = await page.locator('#seek').evaluate(s => s.valueAsNumber / s.max);
  assert(fraction > 0 && fraction < 1);
  await page.emulateMedia({reducedMotion: 'reduce'});
  await page.setViewportSize({width: 380, height: 890});
  await page.selectOption('#examples', 'Un cœur à l’œuvre');
  await page.waitForFunction(() => document.querySelector('#sheet').scrollWidth > innerWidth);
  await page.screenshot({path: path.join(dir, 'small.png'), fullPage: true});
  assert(await page.evaluate(() => document.body.scrollWidth <= innerWidth));
  await input.fill('Été à Paris ! '.repeat(8));
  await page.locator('#seek').evaluate(s => {
    s.value = s.max;
    s.dispatchEvent(new Event('input'));
  });
  assert(await page.locator('#sheet').evaluate(s => s.scrollLeft > 0));
  assert.deepEqual(errors, []);
  console.log('Offline study passed in Chromium', browser.version());
}

(async () => {
  const browser = await chromium.launch();
  try { await check(browser); } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
