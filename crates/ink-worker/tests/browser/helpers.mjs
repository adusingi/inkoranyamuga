// Shared set-up of the browser tests: one Chromium for a test file, the
// address of the running Worker, and a recorder of CSP violations.
import { chromium } from 'playwright';

/** Address of the Worker under test (`wrangler dev`, see README). */
export const BASE = process.env.BASE_URL || 'http://127.0.0.1:8792';

/** Starts Chromium; call `close()` on the result in an `after` hook. */
export const launch = () => chromium.launch();

/**
 * Opens a page that records every CSP violation in `window.__csp` and
 * every console error in the returned `errors` list.
 */
export async function openPage(browser, options = {}) {
  const context = await browser.newContext(options);
  const page = await context.newPage();
  const errors = [];
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text());
  });
  page.on('pageerror', (error) => errors.push(error.message));
  if (options.javaScriptEnabled !== false) {
    await page.addInitScript(() => {
      window.__csp = [];
      document.addEventListener('securitypolicyviolation', (e) => {
        window.__csp.push(`${e.violatedDirective} ${e.blockedURI}`);
      });
    });
  }
  return { context, page, errors };
}
