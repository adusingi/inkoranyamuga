// The web page of "Suggest terms while a person types" (ticket 15), as a
// reader saves it: copied from the guide and sent by a server of its own,
// on another origin. It
// calls the API without a key (CORS), asks once 250 ms after the last key,
// ignores an answer that comes after a newer one, and works with the
// arrow keys, Enter and Escape. Every wait is for a state.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { BASE, launch, openPage } from './helpers.mjs';

const GUIDE = '/guide/suggest-while-typing';

let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

/** The suggestions of the API for `prefix`, as the page shows them. */
async function expected(context, prefix) {
  const res = await context.request.get(`${BASE}/api/v1/suggest?prefix=${prefix}&limit=5`);
  return (await res.json()).data.suggestions.map((s) => `${s.term} → ${s.headword_kin}`);
}

/** The web page of the guide, sent by a server of its own: another
 * origin than the Worker. The server closes after the test `t`. */
async function readerSite(t, page) {
  await page.goto(`${BASE}${GUIDE}`);
  const html = await page.locator('[data-box="suggest"]').textContent();
  assert.ok(html.startsWith('<!doctype html>'), 'the box is the whole page');
  const site = createServer((_, res) => {
    res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
    res.end(html);
  });
  await new Promise((resolve) => site.listen(0, '127.0.0.1', resolve));
  t.after(() => { site.closeAllConnections(); site.close(); });
  const reader = `http://127.0.0.1:${site.address().port}/suggest.html`;
  assert.notEqual(new URL(reader).origin, new URL(BASE).origin);
  return { site, reader };
}

test('the page of the guide works on another site, without a key', async (t) => {
  const { page, context, errors } = await openPage(browser, { viewport: { width: 1024, height: 800 } });
  const { reader } = await readerSite(t, page);

  // The answer for "pas" is slow: it comes after the answer for "passw".
  const asked = [];
  let slow;
  let sent;
  const slowDone = new Promise((resolve) => { slow = resolve; });
  const slowSent = new Promise((resolve) => { sent = resolve; });
  await page.route((url) => url.pathname === "/api/v1/suggest", async (route) => {
    const request = route.request();
    asked.push(new URL(request.url()).searchParams.get('prefix'));
    assert.equal(request.headers().authorization, undefined, 'no key');
    if (asked.at(-1) === 'pas') {
      sent();
      await new Promise((r) => setTimeout(r, 1500));
      await route.continue();
      slow();
    } else {
      await route.continue();
    }
  });

  await page.goto(reader);
  const input = page.getByRole('combobox', { name: 'Word' });
  const list = page.getByRole('listbox');
  const options = list.getByRole('option');
  await input.pressSequentially('pas', { delay: 40 });
  await slowSent;
  await input.pressSequentially('sw', { delay: 40 });
  const passw = await expected(context, 'passw');
  const pas = await expected(context, 'pas');
  assert.notDeepEqual(passw, pas, 'the two answers differ');
  await page.waitForFunction((n) => document.querySelectorAll('[role="option"]').length === n, passw.length);
  assert.deepEqual(await options.allInnerTexts(), passw);
  await slowDone;
  await page.evaluate(() => new Promise((r) => setTimeout(r, 100)));
  assert.deepEqual(await options.allInnerTexts(), passw, 'the late answer is ignored');
  assert.deepEqual(asked, ['pas', 'passw'], 'one request for each pause, not for each key');
  assert.equal(await input.getAttribute('aria-expanded'), 'true');

  // The arrow keys choose, Escape closes, Enter opens the entry.
  await input.press('ArrowDown');
  await input.press('ArrowDown');
  await input.press('ArrowUp');
  const selected = () => options.evaluateAll((all) => all.map((o) => o.getAttribute('aria-selected')));
  assert.deepEqual((await selected()).slice(0, 2), ['true', 'false']);
  await input.press('Escape');
  assert.equal(await options.count(), 0);
  assert.equal(await input.getAttribute('aria-expanded'), 'false');
  await input.press('o');
  await options.first().waitFor();
  await input.press('ArrowDown');
  const href = await options.first().locator('a').getAttribute('href');
  assert.match(href, /\/entry\/rcha-it-\d+$/);
  await input.press('Enter');
  await page.waitForURL(`**${new URL(href).pathname}`);
  assert.deepEqual(errors, []);
  await context.close();
});

test('Escape before the 250 ms stops the request, and the list stays closed', async (t) => {
  const { page, context, errors } = await openPage(browser, { viewport: { width: 1024, height: 800 } });
  const { reader } = await readerSite(t, page);
  const asked = [];
  page.on('request', (request) => {
    if (new URL(request.url()).pathname === '/api/v1/suggest') asked.push(request.url());
  });
  // The clock of the page moves only when the test moves it.
  await page.clock.install();
  await page.goto(reader);
  const input = page.getByRole('combobox', { name: 'Word' });
  await input.pressSequentially('pass');
  await page.clock.runFor(100);
  await input.press('Escape');
  await page.clock.runFor(1000);
  assert.deepEqual(asked, [], 'no request after Escape');
  assert.equal(await page.getByRole('option').count(), 0);
  assert.equal(await input.getAttribute('aria-expanded'), 'false');
  assert.deepEqual(errors, []);
  await context.close();
});
