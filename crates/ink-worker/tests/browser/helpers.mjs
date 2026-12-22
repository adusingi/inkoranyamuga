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
  // `wrangler dev --local-protocol https` has a local certificate.
  const context = await browser.newContext({ ignoreHTTPSErrors: true, ...options });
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

/** Mailpit of the accounts tests (scripts/e2e-accounts.sh starts one). */
export const MAILPIT = process.env.MAILPIT_URL || 'http://127.0.0.1:18026';

/** The 6-digit code of the newest mail to `to`, waiting up to 10 s
 * until `to` has at least `count` mails. */
export async function codeFor(to, count = 1) {
  for (let i = 0; i < 50; i += 1) {
    const found = await (await fetch(`${MAILPIT}/api/v1/search?query=${encodeURIComponent(`to:${to}`)}`)).json();
    if ((found.messages?.length ?? 0) >= count) {
      const message = await (await fetch(`${MAILPIT}/api/v1/message/${found.messages[0].ID}`)).json();
      const match = message.Text.match(/^(\d{6})$/m);
      if (match) return match[1];
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error(`no code for ${to}`);
}

/** A client address of its own, so that tests never share a limit: a
 * random /64 of the IPv6 documentation prefix (the limits count a /64),
 * never an address of scripts/e2e-accounts.sh, which can run first on
 * the same local state. */
export const clientAddress = () => {
  const part = () => Math.floor(Math.random() * 0x10000).toString(16);
  return `2001:db8:${part()}:${part()}::1`;
};
