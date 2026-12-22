// The pages of sign-in, keys and contact in Chromium: sign-in and a key by
// keyboard only, the confirm button, the focus after an error, no
// overflow and no CSP violation at 390, 768 and 1440 px in the default
// and a light theme, and the way to the forms on a phone. Needs the
// Worker over https with Mailpit (README, "Tests"); skipped over http.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { BASE, MAILPIT, clientAddress, codeFor, launch, openPage } from './helpers.mjs';

const https = BASE.startsWith('https://');
const SHOTS = process.env.SCREENSHOT_DIR;
let browser;
before(async () => { browser = await launch(); if (SHOTS) mkdirSync(SHOTS, { recursive: true }); });
after(async () => { await browser.close(); });

/** The id of the focused element, after Chromium applied `autofocus`
 * (it does so at a rendering step after the load). */
async function focusedId(page, want) {
  await page.waitForFunction((id) => document.activeElement?.id === id, want, { timeout: 2000 }).catch(() => {});
  return page.evaluate(() => document.activeElement?.id ?? '');
}

const unique = (name) => `${name}.${Date.now()}.${Math.floor(Math.random() * 1e6)}@example.org`;

/** The sign-in link of the newest mail to `to`. */
async function linkFor(to) {
  await codeFor(to); // waits for the mail
  const found = await (await fetch(`${MAILPIT}/api/v1/search?query=${encodeURIComponent(`to:${to}`)}`)).json();
  const message = await (await fetch(`${MAILPIT}/api/v1/message/${found.messages[0].ID}`)).json();
  return message.Text.match(/(https:\/\/\S+\/sign-in\/link\?id=\S+&token=[0-9a-f]{64})/)[1];
}

/** Asks for a sign-in email in `page`; gives the address. */
async function askEmail(page, name) {
  const address = unique(name);
  await page.goto(`${BASE}/get-api-key`);
  await page.fill('#key-email', address);
  await page.click('text=Send sign-in email');
  await page.waitForURL(/\/sign-in\/code/);
  return address;
}

/** A signed-in page of a new account, by the code flow. */
async function signedIn(options = {}) {
  const opened = await openPage(browser, options);
  await opened.page.setExtraHTTPHeaders({ 'CF-Connecting-IP': clientAddress() });
  const address = unique('reader');
  await opened.page.goto(`${BASE}/get-api-key`);
  await opened.page.fill('#key-email', address);
  await opened.page.click('text=Send sign-in email');
  await opened.page.fill('#code', await codeFor(address));
  await opened.page.click('button:has-text("Sign in")');
  await opened.page.waitForURL(`${BASE}/get-api-key`);
  return { ...opened, address };
}

test('sign-in and a new key by keyboard only', { skip: !https }, async () => {
  const { page, context } = await openPage(browser, { viewport: { width: 1440, height: 900 } });
  await page.setExtraHTTPHeaders({ 'CF-Connecting-IP': clientAddress() });
  const address = unique('keyboard');
  await page.goto(`${BASE}/get-api-key`);
  await page.locator('#key-email').focus();
  await page.keyboard.type(address);
  await page.keyboard.press('Enter');
  await page.waitForURL(/\/sign-in\/code/);
  assert.equal(await focusedId(page, 'code'), 'code', 'the code field has the focus');
  await page.keyboard.type(await codeFor(address));
  await page.keyboard.press('Enter');
  await page.waitForURL(`${BASE}/get-api-key`);
  await page.locator('#key-name').focus();
  await page.keyboard.type('laptop');
  await page.keyboard.press('Enter');
  await page.waitForSelector('#new-key');
  assert.equal(await focusedId(page, 'new-key'), 'new-key', 'the new key has the focus');
  assert.match(await page.inputValue('#new-key'), /^ink_live_[A-Za-z0-9_-]{32}$/);
  // Loading the answer again must not replace the key.
  page.once('dialog', (dialog) => dialog.accept());
  await page.reload();
  assert.ok(await page.locator('text=no key was made').isVisible());
  assert.equal(await page.locator('#new-key').count(), 0);
  assert.equal(await focusedId(page, 'key-notice'), 'key-notice');
  await context.close();
});

test('a wrong code puts the focus back on the field with an alert', { skip: !https }, async () => {
  const { page, context } = await openPage(browser);
  await page.setExtraHTTPHeaders({ 'CF-Connecting-IP': clientAddress() });
  const address = unique('wrong');
  await page.goto(`${BASE}/get-api-key`);
  await page.fill('#key-email', address);
  await page.click('text=Send sign-in email');
  const code = await codeFor(address);
  await page.fill('#code', String((Number(code) + 1) % 1000000).padStart(6, '0'));
  await page.click('button:has-text("Sign in")');
  assert.equal(await focusedId(page, 'code'), 'code');
  assert.equal(await page.getAttribute('#code-message', 'role'), 'alert');
  assert.equal(await page.getAttribute('#code', 'aria-invalid'), 'true');
  await context.close();
});

test('the confirm button waits for a user action, and works without JavaScript', { skip: !https }, async () => {
  const { page, context } = await openPage(browser);
  await page.setExtraHTTPHeaders({ 'CF-Connecting-IP': clientAddress() });
  const link = await linkFor(await askEmail(page, 'link'));
  await context.close();
  // Every request from the confirm page (script, styles, the POST, the
  // next page) may carry the origin as Referer, never the address with
  // its link token (Referrer-Policy: strict-origin).
  const referers = [];
  const watch = (page) => page.on('request', async (request) => {
    const referer = (await request.allHeaders()).referer;
    if (referer) referers.push(referer);
  });
  const fresh = await openPage(browser);
  watch(fresh.page);
  await fresh.page.goto(link);
  assert.ok(await fresh.page.locator('#confirm-sign-in').isDisabled(), 'disabled at first');
  await fresh.page.keyboard.press('Shift');
  assert.ok(await fresh.page.locator('#confirm-sign-in').isEnabled(), 'enabled after a key');
  await fresh.context.close();
  // A new confirm page in a browser without JavaScript: the button works.
  const noScript = await openPage(browser, { javaScriptEnabled: false });
  watch(noScript.page);
  await noScript.page.goto(link);
  assert.ok(await noScript.page.locator('#confirm-sign-in').isEnabled(), 'enabled without JavaScript');
  await noScript.page.click('#confirm-sign-in');
  await noScript.page.waitForURL(`${BASE}/get-api-key`);
  assert.ok(await noScript.page.locator('h1:has-text("Your API keys")').isVisible());
  await noScript.context.close();
  // The confirm page sends only the origin; later pages send their own
  // address, which has no query string.
  assert.ok(referers.includes(`${BASE}/`), 'the confirm page sends only the origin');
  for (const referer of referers) assert.ok(!referer.includes('?'), `no query string: ${referer}`);
});

test('a refused contact message keeps the text and moves the focus to the field', { skip: !https }, async () => {
  const { page, context } = await openPage(browser, { javaScriptEnabled: false });
  await page.goto(`${BASE}/contact`);
  await page.fill('#contact-name', 'Uwase');
  await page.fill('#contact-email', 'uwase@example.org');
  await page.fill('#contact-message', 'short');
  // Without JavaScript the browser checks minlength first; skip it to
  // test the server.
  await page.evaluate(() => document.querySelector('.contact-form').setAttribute('novalidate', ''));
  await page.click('text=Send message');
  assert.equal(await page.inputValue('#contact-name'), 'Uwase');
  assert.ok(await page.locator('text=Message must be at least 10 characters.').isVisible());
  await context.close();
  const js = await openPage(browser);
  await js.page.goto(`${BASE}/contact`);
  await js.page.evaluate(() => document.querySelector('.contact-form').setAttribute('novalidate', ''));
  await js.page.fill('#contact-name', 'Uwase');
  await js.page.fill('#contact-email', 'uwase@example.org');
  await js.page.fill('#contact-message', 'short');
  await js.page.click('text=Send message');
  assert.equal(await focusedId(js.page, 'contact-message'), 'contact-message');
  await js.context.close();
});

test('a phone reaches the key page and the contact form by links', async () => {
  const { page, context } = await openPage(browser, { viewport: { width: 390, height: 844 } });
  await page.goto(`${BASE}/`);
  assert.ok(await page.locator('header .nav-cta').isVisible(), 'Get API Key in the header');
  await page.locator('header .nav-cta').click();
  await page.waitForURL(`${BASE}/get-api-key`);
  await page.locator('footer a[href="/contact"]').click();
  await page.waitForURL(`${BASE}/contact`);
  await context.close();
});

/** Fails when the page is wider than the window; saves a screenshot. */
async function look(page, name, width, theme) {
  await page.waitForLoadState('load');
  const wide = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
  assert.equal(wide, false, `${name} at ${width} px in ${theme} overflows`);
  assert.deepEqual(await page.evaluate(() => window.__csp), [], `${name}: CSP`);
  if (SHOTS) await page.screenshot({ path: `${SHOTS}/${name}-${theme}-${width}.png`, fullPage: true });
}

test('no overflow and no CSP violation at three widths in two themes', { skip: !https }, async () => {
  const signed = await signedIn({ viewport: { width: 1440, height: 900 } });
  const cookies = (await signed.context.cookies()).filter((c) => c.name === '__Host-session');
  await signed.context.close();
  for (const theme of ['mobayilo', 'catppuccin-latte']) {
    for (const width of [390, 768, 1440]) {
      const { page, context, errors } = await openPage(browser, { viewport: { width, height: 900 } });
      await page.setExtraHTTPHeaders({ 'CF-Connecting-IP': clientAddress() });
      await page.addInitScript((t) => localStorage.setItem('inkoranyamuga-theme', t), theme);
      for (const [name, path] of [['sign-in', '/get-api-key'], ['link-gone', '/sign-in/link?id=x&token=y'], ['contact', '/contact']]) {
        await page.goto(`${BASE}${path}`);
        await look(page, name, width, theme);
      }
      const link = await linkFor(await askEmail(page, 'shot'));
      await look(page, 'sign-in-code', width, theme);
      await page.goto(link);
      await look(page, 'confirm', width, theme);
      await context.addCookies(cookies);
      await page.goto(`${BASE}/get-api-key`);
      await page.fill('#key-name', `key at ${width}`);
      await page.locator('form[action="/get-api-key"] button.button-block').click();
      await page.waitForSelector('#new-key');
      await look(page, 'keys', width, theme);
      assert.deepEqual(errors.filter((e) => !/status of 4\d\d/.test(e)), []);
      await context.close();
    }
  }
});
