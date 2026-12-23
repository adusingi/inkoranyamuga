// The frame of every page in a real browser: no CSP violation, a stored
// text size before the first paint, the code tabs by keyboard, the skip
// link and a visible focus ring.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, launch, openPage } from './helpers.mjs';

let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

const PAGES = ['/', '/?q=data', '/entry/rcha-it-000001', '/entry/rcha-it-000001/suggest', '/about', '/contact', '/get-api-key',
  '/api-docs', '/api-docs/reference/get-term', '/api-docs/reference/agents', '/nowhere'];

test('no page breaks the content security policy or logs an error', async () => {
  const { page, context, errors } = await openPage(browser);
  for (const path of PAGES) {
    await page.goto(`${BASE}${path}`);
    await page.waitForLoadState('load');
    assert.deepEqual(await page.evaluate(() => window.__csp), [], path);
  }
  // The 404 page logs its status; nothing else may be logged.
  assert.deepEqual(errors.filter((e) => !/status of 404/.test(e)), []);
  await context.close();
});

test('a stored text size is set before the body exists (no jump)', async () => {
  for (const [stored, want] of [['normal', 'none'], ['larger', 'larger'], [null, 'large'], ['huge', 'large']]) {
    const { page, context } = await openPage(browser);
    await page.addInitScript((value) => {
      if (value) localStorage.setItem('font-size-level', value);
      new MutationObserver((_, observer) => {
        if (!document.body) return;
        window.__atBody = document.documentElement.dataset.fontSize || 'none';
        observer.disconnect();
      }).observe(document, { childList: true, subtree: true });
    }, stored);
    await page.goto(`${BASE}/about`);
    assert.equal(await page.evaluate(() => window.__atBody), want, `stored ${stored}`);
    await context.close();
  }
});

test('A+ is the size without JavaScript, and a stored theme does nothing', async () => {
  const bare = await openPage(browser, { javaScriptEnabled: false });
  await bare.page.goto(`${BASE}/about`);
  assert.equal(await bare.page.evaluate(() => getComputedStyle(document.documentElement).zoom), '1.2');
  await bare.context.close();
  const { page, context } = await openPage(browser);
  await page.addInitScript(() => localStorage.setItem('inkoranyamuga-theme', 'nord'));
  await page.goto(`${BASE}/about`);
  const look = await page.evaluate(() => [document.documentElement.hasAttribute('data-theme'), getComputedStyle(document.body).backgroundColor]);
  assert.deepEqual(look, [false, 'rgb(255, 255, 255)']);
  await context.close();
});

test('the skip link comes first, has a focus ring and skips the header', async () => {
  const { page, context } = await openPage(browser, { viewport: { width: 1440, height: 900 } });
  await page.goto(`${BASE}/about`);
  await page.keyboard.press('Tab');
  const first = await page.evaluate(() => {
    const e = document.activeElement;
    const s = getComputedStyle(e);
    const box = e.getBoundingClientRect();
    return { text: e.textContent, outline: s.outlineStyle, width: s.outlineWidth, top: box.top, left: box.left };
  });
  assert.equal(first.text, 'Skip to content');
  assert.notEqual(first.outline, 'none');
  assert.ok(first.top >= 0 && first.left >= 0, 'the skip link is on screen when focused');
  await page.keyboard.press('Enter');
  await page.keyboard.press('Tab');
  assert.ok(await page.evaluate(() => document.getElementById('main').contains(document.activeElement)),
    'the next Tab is inside the main content');
  await context.close();
});

test('every focusable control shows a focus ring', async () => {
  const { page, context } = await openPage(browser, { viewport: { width: 1440, height: 900 } });
  for (const path of ['/', '/api-docs', '/contact', '/entry/rcha-it-001296/suggest']) {
    await page.goto(`${BASE}${path}`);
    for (let i = 0; i < 40; i += 1) {
      await page.keyboard.press('Tab');
      const ring = await page.evaluate(() => {
        const e = document.activeElement;
        if (e === document.body) return 'end';
        e.getAnimations().forEach((a) => a.finish()); // colour transitions
        const s = getComputedStyle(e);
        // Widths in pixels of the screen: under the zoom of the text size,
        // Chromium snaps them to whole pixels and reports CSS px.
        const zoom = parseFloat(getComputedStyle(document.documentElement).zoom);
        const px = (w) => Math.round(parseFloat(w) * zoom);
        const ring = s.outlineStyle !== 'none' && px(s.outlineWidth) >= 1;
        // Fields show focus with a border in the accent (3:1, see contrast.rs).
        const probe = document.createElement('i');
        probe.style.color = 'var(--accent)';
        e.parentElement.append(probe);
        const accent = getComputedStyle(probe).color;
        probe.remove();
        const border = s.borderTopColor === accent && px(s.borderTopWidth) >= 1;
        // The search field: the ring is on its form, around the round bar.
        const form = e.closest('.search-form');
        const around = form && getComputedStyle(form).outlineStyle !== 'none' && px(getComputedStyle(form).outlineWidth) >= 2;
        return ring || border || around ? 'ok' : `${e.tagName}.${e.className}`;
      });
      if (ring === 'end') break;
      assert.equal(ring, 'ok', `${path}: tab stop ${i + 1}`);
    }
  }
  await context.close();
});

test('code tabs move with the arrow keys, Home and End', async () => {
  const { page, context } = await openPage(browser, { viewport: { width: 1440, height: 900 } });
  await page.goto(`${BASE}/api-docs`);
  const box = page.locator('[data-tabs]').first();
  const tabs = box.locator('[role="tab"]');
  const selected = () => box.locator('[role="tab"][aria-selected="true"]').textContent();
  await tabs.first().focus();
  await page.keyboard.press('ArrowRight');
  assert.equal(await selected(), await tabs.nth(1).textContent());
  assert.equal(await box.locator('[role="tabpanel"]:not([hidden])').count(), 1);
  await page.keyboard.press('End');
  assert.equal(await selected(), await tabs.last().textContent());
  await page.keyboard.press('ArrowRight');
  assert.equal(await selected(), await tabs.first().textContent(), 'the arrows wrap around');
  await page.keyboard.press('Home');
  assert.equal(await selected(), await tabs.first().textContent());
  await context.close();
});
