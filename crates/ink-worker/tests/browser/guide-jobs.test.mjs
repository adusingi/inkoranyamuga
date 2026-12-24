// The job pages of the guide in Chromium (ticket 20): a job is a link to
// its own address; after a click the chosen job is in view on a phone and
// on a desktop; the jobs fold on a phone; each fold shows a mark that it
// opens; Copy copies the line; the search form goes to /?q=; the pages work
// without JavaScript and show their focus. Every wait is for a state.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, launch, openPage } from './helpers.mjs';

let browser;
let JOBS = [];
before(async () => {
  browser = await launch();
  const context = await browser.newContext({ ignoreHTTPSErrors: true });
  const sitemap = await (await context.request.get(`${BASE}/sitemap.xml`)).text();
  JOBS = [...sitemap.matchAll(/<loc>[^<]*?(\/guide(?:\/jobs\/[^<]*)?)<\/loc>/g)].map((m) => m[1]);
  await context.close();
});
after(async () => { await browser.close(); });

async function open(path, { width = 1440, js = true } = {}) {
  const opened = await openPage(browser, { viewport: { width, height: width < 600 ? 844 : 900 }, javaScriptEnabled: js });
  await opened.page.goto(`${BASE}${path}`);
  return opened;
}

/** Whether the top of `locator` is inside the window. */
const inView = (locator) => locator.evaluate((e) => {
  const r = e.getBoundingClientRect();
  return r.top >= 0 && r.top < innerHeight - 40;
});

test('seven jobs, each a link to its own address, in the order of the sitemap', async () => {
  assert.equal(JOBS.length, 7, JOBS.join(' '));
  assert.equal(JOBS[0], '/guide');
  const { page, context, errors } = await open('/guide');
  const links = page.locator('.jobs-nav .job-link');
  assert.deepEqual(await links.evaluateAll((all) => all.map((a) => a.getAttribute('href'))), JOBS);
  assert.equal(await page.locator('.jobs-nav [aria-current="page"]').innerText(), 'Translate the texts of an app');
  assert.equal(await page.locator('.sidebar').count(), 0, 'no left menu on a job page');
  await links.nth(2).click();
  await page.waitForURL(/\/guide\/jobs\/find-a-term$/);
  assert.equal(await page.locator('#job-title').innerText(), 'Find a term');
  assert.ok(await inView(page.locator('#job-title')), 'the chosen job is in view');
  assert.equal(await page.title(), 'Find a Kinyarwanda IT term — Inkoranyamuga');
  assert.deepEqual(await page.evaluate(() => window.__csp), []);
  assert.deepEqual(errors, []);
  await context.close();
});

test('on a phone the jobs are one closed fold, and the chosen job is in view after a click', async () => {
  const { page, context } = await open('/guide', { width: 390 });
  assert.equal(await page.locator('.jobs-nav').isVisible(), false);
  const fold = page.locator('details.jobs-fold');
  assert.equal(await fold.getAttribute('open'), null);
  assert.equal((await fold.locator('summary').innerText()).replace(/\s+/g, ' '), 'Job Translate the texts of an app');
  assert.ok(await inView(page.locator('#job-title')), 'the first job is in view without a scroll');
  await fold.locator('summary').click();
  await fold.getByRole('link', { name: 'Explain a concept to a class' }).click();
  await page.waitForURL(/explain-a-concept-to-a-class$/);
  assert.ok(await inView(page.locator('#job-title')), 'the new job is in view');
  await context.close();
});

test('each fold shows a mark that it opens, which turns when it is open', async () => {
  for (const [width, selector] of [[390, '.jobs-fold'], [1440, '.job-fold']]) {
    const { page, context } = await open('/guide', { width });
    const summary = page.locator(`${selector} > summary`);
    const mark = () => summary.evaluate((e) => getComputedStyle(e, '::after').transform);
    const closed = await mark();
    assert.notEqual(await summary.evaluate((e) => getComputedStyle(e, '::after').content), 'none');
    await summary.click();
    await page.locator(`${selector}[open]`).waitFor();
    assert.notEqual(await mark(), closed, `${selector}: the mark turns`);
    await context.close();
  }
});

test('Copy copies the line to paste, and the line names setup.md of this site', async () => {
  const { page, context } = await open('/guide/jobs/check-a-translation-file');
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: BASE });
  const line = await page.locator('.job-line-text').innerText();
  assert.equal(line, `Read ${BASE}/setup.md and follow it. Then check the Kinyarwanda translation of my app.`);
  await page.locator('.job-line').getByRole('button', { name: 'Copy' }).click();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), line);
  const setup = await context.request.get(`${BASE}/setup.md`);
  assert.equal(setup.headers()['content-type'], 'text/markdown; charset=utf-8');
  await context.close();
});

test('Find a term has a search form that goes to the search of the home page', async () => {
  const { page, context } = await open('/guide/jobs/find-a-term', { width: 390 });
  const radius = await page.locator('.job-search').evaluate((e) => getComputedStyle(e).borderRadius);
  assert.equal(radius, '999px');
  await page.locator('.job-search-input').fill('password');
  await page.locator('.job-search-input').press('Enter');
  await page.waitForURL(/\/\?q=password$/);
  await context.close();
});

test('without JavaScript a job is a link and the page shows no Copy button', async () => {
  const { page, context } = await open('/guide', { js: false });
  assert.equal(await page.locator('.job-copy').isVisible(), false);
  await page.locator('.jobs-nav').getByRole('link', { name: 'Make a word list for a team' }).click();
  await page.waitForURL(/make-a-word-list$/);
  assert.ok(await page.locator('.job-row').count() >= 3);
  await context.close();
});

test('the keyboard focus is visible on a job, the fold and the search field', async () => {
  const { page, context } = await open('/guide/jobs/find-a-term');
  const outline = (selector) => page.locator(selector).first().evaluate((e) => {
    const s = getComputedStyle(e);
    return s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0;
  });
  for (let i = 0; i < 40; i += 1) {
    await page.keyboard.press('Tab');
    if (await page.evaluate(() => document.activeElement.classList.contains('job-link'))) break;
  }
  assert.ok(await outline('.job-link:focus-visible'), 'a job');
  await page.locator('.job-search-input').focus();
  assert.ok(await page.locator('.job-search').evaluate((e) => getComputedStyle(e).outlineStyle !== 'none'));
  await page.locator('.job-fold > summary').focus();
  await page.keyboard.press('Tab');
  await page.keyboard.press('Shift+Tab');
  assert.ok(await outline('.job-fold > summary:focus-visible'), 'the fold');
  await context.close();
});
