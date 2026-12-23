// The search page in a real browser: live search with JavaScript (pause,
// older answers, address, keystrokes, live region) and the plain GET form
// without it. Run: `npm run test:browser` with the Worker on BASE_URL.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, launch, openPage } from './helpers.mjs';

let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

const meta = (page) => page.locator('#results-meta');
const forQuery = (q) => new RegExp(`entries for "${q}"`);

test('typing waits 250 ms and then sends one request', async () => {
  const { page, context } = await openPage(browser);
  await page.goto(`${BASE}/`);
  const asked = [];
  page.on('request', (r) => { if (new URL(r.url()).pathname === '/results') asked.push(r.url()); });
  const historyBefore = await page.evaluate(() => history.length);
  await page.locator('[data-search-input]').pressSequentially('data', { delay: 60 });
  await page.waitForTimeout(150);
  assert.equal(asked.length, 0, 'no request before the pause ends');
  await assert.doesNotReject(meta(page).filter({ hasText: forQuery('data') }).waitFor());
  assert.deepEqual(asked.map((u) => new URL(u).search), ['?q=data']);
  assert.equal(new URL(page.url()).search, '?q=data', 'the address follows the search');
  assert.equal(await page.evaluate(() => history.length), historyBefore, 'replaceState, not pushState');
  assert.equal(await meta(page).getAttribute('role'), 'status', 'the count is announced');
  await context.close();
});

test('an older answer never replaces a newer one', async () => {
  const { page, context } = await openPage(browser);
  await page.goto(`${BASE}/`);
  // The answer for "da" comes late; the answer for "data" at once.
  await page.route('**/results?q=da', async (route) => {
    await new Promise((r) => setTimeout(r, 1200));
    await route.continue().catch(() => {});
  });
  const input = page.locator('[data-search-input]');
  await input.pressSequentially('da');
  await page.waitForRequest((r) => r.url().endsWith('/results?q=da'));
  await input.pressSequentially('ta');
  await meta(page).filter({ hasText: forQuery('data') }).waitFor();
  await page.waitForTimeout(1500);
  assert.match(await meta(page).textContent(), forQuery('data'));
  await context.close();
});

test('no keystroke is lost while an answer arrives', async () => {
  const { page, context } = await openPage(browser);
  await page.goto(`${BASE}/`);
  await page.route('**/results?**', async (route) => {
    await new Promise((r) => setTimeout(r, 150));
    await route.continue().catch(() => {});
  });
  const input = page.locator('[data-search-input]');
  await input.pressSequentially('data');
  await page.waitForTimeout(300);
  await input.pressSequentially('base', { delay: 40 });
  await meta(page).filter({ hasText: forQuery('database') }).waitFor();
  assert.equal(await input.inputValue(), 'database');
  await context.close();
});

test('a letter and the pager update the results in place', async () => {
  const { page, context, errors } = await openPage(browser, { viewport: { width: 1440, height: 900 } });
  await page.goto(`${BASE}/`);
  await page.locator('[data-letter="A"]:visible').first().click();
  await page.waitForURL(`${BASE}/?letter=A`);
  await meta(page).filter({ hasText: '· A' }).waitFor();
  await page.locator('a[rel="next"]').click();
  await page.waitForURL(`${BASE}/?letter=A&page=2`);
  await page.locator('.pager-label').filter({ hasText: /^2 \// }).waitFor();
  assert.deepEqual(await page.evaluate(() => window.__csp), []);
  assert.deepEqual(errors, []);
  await context.close();
});

test('without JavaScript the search is a GET form with links', async () => {
  const { page, context } = await openPage(browser, { javaScriptEnabled: false, viewport: { width: 1440, height: 900 } });
  await page.goto(`${BASE}/`);
  assert.ok(await page.getByRole('button', { name: 'Search', exact: true }).isVisible(), 'a Search button is shown');
  await page.locator('input[name="q"]').fill('réseau');
  await page.locator('input[name="q"]').press('Enter');
  // The empty domain select is sent too (`&domain=`); the server ignores it.
  await page.waitForURL(/\/\?q=r%C3%A9seau(&domain=)?$/);
  assert.match(await meta(page).textContent(), forQuery('réseau'));
  assert.ok(await page.locator('.card-title').count() > 0);

  await page.goto(`${BASE}/`);
  await page.locator('[data-letter="K"]:visible').first().click();
  await page.waitForURL(`${BASE}/?letter=K`);
  await page.locator('a[rel="next"]').click();
  await page.waitForURL(`${BASE}/?letter=K&page=2`);

  await page.locator('#domain-side').selectOption({ index: 1 });
  await page.locator('.sidebar-domain .nojs-submit').click();
  await page.waitForURL(/[?&]domain=/);
  assert.ok(await page.locator('.card-title').count() > 0);
  await context.close();
});

test('without JavaScript on a phone, the domain and the letters belong to the search', async () => {
  const { page, context } = await openPage(browser, { javaScriptEnabled: false, viewport: { width: 390, height: 844 } });
  await page.goto(`${BASE}/`);
  // The select stands outside the form; its form attribute names it.
  const select = page.locator('.mobile-domain select');
  assert.equal(await select.getAttribute('form'), 'search-form');
  await select.selectOption({ index: 2 });
  const domain = await select.inputValue();
  await page.locator('input[name="q"]').fill('data');
  await page.getByRole('button', { name: 'Search', exact: true }).click();
  await page.waitForURL((url) => url.searchParams.get('domain') === domain && url.searchParams.get('q') === 'data');
  assert.match(await meta(page).textContent(), new RegExp(`· ${domain}`));
  await page.locator('.mobile-letters [data-letter="B"]').click();
  await page.waitForURL(/[?&]letter=B/);
  assert.equal(await page.locator('.mobile-letters [aria-current="true"]').textContent(), 'B');
  await context.close();
});

test('a word to try searches it, with and without JavaScript', async () => {
  for (const javaScriptEnabled of [true, false]) {
    const { page, context } = await openPage(browser, { javaScriptEnabled });
    await page.goto(`${BASE}/`);
    await page.locator('.try-link', { hasText: 'mot de passe' }).click();
    await meta(page).filter({ hasText: forQuery('mot de passe') }).waitFor();
    assert.equal(new URL(page.url()).search, '?q=mot+de+passe');
    assert.equal(await page.locator('[data-search-input]').inputValue(), 'mot de passe');
    // The typed text is marked in the first result: an exact term.
    assert.equal(await page.locator('#results .card').first().locator('mark').first().textContent(), 'Mot de passe');
    await context.close();
  }
});

test('each click on a word to try sends exactly one search', async () => {
  const { page, context } = await openPage(browser);
  const sent = [];
  page.on('request', (r) => { if (new URL(r.url()).pathname === '/results') sent.push(r.url()); });
  await page.goto(`${BASE}/`);
  for (const word of ['computer', 'password', 'software', 'logiciel', 'mudasobwa']) {
    const before = sent.length;
    await page.locator('.try-link', { hasText: word }).click();
    await meta(page).filter({ hasText: forQuery(word) }).waitFor();
    assert.equal(sent.length - before, 1, `one request for "${word}"`);
  }
  await context.close();
});
