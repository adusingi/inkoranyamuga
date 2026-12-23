// The entry column of the search page in Chromium (ticket 12): open,
// change, close, Escape, the focus, a failed load, a modifier key, a new
// search, a narrow page, the copy button in the column, "Back" of an entry
// page, the sticky columns at each text size, and no sideways scroll.
// Every wait is for a state, never for a time.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, launch, openPage } from './helpers.mjs';

let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

const WIDE = { viewport: { width: 1440, height: 900 } };
const pane = (page) => page.locator('#entry-pane');
const heading = (page) => pane(page).locator('h2.entry-title');
const result = (page, i) => page.locator('#results [data-entry-link]').nth(i);
const focused = (page) => page.evaluate(() => document.activeElement?.closest('[data-entry-link], #entry-pane h2') ? document.activeElement.textContent : null);

/** `/?q=password` with its results shown. */
async function search(options = WIDE) {
  const opened = await openPage(browser, options);
  await opened.page.goto(`${BASE}/?q=password`);
  return opened;
}

test('a result opens in the column, with aria-current and the focus on the headword', async () => {
  const { page, context, errors } = await search();
  const first = result(page, 0);
  const word = await first.textContent();
  await first.click();
  await heading(page).filter({ hasText: word }).waitFor();
  assert.equal(new URL(page.url()).pathname, '/', 'the search page stays');
  assert.equal(await first.getAttribute('aria-current'), 'true');
  assert.equal(await focused(page), word);
  assert.equal(await page.locator('h1').count(), 1, 'one h1: the column has an h2');
  assert.equal(await pane(page).locator('.suggest-link').getAttribute('href'), `${await first.getAttribute('href')}/suggest`);
  assert.deepEqual(await page.evaluate(() => window.__csp), []);
  assert.deepEqual(errors, []);
  await context.close();
});

test('another result changes the column; ids stay single', async () => {
  const { page, context } = await search();
  await result(page, 0).click();
  await heading(page).waitFor();
  const second = await result(page, 1).textContent();
  await result(page, 1).click();
  await heading(page).filter({ hasText: second }).waitFor();
  assert.equal(await page.locator('[data-entry-link][aria-current]').count(), 1);
  assert.equal(await result(page, 1).getAttribute('aria-current'), 'true');
  assert.equal(await page.locator('[id="entry-id-value"]').count(), 1);
  assert.equal(await page.locator('[id="entry-title"]').count(), 1);
  await context.close();
});

test('Close and Escape close the column and give the focus back to the result', async () => {
  const { page, context } = await search();
  for (const how of ['button', 'Escape']) {
    const link = result(page, 2);
    const word = await link.textContent();
    await link.focus();
    await page.keyboard.press('Enter');
    await heading(page).filter({ hasText: word }).waitFor();
    if (how === 'button') await pane(page).getByRole('button', { name: 'Close' }).click();
    else await page.keyboard.press('Escape');
    await pane(page).waitFor({ state: 'hidden' });
    assert.equal(await focused(page), word, `${how}: the focus is on the result`);
    assert.equal(await page.locator('[data-entry-link][aria-current]').count(), 0, how);
  }
  await context.close();
});

test('the copy button works in the column', async () => {
  const { page, context } = await search();
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: BASE });
  await result(page, 0).click();
  await heading(page).waitFor();
  const id = await pane(page).locator('#entry-id-value').textContent();
  await pane(page).getByRole('button', { name: 'Copy Entry ID' }).click();
  await pane(page).locator('[data-copy-label]').filter({ hasText: 'Copied' }).waitFor();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), id);
  await context.close();
});

test('a failed load goes to the entry page', async () => {
  const { page, context } = await search();
  const href = await result(page, 0).getAttribute('href');
  let refused = false;
  await page.route(`**${href}`, (route) => {
    if (refused) return route.continue();
    refused = true;
    return route.fulfill({ status: 503, body: 'down' });
  });
  await result(page, 0).click();
  await page.waitForURL(`${BASE}${href}`);
  await page.locator('h1.entry-title').waitFor();
  await context.close();
});

test('a click with a modifier key opens the entry page in a new tab', async () => {
  const { page, context } = await search();
  const href = await result(page, 0).getAttribute('href');
  const [tab] = await Promise.all([context.waitForEvent('page'), result(page, 0).click({ modifiers: ['ControlOrMeta'] })]);
  await tab.waitForURL(`${BASE}${href}`);
  assert.equal(await pane(page).isHidden(), true, 'the column stays closed');
  await context.close();
});

test('a new search closes the column', async () => {
  const { page, context } = await search();
  await result(page, 0).click();
  await heading(page).waitFor();
  await page.locator('[data-search-input]').fill('computer');
  await pane(page).waitFor({ state: 'hidden' });
  await page.locator('#results-meta').filter({ hasText: /entries for "computer"/ }).waitFor();
  await context.close();
});

test('on a narrow page a result opens the entry page, and Back returns to the search', async () => {
  // 1100 px at A++ is narrow too: the page is 733 px wide inside the zoom.
  for (const [width, size] of [[390, 'large'], [1100, 'larger']]) {
    const { page, context } = await openPage(browser, { viewport: { width, height: 844 } });
    await page.addInitScript((s) => localStorage.setItem('font-size-level', s), size);
    await page.goto(`${BASE}/`);
    await page.locator('[data-search-input]').fill('password');
    await page.locator('#results-meta').filter({ hasText: /entries for "password"/ }).waitFor();
    const href = await result(page, 0).getAttribute('href');
    await result(page, 0).click();
    await page.waitForURL(`${BASE}${href}`);
    const back = page.locator('[data-back-results]');
    assert.equal(await back.textContent(), 'Back to the results');
    await back.click();
    await page.waitForURL(`${BASE}/?q=password`);
    assert.equal(await page.locator('[data-search-input]').inputValue(), 'password');
    await context.close();
  }
});

test('an entry page opened from elsewhere goes back to the dictionary', async () => {
  const { page, context } = await openPage(browser);
  await page.goto(`${BASE}/about`);
  await page.goto(`${BASE}/entry/rcha-it-000001`);
  const back = page.locator('[data-back-results]');
  assert.deepEqual([await back.textContent(), await back.getAttribute('href')], ['Back', '/']);
  await context.close();
});

test('at each text size: the columns fit, stick below the header and end at the window', async () => {
  for (const width of [1100, 1440]) {
    for (const size of ['normal', 'large', 'larger']) {
      const { page, context } = await openPage(browser, { viewport: { width, height: 800 } });
      await page.addInitScript((s) => localStorage.setItem('font-size-level', s), size);
      await page.goto(`${BASE}/?q=data`);
      const over = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
      assert.ok(over <= 0, `${width} ${size}: ${over} px sideways`);
      const wide = await page.locator('.sidebar-search').isVisible();
      assert.equal(wide, !(width === 1100 && size === 'larger'), `${width} ${size}: the side column`);
      if (!wide) { await context.close(); continue; }
      await result(page, 0).click();
      await heading(page).waitFor();
      await page.mouse.wheel(0, 2000);
      await page.waitForFunction(() => scrollY > 300);
      const boxes = await page.evaluate(() => {
        const box = (s) => document.querySelector(s).getBoundingClientRect();
        return { header: box('.site-header').bottom, side: box('.sidebar-inner'), pane: box('#entry-pane') };
      });
      for (const name of ['side', 'pane']) {
        const b = boxes[name];
        assert.ok(Math.abs(b.top - boxes.header) <= 1, `${width} ${size}: ${name} sticks at ${b.top}, header ends at ${boxes.header}`);
        assert.ok(b.bottom <= 800 + 1, `${width} ${size}: ${name} ends at ${b.bottom}`);
      }
      await context.close();
    }
  }
});
