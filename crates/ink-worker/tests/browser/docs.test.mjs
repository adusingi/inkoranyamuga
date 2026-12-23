// The API pages in Chromium: the side menu shows the link of the page that
// is open, also in a window that is shorter than the menu, and a phone
// shows each address of the page for agents in full. Every wait is for a
// state.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, launch, openPage } from './helpers.mjs';

let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

const AGENTS = '/api-docs/reference/agents';
const SIZES = ['normal', 'large', 'larger'];

async function open(viewport, size, path) {
  const opened = await openPage(browser, { viewport });
  await opened.page.addInitScript((s) => localStorage.setItem('font-size-level', s), size);
  await opened.page.goto(`${BASE}${path}`);
  return opened;
}

for (const size of SIZES) {
  test(`at ${size}, the side menu shows the open page, and the page stays at its top`, async () => {
    for (const path of ['/api-docs', AGENTS]) {
      const { page, context, errors } = await open({ width: 1440, height: 700 }, size, path);
      const seen = await page.evaluate(() => {
        const menu = document.querySelector('.sidebar-inner');
        const box = menu.getBoundingClientRect();
        const link = menu.querySelector('[aria-current="page"]').getBoundingClientRect();
        return { tall: menu.scrollHeight > menu.clientHeight, inside: link.top >= box.top && link.bottom <= Math.min(box.bottom, innerHeight), page: scrollY };
      });
      assert.deepEqual(seen, { tall: true, inside: true, page: 0 }, path);
      assert.deepEqual(errors, []);
      await context.close();
    }
  });

  test(`at ${size}, a phone shows each address of the page for agents in full`, async () => {
    const { page, context } = await open({ width: 390, height: 844 }, size, AGENTS);
    const wrap = page.locator('.table-wrap', { hasText: 'llms.txt' });
    const { hidden, links } = await wrap.evaluate((e) => ({ hidden: e.scrollWidth - e.clientWidth, links: e.querySelectorAll('a').length }));
    assert.equal(links, 6);
    assert.ok(hidden <= 0, `${hidden} px of the table are hidden`);
    await context.close();
  });
}
