// The correction page of an entry in Chromium (ticket 10): from the entry
// page two clicks and one text, by keyboard only, without JavaScript; the
// fastest path in seconds; a refused form that keeps the text and moves
// the focus; a trap that a script fills, then a send again; the layout at
// 320, 390 and 1440 px at the text sizes A+ (the default) and A++, with the field and the
// Send button visible on a phone without a scroll; and the contrast of
// every text of the page. Needs the Worker over https with Mailpit
// (scripts/accounts-browser.sh); skipped over http.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { mkdirSync } from 'node:fs';
import { BASE, MAILPIT, clientAddress, launch, openPage } from './helpers.mjs';

const https = BASE.startsWith('https://');
const SHOTS = process.env.SCREENSHOT_DIR;
const ID = 'rcha-it-001296'; // a definition of the median length (135 characters)
const ENTRY = `/entry/${ID}`;
const SUGGEST = `${ENTRY}/suggest`;
const STAMP_AGE_MS = 3000; // the shortest age of a stamp (forms, StampPolicy::DEFAULT)
let browser;
before(async () => { browser = await launch(); if (SHOTS) mkdirSync(SHOTS, { recursive: true }); });
after(async () => { await browser.close(); });

/** A page of a client of its own (the limits count each client). */
async function client(options = {}) {
  const opened = await openPage(browser, options);
  await opened.page.setExtraHTTPHeaders({ 'CF-Connecting-IP': clientAddress() });
  return opened;
}

/** The id of the focused element, after Chromium applied `autofocus`. */
async function focusedId(page, want) {
  await page.waitForFunction((id) => document.activeElement?.id === id, want, { timeout: 2000 }).catch(() => {});
  return page.evaluate(() => document.activeElement?.id ?? '');
}

/** Waits until the stamp of the page that loaded at `loadedAt` is ripe. */
async function ripe(loadedAt) {
  const left = loadedAt + STAMP_AGE_MS + 150 - Date.now();
  if (left > 0) await new Promise((r) => setTimeout(r, left));
}

const thanks = (page) => page.locator('h1:has-text("Thank you")');

test('two clicks and one text: the fastest path, and the email arrives once', { skip: !https }, async () => {
  const { page, context } = await client({ viewport: { width: 390, height: 844 } });
  await page.goto(`${BASE}${ENTRY}`);
  const marker = `Fastest ${randomUUID()}`; // unique, also when two runs start together
  const start = Date.now();
  await page.getByRole('link', { name: 'Suggest a correction' }).click(); // click 1
  await page.waitForURL(`${BASE}${SUGGEST}`);
  const loadedAt = Date.now();
  assert.equal(await focusedId(page, 'message-text'), 'message-text', 'the cursor is in the field');
  await page.keyboard.type(marker); // the one text
  await ripe(loadedAt);
  await page.getByRole('button', { name: 'Send' }).click(); // click 2
  await thanks(page).waitFor();
  const seconds = (Date.now() - start) / 1000;
  console.log(`fastest path, first click to "Thank you": ${seconds.toFixed(2)} s`);
  assert.ok(seconds < 6, `${seconds} s`);
  await page.waitForFunction((href) => document.activeElement?.getAttribute('href') === href, ENTRY, { timeout: 2000 });
  await new Promise((r) => setTimeout(r, 1000));
  const found = (await fetch(`${MAILPIT}/api/v1/search?query=${encodeURIComponent(`"${marker}"`)}`).then((r) => r.json())).messages ?? [];
  assert.equal(found.length, 1, 'one email');
  assert.match(found[0].Subject, new RegExp(`^\\[Inkoranyamuga\\] Correction: .+ \\(${ID}\\)$`));
  await context.close();
});

test('by keyboard only, from the entry page', { skip: !https }, async () => {
  const { page, context } = await client({ viewport: { width: 1440, height: 900 } });
  await page.goto(`${BASE}${ENTRY}`);
  let tabs = 0;
  while (await page.evaluate(() => document.activeElement?.textContent?.trim()) !== 'Suggest a correction') {
    await page.keyboard.press('Tab');
    tabs += 1;
    assert.ok(tabs < 40, 'the link is reached with Tab');
  }
  await page.keyboard.press('Enter');
  await page.waitForURL(`${BASE}${SUGGEST}`);
  const loadedAt = Date.now();
  assert.equal(await focusedId(page, 'message-text'), 'message-text');
  await page.keyboard.type('Keyboard: the French term has a typo.');
  await ripe(loadedAt);
  await page.keyboard.press('Tab'); // the email field
  assert.equal(await focusedId(page, 'message-email'), 'message-email');
  await page.keyboard.press('Tab'); // the Send button
  assert.equal(await focusedId(page, 'message-send'), 'message-send');
  await page.keyboard.press('Enter');
  await thanks(page).waitFor();
  await context.close();
});

test('without JavaScript', { skip: !https }, async () => {
  const { page, context } = await client({ javaScriptEnabled: false });
  await page.goto(`${BASE}${ENTRY}`);
  await page.getByRole('link', { name: 'Suggest a correction' }).click();
  await page.waitForURL(`${BASE}${SUGGEST}`);
  const loadedAt = Date.now();
  await page.fill('#message-text', 'No script: typo.');
  await page.fill('#message-email', 'Reader@Example.org');
  await ripe(loadedAt);
  await page.click('#message-send');
  await thanks(page).waitFor();
  assert.ok(await page.locator('a.text-link', { hasText: /^Back to / }).isVisible());
  await context.close();
});

test('a refused form keeps the text, says what to do and moves the focus', { skip: !https }, async () => {
  const { page, context } = await client();
  await page.goto(`${BASE}${SUGGEST}`);
  await page.fill('#message-text', 'Too fast, kept.');
  await page.click('#message-send'); // within 3 seconds
  await page.getByRole('alert').filter({ hasText: 'You sent this very fast, so it is not sent yet.' }).waitFor();
  const loadedAt = Date.now();
  assert.equal(await page.inputValue('#message-text'), 'Too fast, kept.');
  assert.equal(await focusedId(page, 'message-send'), 'message-send', 'the action is to send again');
  assert.equal(await page.getAttribute('#message-send', 'aria-describedby'), 'message-notice');
  await ripe(loadedAt);
  await page.keyboard.press('Enter');
  await thanks(page).waitFor();
  // A field problem: the focus is on the field, its text says what to do.
  await page.goto(`${BASE}${SUGGEST}`);
  const again = Date.now();
  await page.fill('#message-text', 'Bad address, kept.');
  await page.fill('#message-email', 'a@b');
  await ripe(again);
  await page.click('#message-send');
  await page.locator('#message-email-error').waitFor();
  assert.equal(await focusedId(page, 'message-email'), 'message-email');
  assert.equal(await page.getAttribute('#message-email', 'aria-invalid'), 'true');
  assert.equal(await page.inputValue('#message-text'), 'Bad address, kept.');
  await context.close();
});

test('a trap that a script fills is refused, and the form is sent again', { skip: !https }, async () => {
  const { page, context } = await client();
  await page.goto(`${BASE}${SUGGEST}`);
  const loadedAt = Date.now();
  assert.equal(await page.locator('input[name="extra_details"]').isVisible(), false, 'the trap is hidden');
  await page.fill('#message-text', 'Trap: kept.');
  await page.evaluate(() => { document.querySelector('input[name="extra_details"]').value = 'filled by a script'; });
  await ripe(loadedAt);
  await page.click('#message-send');
  await page.getByRole('alert').filter({ hasText: 'Your message is not sent yet. Send it again.' }).waitFor();
  const refusedAt = Date.now();
  assert.equal(await page.inputValue('#message-text'), 'Trap: kept.');
  assert.equal(await page.inputValue('input[name="extra_details"]'), '', 'an empty trap');
  if (SHOTS) await page.screenshot({ path: `${SHOTS}/suggest-refused-large-1440.png`, fullPage: true });
  await ripe(refusedAt);
  await page.click('#message-send');
  await thanks(page).waitFor();
  await context.close();
});

/** The contrast of the text of `selector` on the colour behind it. */
async function contrasts(page, selectors) {
  return page.evaluate((list) => {
    const rgb = (text) => text.match(/[\d.]+/g).map(Number);
    const lum = ([r, g, b]) => {
      const c = [r, g, b].map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; });
      return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    };
    // Without a colour of its own, an element stands on --background.
    const probe = document.createElement('i');
    probe.style.color = 'var(--background)';
    document.body.append(probe);
    const page = rgb(getComputedStyle(probe).color).slice(0, 3);
    probe.remove();
    const ground = (e) => {
      for (let n = e; n; n = n.parentElement) {
        const c = rgb(getComputedStyle(n).backgroundColor);
        if (c.length < 4 || c[3] === 1) return c.slice(0, 3);
      }
      return page;
    };
    return list.flatMap((s) => [...document.querySelectorAll(s)].map((e) => {
      const [a, b] = [lum(rgb(getComputedStyle(e).color)), lum(ground(e))];
      return [s, (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)];
    }));
  }, selectors);
}

/** The height of the area that clicks `link`, in CSS px of the page: it
 * can be larger than the link (::before of .suggest-link). */
async function target(link) {
  return link.evaluate((a) => {
    // elementFromPoint finds only what is in the window: the link and its
    // edges go to the middle of it.
    a.scrollIntoView({ block: 'center' });
    const box = a.getBoundingClientRect();
    const x = box.left + box.width / 2;
    const hits = (y) => a.contains(document.elementFromPoint(x, y));
    let top = box.top;
    while (hits(top - 0.25)) top -= 0.25;
    let bottom = box.bottom;
    while (hits(bottom + 0.25)) bottom += 0.25;
    return Math.round((bottom - top) / parseFloat(getComputedStyle(document.documentElement).zoom));
  });
}

const TEXTS = ['.suggest-title', '.suggest-headword', '.suggest-id', '.suggest-facts dt', '.suggest-facts dd',
  '.suggest-definition', '.field-label', '.required-tag', '.field-hint', '.form-note', '.button-send', '.back-link'];

for (const size of ['large', 'larger']) {
  for (const width of [320, 390, 1440]) {
    test(`at ${width} px at text size ${size}: no overflow, a visible link and form, contrast`, { skip: !https }, async () => {
      const { page, context, errors } = await client({ viewport: { width, height: width === 1440 ? 900 : 844 } });
      await page.addInitScript((t) => localStorage.setItem('font-size-level', t), size);
      const wide = () => page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
      await page.goto(`${BASE}${ENTRY}`);
      assert.equal(await wide(), false, 'the entry page fits');
      const link = page.getByRole('link', { name: 'Suggest a correction' });
      const height = await target(link);
      assert.ok(height >= 44, `the target of the link is ${height} px high`);
      // The gap in CSS pixels: the boxes are in screen pixels, which the text size zooms.
      const gap = await link.evaluate((a) => (a.getBoundingClientRect().top
        - document.querySelector('.entry-facts').getBoundingClientRect().bottom)
        / parseFloat(getComputedStyle(document.documentElement).zoom));
      assert.ok(gap >= 0 && gap <= 40, `directly below the facts (${gap} px)`);
      for (const [s, ratio] of await contrasts(page, ['.suggest-link'])) assert.ok(ratio >= 4.5, `${s}: ${ratio.toFixed(2)}`);
      if (SHOTS) await page.screenshot({ path: `${SHOTS}/entry-${size}-${width}.png`, fullPage: true });
      await page.goto(`${BASE}${SUGGEST}`);
      const loadedAt = Date.now();
      assert.equal(await wide(), false, 'the correction page fits');
      const send = await page.locator('#message-send').boundingBox();
      const field = await page.locator('#message-text').boundingBox();
      if (width === 390 && size === 'large') {
        assert.ok(send.y + send.height <= 844, `the Send button ends at ${send.y + send.height} px`);
        assert.ok(field.y + field.height <= 844, 'the field is visible');
      }
      assert.ok(send.height >= 44, 'a 44 px button');
      for (const [s, ratio] of await contrasts(page, TEXTS)) assert.ok(ratio >= 4.5, `${size} ${s}: ${ratio.toFixed(2)}`);
      assert.deepEqual(await page.evaluate(() => window.__csp), [], 'CSP');
      if (SHOTS) await page.screenshot({ path: `${SHOTS}/suggest-${size}-${width}.png`, fullPage: false });
      if (width !== 320) {
        await page.fill('#message-text', `Layout ${size} ${width}`);
        await page.fill('#message-email', 'a@b');
        await ripe(loadedAt);
        await page.click('#message-send');
        await page.locator('#message-email-error').waitFor();
        for (const [s, ratio] of await contrasts(page, ['.notice-bad', '.field-error'])) assert.ok(ratio >= 4.5, `${s}: ${ratio.toFixed(2)}`);
        if (SHOTS) await page.screenshot({ path: `${SHOTS}/suggest-refused-${size}-${width}.png`, fullPage: false });
        const again = Date.now();
        await page.fill('#message-email', '');
        await ripe(again);
        await page.click('#message-send');
        await thanks(page).waitFor();
        assert.equal(await wide(), false, 'the thank-you page fits');
        if (SHOTS) await page.screenshot({ path: `${SHOTS}/suggest-thanks-${size}-${width}.png`, fullPage: false });
      }
      assert.deepEqual(errors.filter((e) => !/status of 4\d\d/.test(e)), []);
      await context.close();
    });
  }
}

test('a long definition opens with details and keeps the form on the first screen', { skip: !https }, async () => {
  const { page, context } = await client({ viewport: { width: 390, height: 844 } });
  await page.goto(`${BASE}/entry/rcha-it-001190/suggest`); // the longest definition
  const details = page.locator('details.suggest-definition');
  assert.equal(await details.getAttribute('open'), null);
  const send = await page.locator('#message-send').boundingBox();
  assert.ok(send.y + send.height <= 844, `the Send button ends at ${send.y + send.height} px`);
  await page.locator('details.suggest-definition summary').click();
  assert.ok(await page.locator('details.suggest-definition p').isVisible());
  assert.ok(await page.getByText('Show less').isVisible());
  if (SHOTS) await page.screenshot({ path: `${SHOTS}/suggest-long-large-390.png`, fullPage: true });
  await context.close();
});
