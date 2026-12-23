// A big screen in Chromium (ticket 13): the header and the pages with a
// side column are at most 1440 px of the screen wide, in the middle, at
// each text size; the logo and "Get API Key" align with the text of the
// page; the green goes over the full width; the columns stick below the
// header; the narrow pages stay in the middle. Every wait is for a state.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, launch, openPage } from './helpers.mjs';

let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

const FRAME = 1440; // pixels of the screen
const SIZES = ['normal', 'large', 'larger'];

/** A page at `width` px and text size `size`. */
async function open(width, size, path) {
  const opened = await openPage(browser, { viewport: { width, height: 900 } });
  await opened.page.addInitScript((s) => localStorage.setItem('font-size-level', s), size);
  await opened.page.goto(`${BASE}${path}`);
  return opened;
}

/** The boxes, in pixels of the screen (Chromium gives them with the zoom). */
const boxes = (page, selectors) => page.evaluate((list) => Object.fromEntries(list.map((s) => {
  const r = document.querySelector(s).getBoundingClientRect();
  return [s, { left: r.left, right: r.right, top: r.top, bottom: r.bottom }];
})), selectors);

const sideways = (page) => page.evaluate(() => document.documentElement.scrollWidth - innerWidth);

/** At most FRAME wide and in the middle of a screen of `width` px. */
function inMiddle(box, width, label) {
  assert.ok(box.right - box.left <= FRAME + 1, `${label}: ${box.right - box.left} px wide`);
  assert.ok(Math.abs(box.left - (width - box.right)) <= 1, `${label}: ${box.left} px left, ${width - box.right} px right`);
}

/** The left edge of the text of an element, in pixels of the screen. */
const textLeft = (page, selector) => page.evaluate((s) => {
  const range = document.createRange();
  range.selectNodeContents(document.querySelector(s));
  return range.getClientRects()[0].left;
}, selector);

for (const width of [1920, 2560]) {
  for (const size of SIZES) {
    test(`${width} px at ${size}: the search page is in the middle, with and without the entry column`, async () => {
      const { page, context } = await open(width, size, '/?q=password');
      assert.ok(await sideways(page) <= 0, 'no sideways scroll');
      const before = await boxes(page, ['.site-header', '.site-header-inner', '.search-band', '.with-sidebar', '.logo-mark', '.nav-cta', '.font-size']);
      assert.ok(before['.site-header'].right - before['.site-header'].left >= width - 1, 'the green header is full width');
      assert.ok(before['.search-band'].right - before['.search-band'].left >= width - 1, 'the green band is full width');
      inMiddle(before['.site-header-inner'], width, 'header');
      inMiddle(before['.with-sidebar'], width, 'page');
      // The edges align: the logo with the text of the side column, "Get
      // API Key" with the text-size buttons.
      const side = await textLeft(page, '.sidebar .sidebar-label');
      assert.ok(Math.abs(before['.logo-mark'].left - side) <= 1, `logo at ${before['.logo-mark'].left}, side text at ${side}`);
      assert.ok(Math.abs(before['.nav-cta'].right - before['.font-size'].right) <= 1,
        `Get API Key ends at ${before['.nav-cta'].right}, the sizes at ${before['.font-size'].right}`);

      await page.locator('#results [data-entry-link]').first().click();
      await page.locator('#entry-pane h2').waitFor();
      assert.ok(await sideways(page) <= 0, 'no sideways scroll with the column');
      const withPane = await boxes(page, ['.with-sidebar', '#entry-pane']);
      inMiddle(withPane['.with-sidebar'], width, 'page with the column');
      assert.ok(Math.abs(withPane['#entry-pane'].right - withPane['.with-sidebar'].right) <= 1, 'the column ends at the frame');

      // The columns stick below the header.
      await page.mouse.wheel(0, 2000);
      await page.waitForFunction(() => scrollY > 300);
      const stuck = await boxes(page, ['.site-header', '.sidebar-inner', '#entry-pane']);
      for (const name of ['.sidebar-inner', '#entry-pane']) {
        assert.ok(Math.abs(stuck[name].top - stuck['.site-header'].bottom) <= 1, `${name} sticks at ${stuck[name].top}`);
      }
      await context.close();
    });

    test(`${width} px at ${size}: contact and the API pages are in the middle; narrow pages stay in the middle`, async () => {
      for (const [path, frame] of [['/contact', '.with-sidebar'], ['/api-docs', '.docs'], ['/api-docs/reference/get-term', '.docs']]) {
        const { page, context } = await open(width, size, path);
        assert.ok(await sideways(page) <= 0, `${path}: no sideways scroll`);
        const b = await boxes(page, ['.site-header-inner', frame, '.logo-mark']);
        inMiddle(b[frame], width, path);
        inMiddle(b['.site-header-inner'], width, `${path} header`);
        const side = await textLeft(page, '.sidebar .sidebar-label');
        assert.ok(Math.abs(b['.logo-mark'].left - side) <= 1, `${path}: logo at ${b['.logo-mark'].left}, side text at ${side}`);
        await context.close();
      }
      for (const path of ['/entry/rcha-it-000286', '/about', '/get-api-key']) {
        const { page, context } = await open(width, size, path);
        assert.ok(await sideways(page) <= 0, `${path}: no sideways scroll`);
        const b = await boxes(page, ['main']);
        assert.ok(Math.abs(b.main.left - (width - b.main.right)) <= 1, `${path}: in the middle`);
        await context.close();
      }
    });
  }
}
