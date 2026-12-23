// The Entry ID on an entry page in Chromium: copy by keyboard, the
// "Copied" label and its live region, the fallback when copying fails,
// the page without JavaScript, the layout at 320, 390 and 1440 px, and
// no horizontal scroll at 320 px.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, launch, openPage } from './helpers.mjs';

const ID = 'rcha-it-000001';
const PATH = `/entry/${ID}`;
let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

const button = (page) => page.getByRole('button', { name: 'Copy Entry ID' });
const status = (page) => page.locator('#entry-id-status');

for (const width of [320, 390, 1440]) {
  test(`at ${width} px the Entry ID is the first fact, readable, with a small copy button`, async () => {
    const { page, context } = await openPage(browser, { viewport: { width, height: 900 } });
    await page.goto(`${BASE}${PATH}`);
    const first = page.locator('.entry-facts > .fact').first();
    assert.equal(await first.locator('dt').textContent(), 'Entry ID');
    assert.equal(await first.locator('#entry-id-value').textContent(), ID);
    const colours = await page.evaluate(() => {
      const id = document.getElementById('entry-id-value');
      const probe = document.createElement('span');
      probe.style.color = 'var(--foreground)';
      id.parentElement.append(probe);
      const out = [getComputedStyle(id).color, getComputedStyle(probe).color];
      probe.remove();
      return out;
    });
    assert.equal(colours[0], colours[1], 'the id has the main text colour');
    const box = await button(page).boundingBox();
    const zoom = await page.evaluate(() => parseFloat(getComputedStyle(document.documentElement).zoom));
    // 32 CSS px high (the boxes are in pixels of the screen: the page has a
    // zoom, A+ by default); the target is above 24 px (WCAG 2.5.8).
    assert.ok(Math.abs(box.height / zoom - 32) < 1 && box.width / zoom >= 24, `button ${box.width}×${box.height}`);
    const text = await page.locator('#entry-id-value').boundingBox();
    const label = await first.locator('dt').boundingBox();
    const middle = (b) => b.y + b.height / 2;
    const bottom = (b) => b.y + b.height;
    // Different sizes on one baseline: the boxes end within 2 CSS px.
    assert.ok(Math.abs(bottom(text) - bottom(label)) / zoom <= 2, 'the label stands on the line of the id');
    if (box.y < bottom(text)) {
      assert.ok(Math.abs(middle(box) - middle(text)) <= 1, 'the button is centred on the id');
      assert.ok(box.x >= text.x + text.width, 'the button follows the id');
    } else {
      // The rule of PAGES.md: the button goes below only when the id and
      // the button do not fit on one row (8 px gap).
      const row = await page.locator('.fact-id-value').boundingBox();
      assert.ok(text.width + 8 * zoom + box.width > row.width, `the button wraps only when there is no space (${row.width} px)`);
    }
    const facts = await page.locator('.entry-facts').boundingBox();
    assert.ok(box.x + box.width <= facts.x + facts.width + 0.5, 'the button stays in the card');
    await context.close();
  });
}

test('at 320 px the page has no horizontal scroll', async () => {
  const { page, context } = await openPage(browser, { viewport: { width: 320, height: 800 } });
  await page.goto(`${BASE}${PATH}`);
  const [scroll, client] = await page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
  assert.ok(scroll <= client, `${scroll} > ${client}`);
  await context.close();
});

test('the button copies exactly the id by keyboard, shows "Copied" and says it', async () => {
  const { page, context } = await openPage(browser);
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: BASE });
  await page.goto(`${BASE}${PATH}`);
  // From the Entry ID label: Tab reaches the button.
  await page.locator('#entry-id-value').click();
  await page.keyboard.press('Tab');
  assert.equal(await page.evaluate(() => document.activeElement.getAttribute('aria-label')), 'Copy Entry ID');
  const ring = await button(page).evaluate((b) => {
    const { outlineStyle, outlineWidth } = getComputedStyle(b);
    // Under the zoom of the text size, Chromium snaps the ring to whole
    // pixels of the screen and reports it in CSS px: count screen pixels.
    const zoom = parseFloat(getComputedStyle(document.documentElement).zoom);
    return { outlineStyle, pixels: Math.round(parseFloat(outlineWidth) * zoom) };
  });
  assert.notEqual(ring.outlineStyle, 'none', 'a visible focus ring');
  assert.ok(ring.pixels >= 2, `the ring is ${ring.pixels} px`);
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => document.querySelector('[data-copy-label]').textContent === 'Copied');
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), ID);
  assert.equal(await status(page).textContent(), 'Copied');
  assert.equal(await status(page).getAttribute('role'), 'status');
  // The label comes back; a second copy with Space works again.
  await page.waitForFunction(() => document.querySelector('[data-copy-label]').textContent === 'Copy', null, { timeout: 4000 });
  assert.equal(await status(page).textContent(), '');
  await page.evaluate(() => navigator.clipboard.writeText('other'));
  await page.keyboard.press('Space');
  await page.waitForFunction(() => document.querySelector('[data-copy-label]').textContent === 'Copied');
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), ID);
  await context.close();
});

test('two quick clicks do not keep "Copied" for ever', async () => {
  const { page, context } = await openPage(browser);
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: BASE });
  await page.goto(`${BASE}${PATH}`);
  await button(page).click();
  await page.waitForFunction(() => document.querySelector('[data-copy-label]').textContent === 'Copied');
  await button(page).click();
  await page.waitForFunction(() => document.querySelector('[data-copy-label]').textContent === 'Copy', null, { timeout: 4000 });
  await context.close();
});

for (const [name, init] of [
  ['the clipboard refuses', () => { navigator.clipboard.writeText = () => Promise.reject(new Error('denied')); }],
  ['there is no clipboard', () => { Object.defineProperty(Navigator.prototype, 'clipboard', { get: () => undefined }); }],
]) {
  test(`when ${name}, the id is selected and the live region says so`, async () => {
    const { page, context } = await openPage(browser);
    await page.addInitScript(init);
    await page.goto(`${BASE}${PATH}`);
    await button(page).focus();
    await page.keyboard.press('Enter');
    await page.waitForFunction(() => document.getSelection().toString() !== '');
    assert.equal(await page.evaluate(() => document.getSelection().toString()), ID);
    assert.match(await status(page).textContent(), /^Not copied\. The text is selected/);
    assert.equal(await page.locator('[data-copy-label]').textContent(), 'Copy');
    await context.close();
  });
}

test('without JavaScript there is no button and the id stays visible and selectable', async () => {
  const { page, context } = await openPage(browser, { javaScriptEnabled: false, viewport: { width: 390, height: 800 } });
  await page.goto(`${BASE}${PATH}`);
  assert.equal(await page.locator('.entry-copy').isVisible(), false, 'no dead button');
  const id = page.locator('#entry-id-value');
  assert.ok(await id.isVisible());
  await id.click();
  assert.equal(await page.evaluate(() => document.getSelection().toString()), ID, 'one click selects the id');
  await context.close();
});
