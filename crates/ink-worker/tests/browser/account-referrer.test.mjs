// The 429 page of a sign-in link address sends only the origin as
// Referer, like every answer of an account path (review L1). Needs the
// Worker over https (README, "Tests"); skipped over http.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { BASE, clientAddress, launch, openPage } from './helpers.mjs';

const https = BASE.startsWith('https://');
let browser;
before(async () => { browser = await launch(); });
after(async () => { await browser.close(); });

test('the 429 page of a link address sends no Referer with a query string', { skip: !https }, async () => {
  const { page, context } = await openPage(browser);
  const client = clientAddress();
  await page.setExtraHTTPHeaders({ 'CF-Connecting-IP': client });
  // Use up the site limit of this client (300 a minute).
  for (let n = 0; n < 300; n += 1) {
    await context.request.get(`${BASE}/about`, { headers: { 'CF-Connecting-IP': client } });
  }
  const referers = [];
  page.on('request', async (request) => {
    const referer = (await request.allHeaders()).referer;
    if (referer) referers.push(referer);
  });
  const answer = await page.goto(`${BASE}/sign-in/link?id=abc&token=${'0'.repeat(64)}`);
  await page.waitForLoadState('load');
  assert.equal(answer.status(), 429);
  assert.equal(answer.headers()['referrer-policy'], 'strict-origin');
  assert.ok(referers.length > 0, 'the page loads its styles');
  for (const referer of referers) assert.ok(!referer.includes('?'), `no query string: ${referer}`);
  await context.close();
});
