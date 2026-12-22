// The key page in Chromium: "Sign out everywhere" with two browsers and
// an open code (review L3). Needs the Worker over https with Mailpit
// (README, "Tests"); skipped over http.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, clientAddress, codeFor, launch, openPage } from './helpers.mjs';
import { askEmail, signedIn, unique } from './account-helpers.mjs';

const https = BASE.startsWith('https://');
let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

test('sign out everywhere ends both browsers and an open code, not the API key', { skip: !https }, async () => {
  const address = unique('everywhere');
  const first = await signedIn(browser, {}, address);
  const second = await signedIn(browser, {}, address);
  // A key, to show that it keeps working.
  await first.page.reload();
  await first.page.locator('form[action="/get-api-key"] button.button-block').click();
  const key = await first.page.locator('#new-key').inputValue();
  // An open code of the same address in a third browser.
  const third = await openPage(browser);
  await third.page.setExtraHTTPHeaders({ 'CF-Connecting-IP': clientAddress() });
  await askEmail(third.page, '', address);
  const openCode = await codeFor(address, 3);

  await first.page.getByRole('button', { name: 'Sign out everywhere' }).focus();
  await first.page.keyboard.press('Enter');
  await first.page.waitForSelector('text=All your browsers are signed out.');

  await second.page.reload();
  assert.ok(await second.page.locator('#key-email').isVisible(), 'the second browser is signed out');
  await first.page.goto(`${BASE}/get-api-key`);
  assert.ok(await first.page.locator('#key-email').isVisible(), 'the first browser is signed out');
  await third.page.fill('#code', openCode);
  await third.page.click('button:has-text("Sign in")');
  assert.ok(await third.page.locator('#code[aria-invalid="true"]').isVisible(), 'the open code is refused');
  const api = await third.context.request.get(`${BASE}/api/terms?q=computer`, { headers: { Authorization: `Bearer ${key}` } });
  assert.equal(api.status(), 200, 'the API key keeps working');
  for (const opened of [first, second, third]) await opened.context.close();
});
