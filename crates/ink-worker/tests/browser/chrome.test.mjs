// The frame of every page in a real browser: no CSP violation, no flash of
// the default theme, the theme switcher and the code tabs by keyboard, the
// skip link and a visible focus ring.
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

test('the stored theme is set before the body exists (no flash)', async () => {
  const { page, context } = await openPage(browser);
  await page.addInitScript(() => {
    localStorage.setItem('inkoranyamuga-theme', 'nord');
    localStorage.setItem('font-size-level', 'large');
    new MutationObserver((_, observer) => {
      if (!document.body) return;
      const root = document.documentElement;
      window.__atBody = `${root.dataset.theme} ${root.dataset.fontSize}`;
      observer.disconnect();
    }).observe(document, { childList: true, subtree: true });
  });
  await page.goto(`${BASE}/about`);
  assert.equal(await page.evaluate(() => window.__atBody), 'nord large');
  await context.close();
});

test('a stored theme that does not exist is ignored', async () => {
  const { page, context } = await openPage(browser);
  await page.addInitScript(() => localStorage.setItem('inkoranyamuga-theme', '"><x'));
  await page.goto(`${BASE}/about`);
  assert.equal(await page.evaluate(() => document.documentElement.dataset.theme), 'mobayilo');
  await context.close();
});

test('the theme switcher works by keyboard', async () => {
  const { page, context } = await openPage(browser, { viewport: { width: 1440, height: 900 } });
  await page.goto(`${BASE}/about`);
  const theme = () => page.evaluate(() => document.documentElement.dataset.theme);
  const dialog = page.locator('#theme-panel');

  await page.keyboard.press('/');
  assert.ok(await dialog.evaluate((d) => d.open), '"/" opens the switcher');
  assert.equal(await page.evaluate(() => document.activeElement.dataset.themeOption), 'mobayilo');
  await page.keyboard.press('ArrowDown');
  const previewed = await theme();
  assert.notEqual(previewed, 'mobayilo', 'arrows preview a theme');
  await page.keyboard.press('Escape');
  // The dialog fires "close" in a later task.
  await page.waitForFunction(() => !document.getElementById('theme-panel').open, null, { timeout: 2000 });
  await page.waitForTimeout(50);
  assert.equal(await theme(), 'mobayilo', 'Escape restores the theme');

  const trigger = page.locator('[data-theme-open]').first();
  await trigger.focus();
  await page.keyboard.press('Enter');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  assert.equal(await theme(), previewed, 'Enter applies the theme');
  assert.equal(await page.evaluate(() => localStorage.getItem('inkoranyamuga-theme')), previewed);
  assert.ok(await trigger.evaluate((b) => b === document.activeElement), 'focus returns to the button');
  assert.ok(await trigger.locator(`[data-theme-label="${previewed}"]`).isVisible(), 'the button names the theme');

  await context.close();
});

test('"/" types a slash in a field and does not open the switcher', async () => {
  const { page, context } = await openPage(browser);
  await page.goto(`${BASE}/`);
  await page.locator('[data-search-input]').focus();
  await page.keyboard.type('a/b');
  assert.equal(await page.locator('[data-search-input]').inputValue(), 'a/b');
  assert.ok(!(await page.locator('#theme-panel').evaluate((d) => d.open)));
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
        const ring = s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) >= 1;
        // Fields show focus with a border in --line-strong (3:1, see contrast.rs).
        const probe = document.createElement('i');
        probe.style.color = 'var(--line-strong)';
        document.body.append(probe);
        const strong = getComputedStyle(probe).color;
        probe.remove();
        const border = s.borderTopColor === strong && parseFloat(s.borderTopWidth) >= 1;
        return ring || border ? 'ok' : `${e.tagName}.${e.className}`;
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
