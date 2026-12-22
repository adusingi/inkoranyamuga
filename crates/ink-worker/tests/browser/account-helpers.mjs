// Helpers of the account browser tests: made-up addresses, the mail of a
// sign-in in Mailpit, and a signed-in page.
import { BASE, MAILPIT, clientAddress, codeFor, openPage } from './helpers.mjs';

/** A new made-up address. */
export const unique = (name) => `${name}.${Date.now()}.${Math.floor(Math.random() * 1e6)}@example.org`;

/** The sign-in link of the newest mail to `to`. */
export async function linkFor(to) {
  await codeFor(to); // waits for the mail
  const found = await (await fetch(`${MAILPIT}/api/v1/search?query=${encodeURIComponent(`to:${to}`)}`)).json();
  const message = await (await fetch(`${MAILPIT}/api/v1/message/${found.messages[0].ID}`)).json();
  return message.Text.match(/(https:\/\/\S+\/sign-in\/link\?id=\S+&token=[0-9a-f]{64})/)[1];
}

/** Asks for a sign-in email in `page`; gives the address. */
export async function askEmail(page, name, address = unique(name)) {
  await page.goto(`${BASE}/get-api-key`);
  await page.fill('#key-email', address);
  await page.click('text=Send sign-in email');
  await page.waitForURL(/\/sign-in\/code/);
  return address;
}

/** A signed-in page of `address` (a new account by default), by the
 * code flow, in a browser context of its own. */
export async function signedIn(browser, options = {}, address = unique('reader')) {
  const opened = await openPage(browser, options);
  await opened.page.setExtraHTTPHeaders({ 'CF-Connecting-IP': clientAddress() });
  await askEmail(opened.page, '', address);
  await opened.page.fill('#code', await codeFor(address));
  await opened.page.click('button:has-text("Sign in")');
  await opened.page.waitForURL(`${BASE}/get-api-key`);
  return { ...opened, address };
}
