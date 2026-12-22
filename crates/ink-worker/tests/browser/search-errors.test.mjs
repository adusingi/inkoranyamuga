// The live search when an answer fails: the page never shows the results
// of another search as the answer, says what happened in the live region
// and offers a retry by keyboard. Run: `npm run test:browser`.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, launch, openPage } from './helpers.mjs';

let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

const meta = (page) => page.locator('#results-meta');
const cards = (page) => page.locator('#results .card-title');
const retry = (page) => page.locator('#results [data-search-retry]');

/** Opens `/`, searches "computer" and waits for its results. */
async function afterComputer() {
  const opened = await openPage(browser, { viewport: { width: 1440, height: 900 } });
  const { page } = opened;
  await page.goto(`${BASE}/`);
  await page.locator('[data-search-input]').fill('computer');
  await meta(page).filter({ hasText: /entries for "computer"/ }).waitFor();
  return opened;
}

/** Replaces the search field text with `text`, as a user types it. */
async function retype(page, text) {
  const input = page.locator('[data-search-input]');
  await input.fill('');
  await input.pressSequentially(text);
}

test('429: the old results go and the page says to wait', async () => {
  const { page, context } = await afterComputer();
  await page.route('**/results?q=network', (route) => route.fulfill({ status: 429, body: 'Too Many Requests' }));
  await retype(page, 'network');
  await meta(page).filter({ hasText: /too many requests/i }).waitFor({ timeout: 3000 });
  assert.match(await meta(page).textContent(), /wait a moment/i);
  assert.equal(await cards(page).count(), 0, 'no cards of "computer"');
  assert.ok(await retry(page).isVisible(), 'a retry button');
  assert.equal(new URL(page.url()).search, '?q=network');
  await context.close();
});

test('network failure: the old results go and the page offers a retry', async () => {
  const { page, context } = await afterComputer();
  await page.route('**/results?q=network', (route) => route.abort('failed'));
  await retype(page, 'network');
  await meta(page).filter({ hasText: /search failed/i }).waitFor({ timeout: 3000 });
  assert.equal(await cards(page).count(), 0);
  assert.ok(await retry(page).isVisible());
  await context.close();
});

test('the failure of an older search stays silent', async () => {
  const { page, context } = await afterComputer();
  await page.route('**/results?q=da', async (route) => {
    await new Promise((r) => setTimeout(r, 800));
    await route.fulfill({ status: 500, body: 'error' }).catch(() => {});
  });
  await retype(page, 'da');
  await page.waitForRequest((r) => r.url().endsWith('/results?q=da'));
  await page.locator('[data-search-input]').pressSequentially('ta');
  await meta(page).filter({ hasText: /entries for "data"/ }).waitFor();
  await page.waitForTimeout(1200);
  assert.match(await meta(page).textContent(), /entries for "data"/);
  assert.ok(await cards(page).count() > 0);
  assert.equal(await retry(page).count(), 0);
  await context.close();
});

test('the retry button works by keyboard and the message goes', async () => {
  const { page, context, errors } = await afterComputer();
  let calls = 0;
  await page.route('**/results?q=network', async (route) => {
    calls += 1;
    if (calls === 1) await route.fulfill({ status: 503, body: 'down' });
    else await route.continue();
  });
  await retype(page, 'network');
  await retry(page).waitFor({ timeout: 3000 });
  await retry(page).focus();
  await page.keyboard.press('Enter');
  await meta(page).filter({ hasText: /entries for "network"/ }).waitFor({ timeout: 3000 });
  assert.ok(await cards(page).count() > 0);
  assert.equal(await retry(page).count(), 0, 'the retry button goes');
  assert.ok(!(await meta(page).evaluate((m) => m.classList.contains('is-error'))), 'the error style goes');
  assert.equal(calls, 2);
  assert.deepEqual(await page.evaluate(() => window.__csp), []);
  assert.deepEqual(errors.filter((e) => !/status of 503/.test(e)), []);
  await context.close();
});
