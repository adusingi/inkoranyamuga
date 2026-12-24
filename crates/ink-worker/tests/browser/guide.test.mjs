// The guide in Chromium (ticket 15): the numbered menu and its active
// page, the section links, "Copy" on a command, a program and a sentence
// for an agent, the phone fold, the pages without JavaScript, lines of
// text under 80 characters, and no sideways scroll from 320 to 2560 px at
// the three text sizes. Every wait is for a state.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, launch, openPage } from './helpers.mjs';

let browser;
// Every page of the guide, from the sitemap: a new page is tested too.
// OWN: the pages of "Do it yourself" (the jobs: guide-jobs.test.mjs).
let PAGES = [];
let OWN = [];
before(async () => {
  browser = await launch();
  const context = await browser.newContext({ ignoreHTTPSErrors: true });
  const sitemap = await (await context.request.get(`${BASE}/sitemap.xml`)).text();
  PAGES = [...sitemap.matchAll(/<loc>[^<]*?(\/guide(?:\/[^<]*)?)<\/loc>/g)].map((m) => m[1]);
  OWN = PAGES.filter((p) => p !== '/guide' && !p.startsWith('/guide/jobs/'));
  await context.close();
});
after(async () => { await browser.close(); });

const TITLES = [
  'Start', 'Get an API key', 'Use the REST API', 'Connect your agent',
  'Check a translation', 'Explain a concept', 'Suggest terms while a person types',
];

async function open(path, { width = 1440, size = 'large', js = true } = {}) {
  const opened = await openPage(browser, { viewport: { width, height: 900 }, javaScriptEnabled: js });
  if (js) await opened.page.addInitScript((s) => localStorage.setItem('font-size-level', s), size);
  await opened.page.goto(`${BASE}${path}`);
  return opened;
}

test('the menu numbers the pages, marks the shown one, and Next and Back follow it', async () => {
  const { page, context, errors } = await open('/guide/rest-api');
  const links = page.locator('.sidebar .guide-menu-link');
  assert.deepEqual(await links.allInnerTexts(), TITLES.map((t, i) => `${i + 1}\n${t}`));
  const hrefs = await links.evaluateAll((all) => all.map((a) => a.getAttribute('href')));
  assert.deepEqual(hrefs, OWN, 'the menu and the sitemap list the pages in one order');
  assert.equal(await page.locator('.sidebar .guide-jobs-link').getAttribute('href'), '/guide');
  assert.equal(await page.locator('.sidebar [aria-current="page"]').innerText(), '3\nUse the REST API');
  const header = await page.locator('.header-nav .nav-link').allInnerTexts();
  assert.equal(header[0], 'Guide', 'Guide comes first in the header');
  assert.ok((await page.locator('.footer-links').innerText()).includes('Guide'));
  assert.equal(await page.locator('.next-card').getAttribute('href'), '/guide/connect-an-agent');
  assert.equal(await page.locator('.guide-pager .back-link').getAttribute('href'), '/guide/api-key');
  await page.locator('.next-card').click();
  await page.waitForURL(/connect-an-agent$/);
  assert.equal(await page.locator('h1').innerText(), 'Connect your agent');
  assert.deepEqual(await page.evaluate(() => window.__csp), []);
  assert.deepEqual(errors, []);
  await context.close();
});

test('the first page has no Back, the last has no Next', async () => {
  assert.ok(OWN.length >= 7, `the sitemap has ${OWN.length} pages to do it yourself`);
  assert.equal(OWN[0], '/guide/start');
  const { page, context } = await open(OWN[0]);
  assert.equal(await page.locator('.guide-pager .back-link').count(), 0);
  await page.goto(`${BASE}${OWN[OWN.length - 1]}`);
  assert.equal(await page.locator('.next-card').count(), 0);
  await context.close();
});

test('each section title links to itself', async () => {
  const { page, context } = await open('/guide/api-key');
  const anchor = page.locator('#keep-it-safe a');
  assert.equal(await anchor.getAttribute('href'), '#keep-it-safe');
  await anchor.click();
  await page.waitForURL(/#keep-it-safe$/);
  const top = await page.locator('#keep-it-safe').boundingBox();
  const header = await page.locator('.site-header').boundingBox();
  assert.ok(top.y >= header.y + header.height - 1, 'the title is not under the header');
  await context.close();
});

test('Copy copies a command, a program tab and a sentence for an agent', async () => {
  const { page, context } = await open('/guide/connect-an-agent');
  await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: BASE });
  const read = () => page.evaluate(() => navigator.clipboard.readText());
  const url = page.locator('[data-box="mcp-url"]');
  await url.locator('xpath=..').getByRole('button', { name: 'Copy' }).click();
  assert.equal(await read(), await url.innerText());
  await page.locator('.ask-box').first().getByRole('button').press('Enter');
  assert.equal(await read(), await page.locator('.ask-text').first().innerText());
  const sansSerif = await page.locator('.ask-text').first().evaluate((e) => getComputedStyle(e).fontFamily);
  assert.ok(sansSerif.startsWith('"Atkinson'), `a sentence is in the text font: ${sansSerif}`);
  await page.goto(`${BASE}/guide/rest-api`);
  const box = page.locator('[data-tabs]').first();
  await box.getByRole('tab', { name: 'Python' }).click();
  await box.getByRole('button', { name: 'Copy' }).click();
  assert.ok((await read()).startsWith('import json\n'), 'the Python tab is copied');
  await context.close();
});

test('on a phone the menu is one closed fold with the number and the title', async () => {
  const { page, context } = await open('/guide/connect-an-agent', { width: 390 });
  const fold = page.locator('details.docs-mobile-nav');
  assert.equal(await fold.getAttribute('open'), null);
  assert.equal((await fold.locator('summary').innerText()).replace(/\s+/g, ' '), 'Guide 4. Connect your agent');
  assert.equal(await page.locator('.sidebar').isVisible(), false);
  await fold.locator('summary').click();
  await fold.locator('[aria-current="page"]').waitFor();
  await fold.getByRole('link', { name: /Explain a concept/ }).click();
  await page.waitForURL(/explain-a-concept$/);
  await context.close();
});

test('without JavaScript the pages read well and show no Copy button', async () => {
  const { page, context } = await open('/guide/rest-api', { js: false });
  assert.equal(await page.locator('.code-copy').first().isVisible(), false);
  assert.equal(await page.locator('[data-box="search"][data-run="py"]').isVisible(), true, 'both tabs show');
  await context.close();
});

test('a line of text has fewer than 80 characters', async () => {
  for (const path of PAGES) {
    const { page, context } = await open(path, { size: 'normal' });
    const longest = await page.evaluate(() => {
      let most = 0;
      for (const p of document.querySelectorAll('.guide p, .guide li, .jobs-page p, .jobs-page li')) {
        const range = document.createRange();
        const lines = new Map();
        const walker = document.createTreeWalker(p, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          for (let i = 0; i < node.length; i += 1) {
            range.setStart(node, i);
            range.setEnd(node, i + 1);
            const r = range.getClientRects()[0];
            if (r) lines.set(Math.round(r.top), (lines.get(Math.round(r.top)) || 0) + 1);
          }
        }
        most = Math.max(most, ...lines.values());
      }
      return most;
    });
    assert.ok(longest < 80, `${path}: a line of ${longest} characters`);
    await context.close();
  }
});

for (const size of ['normal', 'large', 'larger']) {
  test(`no sideways scroll from 320 to 2560 px at ${size}`, async () => {
    for (const width of [320, 390, 768, 1024, 1440, 2560]) {
      for (const path of PAGES) {
        const { page, context } = await open(path, { width, size });
        const over = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
        assert.ok(over <= 0, `${path} at ${width} px: ${over} px sideways`);
        await context.close();
      }
    }
  });
}
