// The entry column of the search page, on a wide page (search.css sets
// --pane: on). The link of a result stays /entry/{id}: a plain click loads
// that page and shows its entry part (data-entry) in the column. Without
// this script, on a narrow page and with a modifier key, the link opens
// the entry page.
//
// Rules:
// - The selected result has aria-current; the focus goes to the headword
//   in the column.
// - "Close" and Escape close the column and give the focus back to the
//   result.
// - A new click aborts the load of the old one; only the newest is shown.
// - If the load fails, the browser goes to the entry page.
// - A new search (the event "ink:search" of search.js) closes the column,
//   and so does a page that becomes narrow (window or text size).
(() => {
  'use strict';
  const pane = document.querySelector('[data-entry-pane]');
  const results = document.querySelector('[data-results]');
  const form = document.querySelector('[data-search-form]');
  if (!pane || !results || !form) return;
  const body = pane.querySelector('[data-pane-body]');
  const host = pane.parentElement;

  const wide = () => getComputedStyle(host).getPropertyValue('--pane').trim() === 'on';
  // A click that opens a new tab or window stays a normal link.
  const plain = (event) => event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey;

  let controller = null;
  let shown = null; // the result link of the column, also while it loads

  const select = (current) => {
    results.querySelectorAll('[data-entry-link]').forEach((link) => {
      if (link === current) link.setAttribute('aria-current', 'true');
      else link.removeAttribute('aria-current');
    });
  };

  const close = (focusBack) => {
    if (controller) controller.abort();
    controller = null;
    const was = shown;
    shown = null;
    pane.hidden = true;
    pane.removeAttribute('aria-busy');
    body.replaceChildren();
    select(null);
    if (focusBack && was && was.isConnected) was.focus();
  };

  // The entry part of an entry page, with its headword as h2: the search
  // page has its own h1.
  const show = (html, link) => {
    const entry = new DOMParser().parseFromString(html, 'text/html').querySelector('[data-entry]');
    if (!entry) throw new Error('no entry part');
    const h1 = entry.querySelector('h1');
    const heading = document.createElement('h2');
    heading.className = h1.className;
    heading.id = h1.id;
    heading.tabIndex = -1;
    heading.append(...h1.childNodes);
    h1.replaceWith(heading);
    body.replaceChildren(document.adoptNode(entry));
    pane.hidden = false;
    pane.removeAttribute('aria-busy');
    pane.scrollTop = 0;
    select(link);
    heading.focus({ preventScroll: true });
  };

  const open = (link) => {
    if (controller) controller.abort();
    controller = new AbortController();
    shown = link;
    pane.setAttribute('aria-busy', 'true');
    fetch(link.href, { signal: controller.signal, headers: { accept: 'text/html' } })
      .then((response) => {
        if (!response.ok) throw new Error(`status ${response.status}`);
        return response.text();
      })
      .then((html) => {
        if (shown === link) show(html, link);
      })
      .catch((error) => {
        if (error.name === 'AbortError' || shown !== link) return;
        window.location.assign(link.href);
      });
  };

  results.addEventListener('click', (event) => {
    const link = event.target.closest('a[data-entry-link]');
    if (!link || !plain(event) || !wide()) return;
    event.preventDefault();
    open(link);
  });

  pane.querySelector('[data-pane-close]').addEventListener('click', () => close(true));
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && shown) close(true);
  });
  form.addEventListener('ink:search', () => close(false));
  new ResizeObserver(() => {
    if (shown && !wide()) close(false);
  }).observe(host);
})();
