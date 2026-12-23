// The key page in Chromium: the copy button of a new key with and without
// JavaScript, and "Sign out everywhere" with two browsers and an open code
// (review L3). Needs the Worker over https with Mailpit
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
  await third.page.locator('#code[aria-invalid="true"]').waitFor(); // the open code is refused
  const api = await third.context.request.get(`${BASE}/api/terms?q=computer`, { headers: { Authorization: `Bearer ${key}` } });
  assert.equal(api.status(), 200, 'the API key keeps working');
  for (const opened of [first, second, third]) await opened.context.close();
});

test('the copy button copies the new key; without JavaScript the key is selected by keyboard', { skip: !https }, async () => {
  const withScript = await signedIn(browser);
  await withScript.context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: BASE });
  await withScript.page.locator('form[action="/get-api-key"] button.button-block').click();
  const key = await withScript.page.locator('#new-key').inputValue();
  await withScript.page.getByRole('button', { name: 'Copy' }).waitFor(); // it is there with JavaScript
  const button = withScript.page.locator('.key-copy'); // its label changes after the copy
  await withScript.page.waitForLoadState('load');
  await button.focus();
  await withScript.page.keyboard.press('Enter');
  await button.filter({ hasText: '✓' }).waitFor(); // the clipboard is written
  assert.equal(await withScript.page.evaluate(() => navigator.clipboard.readText()), key);
  const cookies = await withScript.context.cookies();
  await withScript.context.close();

  const noScript = await openPage(browser, { javaScriptEnabled: false });
  await noScript.page.setExtraHTTPHeaders({ 'CF-Connecting-IP': clientAddress() });
  await noScript.context.addCookies(cookies.filter((c) => c.name === '__Host-session'));
  await noScript.page.goto(`${BASE}/get-api-key`);
  await noScript.page.locator('form[action="/get-api-key"] button.button-block').click();
  await noScript.page.waitForSelector('#new-key');
  await noScript.page.waitForLoadState('load'); // the style sheet hides the button
  assert.equal(await noScript.page.locator('.key-copy').isVisible(), false, 'no button without JavaScript');
  const field = noScript.page.locator('#new-key');
  await field.focus();
  await noScript.page.keyboard.press('ControlOrMeta+A');
  const selected = await field.evaluate((input) => input.value.slice(input.selectionStart, input.selectionEnd));
  assert.equal(selected, await field.inputValue(), 'the whole key is selected');
  await noScript.context.close();
});
